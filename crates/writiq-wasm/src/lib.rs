//! WebAssembly bindings. Every value crosses the boundary as JSON text, which keeps the
//! interface small, versionable and identical to the Android (JNI) bindings.

use wasm_bindgen::prelude::*;
use writiq_engine::{diff, factlock, insights, prompts, Config, Engine, Variety};

fn err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

#[wasm_bindgen]
pub struct WritiqEngine {
    inner: Engine,
}

#[wasm_bindgen]
impl WritiqEngine {
    /// Create an engine from a JSON configuration (`"{}"` for defaults).
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WritiqEngine, JsError> {
        let config: Config = serde_json::from_str(config_json).map_err(err)?;
        Ok(WritiqEngine { inner: Engine::new(config) })
    }

    #[wasm_bindgen(js_name = setConfig)]
    pub fn set_config(&mut self, config_json: &str) -> Result<(), JsError> {
        let config: Config = serde_json::from_str(config_json).map_err(err)?;
        self.inner.set_config(config);
        Ok(())
    }

    /// Check a text; returns a JSON `CheckResult`.
    pub fn check(&mut self, text: &str) -> String {
        serde_json::to_string(&self.inner.check(text)).unwrap_or_else(|_| "{}".into())
    }

    /// JSON list of every rule with its description.
    pub fn rules(&self) -> String {
        serde_json::to_string(&self.inner.rules()).unwrap_or_else(|_| "[]".into())
    }

    #[wasm_bindgen(js_name = knowsWord)]
    pub fn knows_word(&self, word: &str) -> bool {
        self.inner.knows_word(word)
    }
}

/// Readability and tone signals for a text (JSON `Insights`).
#[wasm_bindgen]
pub fn insights(text: &str) -> String {
    serde_json::to_string(&insights::analyze(text)).unwrap_or_else(|_| "{}".into())
}

/// Build a prompt for a task (JSON `Task`) and return JSON `Prompt`.
#[wasm_bindgen(js_name = buildPrompt)]
pub fn build_prompt(task_json: &str, text: &str, variety: &str) -> Result<String, JsError> {
    let task: prompts::Task = serde_json::from_str(task_json).map_err(err)?;
    let variety = Variety::from_code(variety).unwrap_or_default();
    serde_json::to_string(&prompts::build(&task, text, variety)).map_err(err)
}

/// Render a prompt (JSON `Prompt`) in a chat format (`chatmlNoThink`, `chatml`, `gemma`).
#[wasm_bindgen(js_name = renderPrompt)]
pub fn render_prompt(format: &str, prompt_json: &str) -> Result<String, JsError> {
    let prompt: prompts::Prompt = serde_json::from_str(prompt_json).map_err(err)?;
    let format: prompts::ChatFormat = serde_json::from_str(&format!("\"{format}\"")).map_err(err)?;
    Ok(prompts::render(format, &prompt))
}

#[wasm_bindgen(js_name = cleanOutput)]
pub fn clean_output(task_json: &str, original: &str, raw: &str) -> Result<String, JsError> {
    let task: prompts::Task = serde_json::from_str(task_json).map_err(err)?;
    Ok(prompts::clean_output(&task, original, raw))
}

/// Compare an original text and a rewrite (mode: `strict`, `summary`, `expand`, `translate`).
#[wasm_bindgen(js_name = factCheck)]
pub fn fact_check(original: &str, rewrite: &str, mode: &str) -> Result<String, JsError> {
    let mode: factlock::FactMode = serde_json::from_str(&format!("\"{mode}\"")).map_err(err)?;
    serde_json::to_string(&factlock::compare(original, rewrite, mode)).map_err(err)
}

/// Word-level diff as JSON segments.
#[wasm_bindgen(js_name = diffWords)]
pub fn diff_words(old: &str, new: &str) -> String {
    serde_json::to_string(&diff::diff_words(old, new)).unwrap_or_else(|_| "[]".into())
}

/// Paragraph/sentence chunks for long texts (JSON list of {start,end,has_text}, UTF-16 offsets).
#[wasm_bindgen]
pub fn chunks(text: &str, max_chars: usize) -> String {
    let to16 = |byte: usize| text[..byte].encode_utf16().count();
    let cs: Vec<prompts::Chunk> = prompts::chunks(text, max_chars)
        .into_iter()
        .map(|c| prompts::Chunk { start: to16(c.start), end: to16(c.end), has_text: c.has_text })
        .collect();
    serde_json::to_string(&cs).unwrap_or_else(|_| "[]".into())
}

#[wasm_bindgen(js_name = engineVersion)]
pub fn engine_version() -> String {
    format!("{} (Harper {})", writiq_engine::VERSION, writiq_engine::harper_version())
}
