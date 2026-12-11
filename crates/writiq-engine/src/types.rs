//! Public data types shared by every Writiq surface (desktop, Android, browser).
//!
//! Every offset that crosses the engine boundary is expressed in **UTF-16 code units**,
//! because both JavaScript and the JVM index strings that way. Internally the engine works
//! with Unicode scalar values (`char`) and converts at the edge (see [`crate::offsets`]).

use serde::{Deserialize, Serialize};

/// The English variety the writer uses. Spelling and regional vocabulary follow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Variety {
    #[default]
    #[serde(rename = "en-US")]
    American,
    #[serde(rename = "en-GB")]
    British,
    #[serde(rename = "en-CA")]
    Canadian,
    #[serde(rename = "en-AU")]
    Australian,
    #[serde(rename = "en-IN")]
    Indian,
}

impl Variety {
    pub fn code(self) -> &'static str {
        match self {
            Variety::American => "en-US",
            Variety::British => "en-GB",
            Variety::Canadian => "en-CA",
            Variety::Australian => "en-AU",
            Variety::Indian => "en-IN",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Variety::American => "American English",
            Variety::British => "British English",
            Variety::Canadian => "Canadian English",
            Variety::Australian => "Australian English",
            Variety::Indian => "Indian English",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_ascii_lowercase().replace('_', "-").as_str() {
            "en-us" | "us" | "american" => Some(Variety::American),
            "en-gb" | "gb" | "uk" | "en-uk" | "british" => Some(Variety::British),
            "en-ca" | "ca" | "canadian" => Some(Variety::Canadian),
            "en-au" | "au" | "australian" => Some(Variety::Australian),
            "en-in" | "in" | "indian" => Some(Variety::Indian),
            _ => None,
        }
    }

    pub(crate) fn harper(self) -> harper_core::Dialect {
        match self {
            Variety::American => harper_core::Dialect::American,
            Variety::British => harper_core::Dialect::British,
            Variety::Canadian => harper_core::Dialect::Canadian,
            Variety::Australian => harper_core::Dialect::Australian,
            Variety::Indian => harper_core::Dialect::Indian,
        }
    }
}

/// Who will read the text. Regional expressions are only pointed out when the
/// audience is unlikely to share the writer's variety.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Audience {
    /// Readers who share the writer's variety. Regional usage is never flagged.
    #[default]
    Local,
    /// An international readership. Expressions that are clear only in one region are noted.
    Global,
}

/// Whether the input is plain text or Markdown (code spans and blocks are skipped).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Markup {
    #[default]
    Plain,
    Markdown,
}

/// How much advice the writer wants beyond objective errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum Strictness {
    /// Only correctness: spelling, grammar, punctuation.
    Relaxed,
    /// Correctness plus the clarity advice with the best signal-to-noise ratio.
    #[default]
    Balanced,
    /// Everything, including stylistic preferences.
    Thorough,
}

/// The four families of advice Writiq gives. Each has its own colour in every UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    /// Objective errors: spelling, grammar, punctuation, agreement.
    Correctness,
    /// Wordiness, redundancy, hard-to-read sentences.
    Clarity,
    /// Preferences and polish.
    Style,
    /// Expressions that depend on the reader's region.
    Audience,
}

/// Engine configuration. Every field has a sensible default, so `{}` is a valid config.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub variety: Variety,
    pub audience: Audience,
    pub markup: Markup,
    pub strictness: Strictness,
    /// Rule identifiers (e.g. `harper.SpellCheck`, `writiq.StativeProgressive`) the writer turned off.
    pub disabled_rules: Vec<String>,
    /// Rules that are off by default (e.g. `harper.OxfordComma`) that the writer turned on.
    pub enabled_rules: Vec<String>,
    /// Categories the writer turned off entirely.
    pub disabled_categories: Vec<Category>,
    /// Words the writer taught Writiq (names, jargon, words from other languages).
    pub personal_words: Vec<String>,
    /// Skip spelling advice inside sentences written mostly in another language
    /// (e.g. romanised Hindi), instead of flagging every word.
    pub respect_other_languages: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            variety: Variety::default(),
            audience: Audience::default(),
            markup: Markup::default(),
            strictness: Strictness::default(),
            disabled_rules: Vec::new(),
            enabled_rules: Vec::new(),
            disabled_categories: Vec::new(),
            personal_words: Vec::new(),
            respect_other_languages: true,
        }
    }
}

/// One piece of advice about a span of text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    /// Stable fingerprint of the rule and the flagged text, used for "ignore" lists.
    pub id: String,
    /// Start offset, UTF-16 code units.
    pub start: usize,
    /// End offset (exclusive), UTF-16 code units.
    pub end: usize,
    pub category: Category,
    /// Fine-grained kind, e.g. `spelling`, `grammar`, `wordiness`.
    pub kind: String,
    /// Rule identifier, namespaced by origin.
    pub rule: String,
    /// Short human title, e.g. "Spelling" or "Verb form".
    pub title: String,
    /// One-sentence description of the problem.
    pub message: String,
    /// Optional longer explanation for learners.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// The flagged text.
    pub original: String,
    /// Full replacements for `[start, end)`, best first. Empty when only advice is given.
    pub replacements: Vec<String>,
    /// Lower is more important.
    pub priority: u8,
}

/// A stretch of text that appears to be written in another language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForeignSpan {
    pub start: usize,
    pub end: usize,
}

/// The result of checking a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub issues: Vec<Issue>,
    pub foreign_spans: Vec<ForeignSpan>,
    /// Set when the text consistently uses the spelling of another variety than the configured
    /// one (e.g. "colour", "travelled" while American English is selected).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variety_hint: Option<Variety>,
    /// Engine-side processing time in microseconds (useful for diagnostics; never transmitted).
    pub elapsed_micros: u64,
}
