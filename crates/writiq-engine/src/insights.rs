//! Document insights: length, reading time, readability and tone signals.
//!
//! Everything here is a transparent heuristic, computed locally. Surfaces should present the
//! numbers as signals ("12 hedging words") rather than verdicts ("you sound weak").

use serde::Serialize;

use crate::text::{self, TokKind};

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Insights {
    pub words: usize,
    pub characters: usize,
    pub characters_no_spaces: usize,
    pub sentences: usize,
    pub paragraphs: usize,
    /// Minutes at 238 words per minute (average adult silent reading speed).
    pub reading_minutes: f32,
    /// Minutes at 140 words per minute (comfortable presentation pace).
    pub speaking_minutes: f32,
    pub avg_sentence_words: f32,
    pub longest_sentence_words: usize,
    /// Flesch Reading Ease (higher = easier; 60–70 is plain English).
    pub reading_ease: f32,
    /// Flesch–Kincaid grade level.
    pub grade_level: f32,
    /// A plain-language label for the reading ease.
    pub readability_label: String,
    /// Share of sentences that look passive (0–1).
    pub passive_ratio: f32,
    pub passive_sentences: usize,
    /// Words like "just", "maybe", "I think" that soften statements.
    pub hedges: Vec<WordCount>,
    /// Polite markers such as "please" and "thank you".
    pub politeness: usize,
    /// Exclamation marks.
    pub exclamations: usize,
    /// Contractions (it's, don't): a signal of informality.
    pub contractions: usize,
    /// 0 (very informal) – 100 (very formal), a heuristic.
    pub formality: u8,
    /// Distinct words / total words (0–1).
    pub vocabulary_variety: f32,
    /// Words used noticeably often (excluding common function words).
    pub repeated_words: Vec<WordCount>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct WordCount {
    pub word: String,
    pub count: usize,
}

const HEDGES: &[&[&str]] = &[
    &["just"], &["maybe"], &["perhaps"], &["possibly"], &["probably"], &["somewhat"], &["kind", "of"],
    &["sort", "of"], &["i", "think"], &["i", "guess"], &["i", "feel"], &["i", "believe"], &["a", "bit"],
    &["a", "little"], &["actually"], &["basically"], &["hopefully"], &["seems"], &["might"],
];

const STOP: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "of", "to", "in", "on", "at", "for", "with", "by", "is",
    "are", "was", "were", "be", "been", "it", "its", "this", "that", "i", "you", "he", "she", "we",
    "they", "me", "him", "her", "us", "them", "my", "your", "our", "their", "as", "from", "not",
    "have", "has", "had", "do", "does", "did", "will", "would", "can", "could", "so", "if", "then",
    "there", "what", "which", "who", "all", "any", "some", "no", "just", "also", "more", "very",
    "about", "into", "than", "too", "up", "out", "am", "i'm", "it's", "don't",
];

const BE_FORMS: &[&str] = &["is", "are", "was", "were", "be", "been", "being", "am"];

/// Rough English syllable count (vowel-group heuristic with common corrections).
pub fn syllables(word: &str) -> usize {
    let w: Vec<char> = word.to_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).collect();
    if w.is_empty() {
        return 0;
    }
    if w.len() <= 3 {
        return 1;
    }
    let is_vowel = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    let mut count = 0;
    let mut prev = false;
    for &c in &w {
        let v = is_vowel(c);
        if v && !prev {
            count += 1;
        }
        prev = v;
    }
    let s: String = w.iter().collect();
    if s.ends_with('e') && !s.ends_with("le") && !s.ends_with("ee") && count > 1 {
        count -= 1;
    }
    if (s.ends_with("ed") && !s.ends_with("ted") && !s.ends_with("ded")) && count > 1 {
        count -= 1;
    }
    count.max(1)
}

fn looks_like_participle(w: &str) -> bool {
    const IRREGULAR: &[&str] = &[
        "done", "made", "given", "taken", "written", "seen", "known", "shown", "built", "sent",
        "found", "held", "kept", "left", "lost", "paid", "said", "sold", "told", "thought",
        "brought", "bought", "caught", "taught", "chosen", "driven", "eaten", "forgotten", "hidden",
        "spoken", "stolen", "broken", "frozen", "begun", "run", "set", "put", "cut", "read", "led",
        "fed", "met", "won", "drawn", "grown", "thrown", "worn", "torn", "born", "hurt", "beaten",
    ];
    (w.len() > 4 && w.ends_with("ed")) || IRREGULAR.contains(&w)
}

