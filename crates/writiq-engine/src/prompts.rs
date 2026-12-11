//! The on-device AI task library: prompts, generation settings and output clean-up.
//!
//! Prompts are written for small local models (0.8–4B parameters). They are short, explicit,
//! and always ask for the result only, because small models follow terse instructions better
//! than long ones. Every task declares how its output must be checked by the fact lock.

use serde::{Deserialize, Serialize};

use crate::factlock::FactMode;
use crate::types::Variety;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    Professional,
    Friendly,
    Confident,
    Polite,
    Persuasive,
    Empathetic,
    Casual,
    Formal,
    Neutral,
}

impl Tone {
    fn describe(self) -> &'static str {
        match self {
            Tone::Professional => "professional: clear, courteous and businesslike, without stiffness",
            Tone::Friendly => "friendly: warm and approachable, like writing to a colleague you like",
            Tone::Confident => "confident: direct and assured, without hedging words such as 'just', 'maybe' or 'I think'",
            Tone::Polite => "polite: respectful and considerate, softening requests without grovelling",
            Tone::Persuasive => "persuasive: compelling and focused on benefits, without exaggeration or invented claims",
            Tone::Empathetic => "empathetic: understanding and supportive, acknowledging the reader's feelings",
            Tone::Casual => "casual: relaxed and conversational",
            Tone::Formal => "formal: suitable for official or academic writing, with no contractions or slang",
            Tone::Neutral => "neutral: plain and objective, without emotion or emphasis",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SummaryStyle {
    #[default]
    Bullets,
    Paragraph,
    OneLine,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Task {
    /// Correct grammar, spelling and punctuation with minimal changes.
    Fix,
    /// Improve flow and clarity while keeping the writer's voice.
    Improve,
    /// Reword with the same meaning.
    Paraphrase,
    /// Change the tone.
    Tone { tone: Tone },
    /// Make it shorter.
    Shorten,
    /// Add detail and smoother transitions without inventing facts.
    Expand,
    /// Plain English for any reader.
    Simplify,
    Summarize {
        #[serde(default)]
        style: SummaryStyle,
    },
    /// Translate into another language.
    Translate { language: String },
    /// Turn text written in another language, mixed languages or rough English into English.
    ToEnglish,
    /// Follow the writer's own instruction.
    Custom { instruction: String },
    /// Explain the mistakes in a text for a learner.
    Explain,
}

impl Task {
    pub fn fact_mode(&self) -> FactMode {
        match self {
            Task::Summarize { .. } => FactMode::Summary,
            Task::Expand => FactMode::Expand,
            Task::Translate { .. } | Task::ToEnglish => FactMode::Translate,
            Task::Custom { .. } | Task::Explain => FactMode::Summary,
            _ => FactMode::Strict,
        }
    }

    /// Whether the output replaces the input (as opposed to being shown alongside it).
    pub fn replaces_text(&self) -> bool {
        !matches!(self, Task::Explain | Task::Summarize { .. })
    }

    /// Whether long inputs should be processed paragraph by paragraph.
    pub fn chunked(&self) -> bool {
        matches!(
            self,
            Task::Fix | Task::Improve | Task::Paraphrase | Task::Tone { .. } | Task::Simplify | Task::Translate { .. } | Task::ToEnglish
        )
    }

    pub fn label(&self) -> String {
        match self {
            Task::Fix => "Fix grammar".into(),
            Task::Improve => "Improve".into(),
            Task::Paraphrase => "Paraphrase".into(),
            Task::Tone { tone } => format!("Tone: {tone:?}"),
            Task::Shorten => "Shorten".into(),
            Task::Expand => "Expand".into(),
            Task::Simplify => "Simplify".into(),
            Task::Summarize { .. } => "Summarize".into(),
            Task::Translate { language } => format!("Translate to {language}"),
            Task::ToEnglish => "Write in English".into(),
            Task::Custom { .. } => "Custom".into(),
            Task::Explain => "Explain".into(),
        }
    }
}

/// A ready-to-run prompt with generation settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub system: String,
    pub user: String,
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
    pub repeat_penalty: f32,
    pub max_tokens: u32,
    pub fact_mode: FactMode,
}

const SYSTEM: &str = "You are Writiq, a careful writing assistant that runs privately on the user's device. \
You respect the writer's meaning, voice and dialect. You never add facts, names, numbers or dates that are not in the text. \
Reply with the requested text only: no introduction, no explanation, no quotation marks around it.";

fn keep_rules(variety: Variety) -> String {
    format!(
        "Use {} spelling. Keep names, numbers, dates, times, links and quotations exactly as they are. Keep the same paragraph breaks and any list formatting.",
        variety.label()
    )
}

/// Approximate token count (≈ 4 characters per token for English).
pub fn approx_tokens(text: &str) -> u32 {
    (text.chars().count() as u32 / 4).max(1)
}

pub fn build(task: &Task, text: &str, variety: Variety) -> Prompt {
    let keep = keep_rules(variety);
    let input_tokens = approx_tokens(text);
    let (instruction, temperature, out_factor): (String, f32, f32) = match task {
        Task::Fix => (
            format!("Correct the grammar, spelling and punctuation of the text below. Change as little as possible: if a sentence is already correct, leave it exactly as it is. Do not rephrase. {keep}"),
            0.1,
            1.3,
        ),
        Task::Improve => (
            format!("Improve the text below so it reads clearly and naturally. Fix any errors, smooth awkward phrasing and tighten wordy sentences, but keep the writer's voice, meaning and level of formality. Do not add new information. {keep}"),
            0.4,
            1.4,
        ),
        Task::Paraphrase => (
            format!("Paraphrase the text below: express exactly the same meaning with different wording and sentence structure, at roughly the same length. {keep}"),
            0.75,
            1.5,
        ),
        Task::Tone { tone } => (
            format!("Rewrite the text below in a tone that is {}. Keep the meaning and all the details. {keep}", tone.describe()),
            0.6,
            1.6,
        ),
        Task::Shorten => (
            format!("Make the text below about half as long. Keep every key point, request, name and number; remove repetition and filler. {keep}"),
            0.3,
            1.0,
        ),
        Task::Expand => (
            format!("Expand the text below into a fuller version with more explanation and smoother transitions. Do not invent facts, names, numbers or promises that are not implied by the text. {keep}"),
            0.6,
            2.6,
        ),
        Task::Simplify => (
            format!("Rewrite the text below in plain, simple English that an English learner can follow: short sentences, common words, no idioms. Keep all the important information. {keep}"),
            0.3,
            1.4,
        ),
        Task::Summarize { style } => {
            let shape = match style {
                SummaryStyle::Bullets => "as 3 to 5 short bullet points, each starting with \"- \"",
                SummaryStyle::Paragraph => "as one short paragraph",
                SummaryStyle::OneLine => "in one sentence",
            };
            (
                format!("Summarize the text below {shape}. Use only information that is in the text. Use {} spelling.", variety.label()),
                0.2,
                0.5,
            )
        }
        Task::Translate { language } => (
            format!("Translate the text below into {language}. Translate the meaning naturally rather than word for word. Keep names, numbers, links and e-mail addresses unchanged. Keep the same paragraph breaks."),
            0.2,
            2.0,
        ),
        Task::ToEnglish => (
            format!("The text below may be written in another language, in a mix of languages (for example Hindi and English), or in rough English. Write what the writer means as clear, natural {}. Keep their intent and level of politeness. Keep names, numbers and links unchanged.", variety.label()),
            0.3,
            2.0,
        ),
        Task::Custom { instruction } => (
            format!("{}\n\nApply that instruction to the text below. Do not invent facts. Use {} spelling.", instruction.trim(), variety.label()),
            0.6,
            2.0,
        ),
        Task::Explain => (
            "List the grammar, spelling and word-choice mistakes in the text below for an English learner. For each mistake write one line in the form: \"wrong words\" → \"correct words\": short reason. If there are no mistakes, reply \"No mistakes found.\"".to_string(),
            0.2,
            1.5,
        ),
    };
    let user = format!("{instruction}\n\nText:\n{text}");
    let max_tokens = ((input_tokens as f32 * out_factor) as u32 + 64).clamp(96, 2048);
    Prompt {
        system: SYSTEM.to_string(),
        user,
        temperature,
        top_p: 0.8,
        top_k: 20,
        repeat_penalty: 1.05,
        max_tokens,
        fact_mode: task.fact_mode(),
    }
}

/// Chat formats Writiq knows how to render for local models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChatFormat {
    /// ChatML with an empty reasoning block (Qwen 3 / 3.5 in non-thinking mode).
    ChatmlNoThink,
    /// Plain ChatML.
    Chatml,
    /// Gemma turn format (no system role: the system text is prepended to the user turn).
    Gemma,
}

pub fn render(format: ChatFormat, prompt: &Prompt) -> String {
    match format {
        ChatFormat::ChatmlNoThink => format!(
            "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n",
            prompt.system, prompt.user
        ),
        ChatFormat::Chatml => format!(
            "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",
            prompt.system, prompt.user
        ),
        ChatFormat::Gemma => format!(
            "<start_of_turn>user\n{}\n\n{}<end_of_turn>\n<start_of_turn>model\n",
            prompt.system, prompt.user
        ),
    }
}

/// Stop sequences for a chat format.
pub fn stop_sequences(format: ChatFormat) -> &'static [&'static str] {
    match format {
        ChatFormat::ChatmlNoThink | ChatFormat::Chatml => &["<|im_end|>", "<|im_start|>", "<|endoftext|>"],
        ChatFormat::Gemma => &["<end_of_turn>", "<start_of_turn>"],
    }
}

