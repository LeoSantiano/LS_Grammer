//! JSON-in, JSON-out functions shared by the platform bindings (WebAssembly, Android JNI), so
//! every surface talks to the engine the same way. Offsets in results are UTF-16 code units.

use crate::{diff, factlock, insights, prompts, Variety};

pub type ApiResult = Result<String, String>;

fn json<T: serde::Serialize>(v: &T) -> ApiResult {
    serde_json::to_string(v).map_err(|e| e.to_string())
}

/// Readability and tone signals (`Insights`).
pub fn insights(text: &str) -> ApiResult {
    json(&insights::analyze(text))
}

/// Build the prompt for a task (`Task` JSON) and return `Prompt` JSON.
pub fn build_prompt(task_json: &str, text: &str, variety: &str) -> ApiResult {
    let task: prompts::Task = serde_json::from_str(task_json).map_err(|e| e.to_string())?;
    json(&prompts::build(&task, text, Variety::from_code(variety).unwrap_or_default()))
}

/// Render a `Prompt` for a chat format (`chatmlNoThink`, `chatml`, `gemma`).
pub fn render_prompt(format: &str, prompt_json: &str) -> ApiResult {
    let prompt: prompts::Prompt = serde_json::from_str(prompt_json).map_err(|e| e.to_string())?;
    let format: prompts::ChatFormat = serde_json::from_str(&format!("\"{format}\"")).map_err(|e| e.to_string())?;
    Ok(prompts::render(format, &prompt))
}

/// Tidy a model's raw output for a task.
pub fn clean_output(task_json: &str, original: &str, raw: &str) -> ApiResult {
    let task: prompts::Task = serde_json::from_str(task_json).map_err(|e| e.to_string())?;
    Ok(prompts::clean_output(&task, original, raw))
}

/// Compare an original and a rewrite (`strict`, `summary`, `expand`, `translate`) → `FactReport`.
pub fn fact_check(original: &str, rewrite: &str, mode: &str) -> ApiResult {
    let mode: factlock::FactMode = serde_json::from_str(&format!("\"{mode}\"")).map_err(|e| e.to_string())?;
    json(&factlock::compare(original, rewrite, mode))
}

/// Word-level diff as `Segment` JSON.
pub fn diff_words(old: &str, new: &str) -> ApiResult {
    json(&diff::diff_words(old, new))
}

/// Chunks for long texts with UTF-16 offsets.
pub fn chunks(text: &str, max_chars: usize) -> ApiResult {
    let to16 = |byte: usize| text[..byte].encode_utf16().count();
    let cs: Vec<prompts::Chunk> = prompts::chunks(text, max_chars)
        .into_iter()
        .map(|c| prompts::Chunk { start: to16(c.start), end: to16(c.end), has_text: c.has_text })
        .collect();
    json(&cs)
}

pub fn version() -> String {
    format!("{} (Harper {})", crate::VERSION, crate::harper_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let p = build_prompt(r#"{"type":"improve"}"#, "I am having a doubt.", "en-IN").unwrap();
        assert!(render_prompt("chatmlNoThink", &p).unwrap().contains("<|im_start|>"));
        assert!(fact_check("Meet at 3 pm.", "Meet at 4 pm.", "strict").unwrap().contains("\"ok\":false"));
        assert!(diff_words("a b", "a c").unwrap().contains("change"));
        assert!(insights("One. Two.").unwrap().contains("words"));
        assert!(build_prompt("not json", "x", "en-US").is_err());
    }
}