pub fn analyze(text_in: &str) -> Insights {
    let chars: Vec<char> = text_in.chars().collect();
    let toks = text::tokenize(&chars);
    let sents = text::sentences(&toks);

    let words: Vec<&text::Tok> = toks.iter().filter(|t| matches!(t.kind, TokKind::Word | TokKind::Number)).collect();
    let n_words = words.len();
    let n_sent = sents.len().max(if n_words > 0 { 1 } else { 0 });
    let paragraphs = text_in
        .split("\n\n")
        .filter(|p| p.chars().any(|c| c.is_alphanumeric()))
        .count();

    let syll: usize = words.iter().filter(|t| t.kind == TokKind::Word).map(|t| syllables(&t.text)).sum();
    let wps = if n_sent > 0 { n_words as f32 / n_sent as f32 } else { 0.0 };
    let spw = if n_words > 0 { syll as f32 / n_words as f32 } else { 0.0 };
    let (ease, grade) = if n_words > 0 {
        (
            (206.835 - 1.015 * wps - 84.6 * spw).clamp(0.0, 100.0),
            (0.39 * wps + 11.8 * spw - 15.59).max(0.0),
        )
    } else {
        (0.0, 0.0)
    };

    let mut longest = 0usize;
    let mut passive = 0usize;
    for s in &sents {
        let sw: Vec<&text::Tok> = toks[s.tok_start..s.tok_end]
            .iter()
            .filter(|t| matches!(t.kind, TokKind::Word | TokKind::Number))
            .collect();
        longest = longest.max(sw.len());
        // be-form followed (within two words) by a participle
        let mut is_passive = false;
        for (i, t) in sw.iter().enumerate() {
            if BE_FORMS.contains(&t.lower.as_str()) {
                for k in 1..=2 {
                    if let Some(n) = sw.get(i + k) {
                        if looks_like_participle(&n.lower) {
                            is_passive = true;
                            break;
                        }
                        if !n.lower.ends_with("ly") && k == 1 && !matches!(n.lower.as_str(), "not" | "being" | "been" | "also") {
                            break;
                        }
                    }
                }
            }
        }
        if is_passive {
            passive += 1;
        }
    }

    // Hedges
    let lw: Vec<&str> = words.iter().map(|t| t.lower.as_str()).collect();
    let mut hedges = Vec::new();
    for h in HEDGES {
        let mut c = 0;
        for i in 0..lw.len() {
            if i + h.len() <= lw.len() && lw[i..i + h.len()] == **h {
                c += 1;
            }
        }
        if c > 0 {
            hedges.push(WordCount { word: h.join(" "), count: c });
        }
    }
    hedges.sort_by(|a, b| b.count.cmp(&a.count));

    let politeness = lw.iter().filter(|w| matches!(**w, "please" | "thanks" | "thank" | "kindly" | "appreciate" | "grateful" | "sorry")).count();
    let exclamations = toks.iter().filter(|t| t.text == "!").count();
    let contractions = words.iter().filter(|t| t.lower.contains('\'') && !t.lower.ends_with("'s")).count();

    // Formality heuristic: start neutral, adjust by signals per 100 words.
    let per100 = |n: usize| if n_words > 0 { n as f32 * 100.0 / n_words as f32 } else { 0.0 };
    let first_second = lw.iter().filter(|w| matches!(**w, "i" | "you" | "we" | "me" | "my" | "your" | "us" | "our")).count();
    let slang = lw.iter().filter(|w| matches!(**w, "gonna" | "wanna" | "gotta" | "yeah" | "yep" | "nope" | "cool" | "awesome" | "lol" | "btw" | "u" | "ur" | "pls" | "plz" | "hey" | "ok" | "okay" | "stuff" | "kinda" | "sorta")).count();
    let long_words = words.iter().filter(|t| t.kind == TokKind::Word && syllables(&t.text) >= 3).count();
    let mut formality = 55.0
        - per100(contractions) * 4.0
        - per100(slang) * 8.0
        - per100(exclamations) * 5.0
        - per100(first_second) * 0.8
        + per100(long_words) * 0.9;
    if n_words == 0 {
        formality = 50.0;
    }

    // Vocabulary
    let content_words: Vec<&str> = lw.iter().copied().filter(|w| w.len() > 2 && !STOP.contains(w)).collect();
    let mut counts: std::collections::HashMap<&str, usize> = Default::default();
    for w in &content_words {
        *counts.entry(w).or_default() += 1;
    }
    let distinct = lw.iter().collect::<std::collections::HashSet<_>>().len();
    let threshold = (n_words / 120).max(3);
    let mut repeated: Vec<WordCount> = counts
        .iter()
        .filter(|(_, c)| **c >= threshold)
        .map(|(w, c)| WordCount { word: w.to_string(), count: *c })
        .collect();
    repeated.sort_by(|a, b| b.count.cmp(&a.count).then(a.word.cmp(&b.word)));
    repeated.truncate(8);

    Insights {
        words: n_words,
        characters: chars.len(),
        characters_no_spaces: chars.iter().filter(|c| !c.is_whitespace()).count(),
        sentences: if n_words == 0 { 0 } else { n_sent },
        paragraphs,
        reading_minutes: n_words as f32 / 238.0,
        speaking_minutes: n_words as f32 / 140.0,
        avg_sentence_words: wps,
        longest_sentence_words: longest,
        reading_ease: ease,
        grade_level: grade,
        readability_label: readability_label(ease, n_words).to_string(),
        passive_ratio: if n_sent > 0 { passive as f32 / n_sent as f32 } else { 0.0 },
        passive_sentences: passive,
        hedges,
        politeness,
        exclamations,
        contractions,
        formality: formality.clamp(0.0, 100.0).round() as u8,
        vocabulary_variety: if n_words > 0 { distinct as f32 / n_words as f32 } else { 0.0 },
        repeated_words: repeated,
    }
}

fn readability_label(ease: f32, words: usize) -> &'static str {
    if words == 0 {
        return "—";
    }
    match ease as u32 {
        90..=100 => "Very easy",
        80..=89 => "Easy",
        70..=79 => "Fairly easy",
        60..=69 => "Plain English",
        50..=59 => "Fairly difficult",
        30..=49 => "Difficult",
        _ => "Very difficult",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syllable_counts() {
        assert_eq!(syllables("cat"), 1);
        assert_eq!(syllables("writing"), 2);
        assert_eq!(syllables("intelligence"), 4);
        assert_eq!(syllables("table"), 2);
    }

    #[test]
    fn basic_counts() {
        let i = analyze("The report was written by the team. We think it is maybe a bit long!");
        assert_eq!(i.words, 15);
        assert_eq!(i.sentences, 2);
        assert_eq!(i.passive_sentences, 1);
        assert!(i.hedges.iter().any(|h| h.word == "maybe"));
        assert_eq!(i.exclamations, 1);
    }

    #[test]
    fn empty_text() {
        let i = analyze("");
        assert_eq!(i.words, 0);
        assert_eq!(i.sentences, 0);
    }
}
