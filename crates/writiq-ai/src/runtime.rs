//! On-device text generation with llama.cpp.

use serde::Deserialize;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::sampling::LlamaSampler;

/// Sampling settings for one generation. Field names match the app's `GenerateParams`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenParams {
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: i32,
    pub repeat_penalty: f32,
    pub max_tokens: u32,
    #[serde(default)]
    pub stop: Vec<String>,
}

#[derive(Debug)]
pub struct AiError(pub String);

impl std::fmt::Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AiError {}

fn err(context: &str, e: impl std::fmt::Display) -> AiError {
    AiError(format!("{context}: {e}"))
}

struct Loaded {
    id: String,
    model: LlamaModel,
}

/// Owns the llama.cpp backend and the loaded model. One generation runs at a time.
pub struct Runtime {
    backend: LlamaBackend,
    loaded: Option<Loaded>,
    threads: i32,
}

/// Whether this processor can run the model build Writiq ships.
pub fn cpu_supported() -> Result<(), String> {
    #[cfg(target_arch = "x86_64")]
    {
        if !(std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")) {
            return Err("Local AI needs a processor with AVX2 (most PCs from 2015 onwards). Checking still works fully.".into());
        }
    }
    // Android builds use Arm's dot-product instructions, which make quantised models several
    // times faster. Phones without them (mostly before 2019) keep full checking, without AI.
    #[cfg(all(target_arch = "aarch64", target_os = "android"))]
    {
        if !std::arch::is_aarch64_feature_detected!("dotprod") {
            return Err("Local AI needs a newer phone processor (ARMv8.2 or later, most phones from 2019 onwards). Checking still works fully.".into());
        }
    }
    Ok(())
}

/// Threads for generation: physical cores are best for llama.cpp; assume two threads per core on
/// larger machines and leave headroom for the rest of the system.
pub fn default_threads() -> i32 {
    let logical = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let physical = if logical >= 8 { logical / 2 } else { logical };
    physical.clamp(1, 8) as i32
}

impl Runtime {
    pub fn new() -> Result<Self, AiError> {
        let mut backend = LlamaBackend::init().map_err(|e| err("Couldn't start the AI runtime", e))?;
        backend.void_logs();
        Ok(Self { backend, loaded: None, threads: default_threads() })
    }

    pub fn threads(&self) -> i32 {
        self.threads
    }

    pub fn loaded_id(&self) -> Option<&str> {
        self.loaded.as_ref().map(|l| l.id.as_str())
    }

    pub fn load(&mut self, id: &str, path: &Path) -> Result<(), AiError> {
        if self.loaded_id() == Some(id) {
            return Ok(());
        }
        cpu_supported().map_err(AiError)?;
        self.loaded = None; // free the previous model first
        let params = LlamaModelParams::default();
        let model = LlamaModel::load_from_file(&self.backend, path, &params)
            .map_err(|e| err("Couldn't load the model", e))?;
        self.loaded = Some(Loaded { id: id.to_string(), model });
        Ok(())
    }

    pub fn unload(&mut self) {
        self.loaded = None;
    }

    /// Generate a completion for an already-rendered prompt, streaming text as it is produced.
    /// Stops at end-of-generation, a stop sequence, `max_tokens`, or when `cancel` is set.
    pub fn generate(
        &self,
        prompt: &str,
        p: &GenParams,
        cancel: &AtomicBool,
        mut on_text: impl FnMut(&str),
    ) -> Result<String, AiError> {
        let loaded = self.loaded.as_ref().ok_or_else(|| AiError("No model is loaded.".into()))?;
        let model = &loaded.model;
        let vocab = model.vocab();
        let tokens = vocab.tokenize(prompt.as_bytes(), true, true);
        if tokens.is_empty() {
            return Ok(String::new());
        }
        let n_batch: usize = 512;
        let train_ctx = model.n_ctx_train().max(2048);
        let want = (tokens.len() as u32).saturating_add(p.max_tokens).saturating_add(16);
        if tokens.len() as u32 + 16 >= train_ctx {
            return Err(AiError("This text is too long for the model. Select a shorter passage.".into()));
        }
        let n_ctx = want.min(train_ctx);
        let ctx_params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(n_ctx))
            .with_n_batch(n_batch as u32)
            .with_n_threads(self.threads)
            .with_n_threads_batch(self.threads);
        let mut ctx = model
            .new_context(&self.backend, ctx_params)
            .map_err(|e| err("Couldn't prepare the model", e))?;