/// Remove the wrappers small models sometimes add around their answer.
pub fn clean_output(task: &Task, original: &str, raw: &str) -> String {
    let mut s = raw.to_string();
    // Reasoning blocks.
    while let (Some(a), Some(b)) = (s.find("<think>"), s.find("</think>")) {
        if b > a {
            s.replace_range(a..b + "</think>".len(), "");
        } else {
            break;
        }
    }
    for marker in ["<|im_end|>", "<|endoftext|>", "<end_of_turn>"] {
        if let Some(i) = s.find(marker) {
            s.truncate(i);
        }
    }
    let mut s = s.trim().to_string();

    // Code fences.
    if s.starts_with("```") {
        if let Some(nl) = s.find('\n') {
            s = s[nl + 1..].to_string();
        }
        if let Some(end) = s.rfind("```") {
            s.truncate(end);
        }
        s = s.trim().to_string();
    }

    // Preambles such as "Here is the corrected text:".
    let preamble_starts = [
        "here is", "here's", "sure", "certainly", "of course", "corrected text", "corrected version",
        "rewritten text", "revised text", "paraphrased", "translation", "translated text", "output",
        "edited text", "improved text", "the corrected", "the revised", "the rewritten", "text:",
    ];
    loop {
        let first_line = s.lines().next().unwrap_or("").trim().to_lowercase();
        let is_preamble = !first_line.is_empty()
            && first_line.len() < 90
            && (first_line.ends_with(':') || first_line.ends_with(":**"))
            && preamble_starts.iter().any(|p| first_line.trim_start_matches(['*', '#', ' ']).starts_with(p));
        if is_preamble {
            s = s.lines().skip(1).collect::<Vec<_>>().join("\n").trim().to_string();
        } else {
            break;
        }
    }
    if let Some(rest) = s.strip_prefix("Text:") {
        s = rest.trim().to_string();
    }

    // Trailing offers ("Let me know if…").
    let trailing = ["let me know", "i hope this", "feel free", "if you need", "note:"];
    while let Some(last) = s.lines().last() {
        let l = last.trim().to_lowercase();
        if s.lines().count() > 1 && trailing.iter().any(|t| l.starts_with(t)) {
            let n = s.lines().count();
            s = s.lines().take(n - 1).collect::<Vec<_>>().join("\n").trim_end().to_string();
        } else {
            break;
        }
    }

    // Wrapping quotes the original didn't have.
    let quoted = |x: &str| {
        (x.starts_with('"') && x.ends_with('"')) || (x.starts_with('\u{201c}') && x.ends_with('\u{201d}'))
    };
    if task.replaces_text() && quoted(&s) && !quoted(original.trim()) && s.chars().count() >= 2 {
        let mut cs: Vec<char> = s.chars().collect();
        cs.remove(0);
        cs.pop();
        let inner: String = cs.into_iter().collect();
        if !inner.contains('"') && !inner.contains('\u{201c}') {
            s = inner.trim().to_string();
        }
    }

    // Keep the original's trailing newline habits: no trailing whitespace added.
    if task.replaces_text() {
        let lead: String = original.chars().take_while(|c| c.is_whitespace()).collect();
        let trail: String = original.chars().rev().take_while(|c| c.is_whitespace()).collect::<Vec<_>>().into_iter().rev().collect();
        if !original.trim().is_empty() {
            s = format!("{lead}{s}{trail}");
        }
    }
    s
}

