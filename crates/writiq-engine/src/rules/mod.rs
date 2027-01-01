//! Writiq's own rules.
//!
//! Harper provides a broad, fast base of English rules. Writiq adds rules in four areas the
//! base does not cover well, each chosen for high precision:
//!
//! * [`learner`]: constructions common among people who speak English as an additional
//!   language (stative verbs in the continuous form, "suggest someone to", "cope up with", …).
//! * [`grammar`]: number, agreement, verb form and question order, where the base rules stay silent
//!   or offer a wrong word ("informations" → "deformations").
//! * [`audience`]: expressions that are perfectly normal in one variety of English (often
//!   Indian English) but may confuse readers elsewhere. These are only raised when the writer
//!   says their audience is global, or when the writer's own variety is different.
//! * [`concise`]: wordy phrases and redundancies with a clearly shorter equivalent.

pub mod audience;
pub mod concise;
pub mod grammar;
pub mod learner;

use crate::text::{Sentence, Tok, TokKind};
use crate::types::{Audience, Category, Config, Strictness, Variety};
use harper_core::spell::Dictionary;

/// Static description of a rule.
#[derive(Debug)]
pub struct RuleInfo {
    pub id: &'static str,
    pub category: Category,
    pub kind: &'static str,
    pub title: &'static str,
    pub explanation: &'static str,
    /// The lowest strictness level at which the rule is active.
    pub min_strictness: Strictness,
}

/// One match of a rule (char offsets).
#[derive(Debug, Clone)]
pub struct Hit {
    pub rule: &'static RuleInfo,
    pub start: usize,
    pub end: usize,
    pub message: String,
    pub replacements: Vec<String>,
}

/// Everything a rule may look at.
pub struct Ctx<'a> {
    pub chars: &'a [char],
    pub toks: &'a [Tok],
    pub sentences: &'a [Sentence],
    pub config: &'a Config,
    pub dict: &'a dyn Dictionary,
}

impl Ctx<'_> {
    /// Indices of non-whitespace tokens of a sentence.
    pub fn content(&self, s: &Sentence) -> Vec<usize> {
        crate::text::content_indices(self.toks, s)
    }

    pub fn is_verb(&self, word: &str) -> bool {
        self.dict.get_word_metadata_str(word).is_some_and(|m| m.is_verb())
    }

    pub fn is_noun(&self, word: &str) -> bool {
        self.dict.get_word_metadata_str(word).is_some_and(|m| m.is_noun())
    }

    /// Whether advice that is specific to `home` varieties should be shown.
    pub fn audience_needs(&self, home: &[Variety]) -> bool {
        !home.contains(&self.config.variety) || self.config.audience == Audience::Global
    }

    pub fn text(&self, start: usize, end: usize) -> String {
        self.chars[start..end].iter().collect()
    }
}

/// Run every Writiq rule.
pub fn run_all(ctx: &Ctx) -> Vec<Hit> {
    let mut hits = Vec::new();
    learner::run(ctx, &mut hits);
    grammar::run(ctx, &mut hits);
    audience::run(ctx, &mut hits);
    concise::run(ctx, &mut hits);
    hits
}

/// All rule descriptions (for settings screens and documentation).
pub fn all_rules() -> Vec<&'static RuleInfo> {
    let mut v = Vec::new();
    v.extend(learner::RULES.iter().copied());
    v.extend(grammar::RULES.iter().copied());
    v.extend(audience::RULES.iter().copied());
    v.extend(concise::RULES.iter().copied());
    v
}

/// Find every occurrence of a word sequence (case-insensitive) inside a sentence.
/// `pattern` items may contain alternatives separated by `|`. Returns `(first, last)` positions
/// into `content`.
pub fn find_seq(ctx: &Ctx, content: &[usize], pattern: &[&str]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if pattern.is_empty() || content.len() < pattern.len() {
        return out;
    }
    'outer: for i in 0..=content.len() - pattern.len() {
        for (k, p) in pattern.iter().enumerate() {
            let t = &ctx.toks[content[i + k]];
            if t.kind != TokKind::Word && t.kind != TokKind::Number {
                continue 'outer;
            }
            if !p.split('|').any(|alt| t.lower == alt) {
                continue 'outer;
            }
        }
        out.push((i, i + pattern.len() - 1));
    }
    out
}

/// Char span covered by content positions `a..=b`.
pub fn span_of(ctx: &Ctx, content: &[usize], a: usize, b: usize) -> (usize, usize) {
    (ctx.toks[content[a]].start, ctx.toks[content[b]].end)
}

/// The token at content position `i`, if any.
pub fn tok_at<'a>(ctx: &'a Ctx, content: &[usize], i: usize) -> Option<&'a Tok> {
    content.get(i).map(|&ix| &ctx.toks[ix])
}

/// Whether content position `i` is the first word of its sentence (ignoring opening quotes/brackets).
pub fn is_sentence_initial(ctx: &Ctx, content: &[usize], i: usize) -> bool {
    content[..i].iter().all(|&ix| {
        let t = &ctx.toks[ix];
        t.kind == TokKind::Punct && matches!(t.text.as_str(), "\"" | "'" | "“" | "‘" | "(" | "[" | "-" | "*" | "•")
    })
}