        // Read the prompt.
        let mut batch = LlamaBatch::new(n_batch, 1);
        let last = tokens.len() - 1;
        for (c, chunk) in tokens.chunks(n_batch).enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Ok(String::new());
            }
            batch.clear();
            for (j, t) in chunk.iter().enumerate() {
                let pos = c * n_batch + j;
                batch.add(*t, pos as i32, &[0], pos == last).map_err(|e| err("Prompt", e))?;
            }
            ctx.decode(&mut batch).map_err(|e| err("Couldn't read the prompt", e))?;
        }

        let mut sampler = LlamaSampler::chain_simple([
            LlamaSampler::penalties(model.n_vocab(), 64, p.repeat_penalty.max(1.0), 0.0, 0.0),
            LlamaSampler::top_k(p.top_k.max(1)),
            LlamaSampler::top_p(p.top_p.clamp(0.05, 1.0), 1),
            LlamaSampler::temp(p.temperature.max(0.0)),
            LlamaSampler::dist(seed()),
        ]);

        let mut out = String::new();
        let mut emitted = 0usize;
        let mut pending: Vec<u8> = Vec::new();
        let mut pos = tokens.len() as i32;
        for _ in 0..p.max_tokens {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let token = sampler.sample(&ctx, batch.n_tokens() - 1);
            if vocab.is_eog(token) {
                break;
            }
            pending.extend_from_slice(&vocab.token_to_piece(token, false, None));
            // Only decode complete UTF-8 sequences; keep a split character for the next token.
            let valid = match std::str::from_utf8(&pending) {
                Ok(s) => s.len(),
                Err(e) if e.error_len().is_none() => e.valid_up_to(),
                Err(e) => {
                    // Invalid bytes: replace them rather than stalling.
                    let upto = e.valid_up_to() + e.error_len().unwrap_or(1);
                    out.push_str(&String::from_utf8_lossy(&pending[..upto]));
                    pending.drain(..upto);
                    0
                }
            };
            if valid > 0 {
                out.push_str(std::str::from_utf8(&pending[..valid]).expect("checked"));
                pending.drain(..valid);
            }

            if let Some(cut) = p.stop.iter().filter(|s| !s.is_empty()).filter_map(|s| out.find(s.as_str())).min() {
                out.truncate(cut);
                if cut > emitted {
                    on_text(&out[emitted..cut]);
                }
                return Ok(out);
            }
            // Hold back a tail that might be the start of a stop sequence.
            let hold = held_back(&out, &p.stop);
            let safe = out.len() - hold;
            if safe > emitted {
                on_text(&out[emitted..safe]);
                emitted = safe;
            }

            batch.clear();
            batch.add(token, pos, &[0], true).map_err(|e| err("Generation", e))?;
            pos += 1;
            ctx.decode(&mut batch).map_err(|e| err("Generation stopped", e))?;
        }
        if out.len() > emitted {
            on_text(&out[emitted..]);
        }
        Ok(out)
    }
}

fn seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(42)
}

/// Length of the longest suffix of `out` that is a proper prefix of a stop sequence.
fn held_back(out: &str, stops: &[String]) -> usize {
    let mut best = 0;
    for s in stops {
        for (i, _) in s.char_indices().skip(1) {
            let prefix = &s[..i];
            if prefix.len() > best && out.ends_with(prefix) {
                best = prefix.len();
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_back_partial_stop_sequences() {
        let stops = vec!["<|im_end|>".to_string()];
        assert_eq!(held_back("Hello <|im", &stops), 4);
        assert_eq!(held_back("Hello", &stops), 0);
        assert_eq!(held_back("a <", &stops), 1);
    }

    #[test]
    fn threads_are_sensible() {
        let t = default_threads();
        assert!((1..=8).contains(&t));
    }
}