/// A piece of a long text, processed separately by chunked tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chunk {
    /// Byte offsets into the original text.
    pub start: usize,
    pub end: usize,
    /// Whether the chunk contains words (whitespace-only chunks are passed through).
    pub has_text: bool,
}

/// Split `text` into chunks of at most `max_chars` characters, at paragraph boundaries where
/// possible and sentence boundaries otherwise. Separators are separate, text-free chunks so the
/// original layout can be reassembled exactly.
pub fn chunks(text: &str, max_chars: usize) -> Vec<Chunk> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut pos = 0usize;
    while pos < text.len() {
        // separator run
        let sep_end = pos + text[pos..].find(|c: char| !c.is_whitespace()).unwrap_or(text.len() - pos);
        if sep_end > pos {
            out.push(Chunk { start: pos, end: sep_end, has_text: false });
            pos = sep_end;
            if pos >= text.len() {
                break;
            }
        }
        // paragraph until next newline
        let para_end = text[pos..].find('\n').map(|i| pos + i).unwrap_or(text.len());
        let para = &text[pos..para_end];
        // trim trailing spaces into separator
        let trimmed_len = para.trim_end().len();
        let body_end = pos + trimmed_len;
        if para[..trimmed_len].chars().count() <= max_chars {
            out.push(Chunk { start: pos, end: body_end, has_text: true });
        } else {
            // split by sentences: boundaries after ". ", "! ", "? "
            let mut cuts: Vec<usize> = Vec::new();
            let mut i = pos;
            while i + 1 < body_end {
                let c = bytes[i];
                if (c == b'.' || c == b'!' || c == b'?') && bytes[i + 1] == b' ' {
                    cuts.push(i + 1);
                }
                i += 1;
            }
            cuts.push(body_end);
            let mut s = pos;
            let mut prev = pos;
            for &cut in &cuts {
                if text[s..cut].chars().count() > max_chars && prev > s {
                    out.push(Chunk { start: s, end: prev, has_text: true });
                    out.push(Chunk { start: prev, end: prev + 1, has_text: false });
                    s = prev + 1;
                }
                prev = cut;
            }
            out.push(Chunk { start: s, end: body_end, has_text: true });
        }
        pos = body_end;
    }
    // merge consecutive separators
    let mut merged: Vec<Chunk> = Vec::new();
    for c in out {
        if let Some(l) = merged.last_mut() {
            if !l.has_text && !c.has_text && l.end == c.start {
                l.end = c.end;
                continue;
            }
        }
        merged.push(c);
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_preamble_and_quotes() {
        let t = Task::Fix;
        assert_eq!(clean_output(&t, "i has a apple", "Here is the corrected text:\n\"I have an apple.\""), "I have an apple.");
        assert_eq!(clean_output(&t, "x", "<think>hmm</think>\nDone."), "Done.");
        assert_eq!(clean_output(&t, "hi there", "Hi there.\n\nLet me know if you need anything else!"), "Hi there.");
    }

    #[test]
    fn keeps_quotes_when_original_had_them() {
        let t = Task::Fix;
        assert_eq!(clean_output(&t, "\"hello\" she said", "\"Hello,\" she said."), "\"Hello,\" she said.");
    }

    #[test]
    fn chunks_reassemble_exactly() {
        let text = "First paragraph here.\n\nSecond one is a bit longer. It has two sentences.\n  \nThird.";
        let cs = chunks(text, 30);
        let rebuilt: String = cs.iter().map(|c| &text[c.start..c.end]).collect();
        assert_eq!(rebuilt, text);
        assert!(cs.iter().filter(|c| c.has_text).all(|c| text[c.start..c.end].chars().count() <= 30 || !text[c.start..c.end].contains(". ")));
    }

    #[test]
    fn prompt_mentions_variety() {
        let p = build(&Task::Fix, "colour", Variety::British);
        assert!(p.user.contains("British English"));
        assert!(p.temperature < 0.2);
        let r = render(ChatFormat::ChatmlNoThink, &p);
        assert!(r.ends_with("<think>\n\n</think>\n\n"));
    }
}
