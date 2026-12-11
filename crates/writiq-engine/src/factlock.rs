//! Fact lock: a deterministic meaning guard for AI rewrites.
//!
//! Language models occasionally change a time, drop a "not", or invent a detail while
//! rewriting. Writiq extracts the facts a rewrite must preserve — numbers, dates, times,
//! names, links, e-mail addresses, handles, quotations, code and negations — and compares
//! them with the model's output before the writer accepts it.

use serde::{Deserialize, Serialize};

use crate::text::{self, TokKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum FactKind {
    Number,
    Date,
    Link,
    Email,
    Handle,
    Name,
    Quote,
    Code,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct Fact {
    pub kind: FactKind,
    /// As written in the source (or output, for added facts).
    pub text: String,
    /// Normalised form used for comparison.
    #[serde(skip)]
    pub key: String,
}

/// How strictly to compare, depending on the task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FactMode {
    /// Fix, improve, paraphrase, change tone, shorten, simplify: everything must survive and
    /// nothing may be invented.
    Strict,
    /// Summaries may drop details, but must not invent them.
    Summary,
    /// Expansions may add wording, but must keep every fact.
    Expand,
    /// Translations keep numbers, links, e-mails and handles; names may be transliterated.
    Translate,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FactReport {
    /// Facts from the original that are missing from the rewrite.
    pub missing: Vec<Fact>,
    /// Facts in the rewrite that were not in the original.
    pub added: Vec<Fact>,
    /// The rewrite appears to have lost a negation ("not", "never", "no"…).
    pub negation_changed: bool,
    /// True when nothing suspicious was found.
    pub ok: bool,
}

const MONTHS: &[(&str, &str)] = &[
    ("january", "jan"), ("february", "feb"), ("march", "mar"), ("april", "apr"), ("may", "may"),
    ("june", "jun"), ("july", "jul"), ("august", "aug"), ("september", "sep"), ("october", "oct"),
    ("november", "nov"), ("december", "dec"),
];
const DAYS: &[(&str, &str)] = &[
    ("monday", "mon"), ("tuesday", "tue"), ("wednesday", "wed"), ("thursday", "thu"),
    ("friday", "fri"), ("saturday", "sat"), ("sunday", "sun"),
];
const NUMBER_WORDS: &[(&str, &str)] = &[
    ("zero", "0"), ("one", "1"), ("two", "2"), ("three", "3"), ("four", "4"), ("five", "5"),
    ("six", "6"), ("seven", "7"), ("eight", "8"), ("nine", "9"), ("ten", "10"), ("eleven", "11"),
    ("twelve", "12"), ("thirteen", "13"), ("fourteen", "14"), ("fifteen", "15"), ("sixteen", "16"),
    ("seventeen", "17"), ("eighteen", "18"), ("nineteen", "19"), ("twenty", "20"), ("thirty", "30"),
    ("forty", "40"), ("fifty", "50"), ("hundred", "100"), ("thousand", "1000"),
    ("first", "1"), ("second", "2"), ("third", "3"), ("fourth", "4"), ("fifth", "5"), ("half", "0.5"),
    ("noon", "12"), ("midnight", "0"),
];
const NEGATIONS: &[&str] = &[
    "not", "no", "never", "none", "nobody", "nothing", "neither", "nor", "nowhere", "without",
    "cannot", "can't", "won't", "don't", "doesn't", "didn't", "isn't", "aren't", "wasn't",
    "weren't", "shouldn't", "wouldn't", "couldn't", "haven't", "hasn't", "hadn't", "mustn't",
    "unable", "fail", "failed", "neednt", "needn't",
];
/// Capitalised words that are not names.
const NOT_NAMES: &[&str] = &[
    "i", "i'm", "i've", "i'll", "i'd", "ok", "okay", "mr", "mrs", "ms", "dr", "the", "a", "an",
    "please", "thanks", "hi", "hello", "dear", "regards", "best", "sincerely", "yes", "no",
];

fn month_or_day(w: &str) -> Option<&'static str> {
    MONTHS
        .iter()
        .chain(DAYS.iter())
        .find(|(full, abbr)| w == *full || w == *abbr)
        .map(|(full, _)| *full)
}

fn number_key(s: &str) -> String {
    let lower = s.to_lowercase();
    let cleaned: String = lower.chars().filter(|c| *c != ',' && *c != ' ').collect();
    // 3pm == 3 pm == 3:00 pm; 10% stays; ₹500 == 500 (currency symbol tokens are separate)
    let cleaned = cleaned.trim_end_matches('.').replace(":00", "");
    cleaned
}

/// Extract the facts in `text`.
pub fn extract(text_in: &str) -> (Vec<Fact>, usize) {
    let mut facts: Vec<Fact> = Vec::new();
    let chars: Vec<char> = text_in.chars().collect();

    // Links, e-mails, handles and code spans by scanning whitespace-separated chunks.
    for raw in text_in.split_whitespace() {
        let w = raw.trim_matches(|c: char| matches!(c, ',' | ';' | ')' | '(' | '"' | '\'' | '“' | '”' | '!' | '?' | '<' | '>'));
        let w_noperiod = w.trim_end_matches('.');
        if w_noperiod.starts_with("http://") || w_noperiod.starts_with("https://") || w_noperiod.starts_with("www.") {
            facts.push(Fact { kind: FactKind::Link, text: w_noperiod.to_string(), key: w_noperiod.to_lowercase() });
        } else if w_noperiod.contains('@') && w_noperiod.contains('.') && !w_noperiod.starts_with('@') {
            facts.push(Fact { kind: FactKind::Email, text: w_noperiod.to_string(), key: w_noperiod.to_lowercase() });
        } else if (w_noperiod.starts_with('@') || w_noperiod.starts_with('#')) && w_noperiod.len() > 1 {
            facts.push(Fact { kind: FactKind::Handle, text: w_noperiod.to_string(), key: w_noperiod.to_lowercase() });
        }
    }
    // Quotations ("…" or “…”) and `code`.
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let close = match c {
            '"' => Some('"'),
            '“' => Some('”'),
            '`' => Some('`'),
            _ => None,
        };
        if let Some(close) = close {
            if let Some(j) = chars[i + 1..].iter().position(|&x| x == close) {
                let inner: String = chars[i + 1..i + 1 + j].iter().collect();
                let words = inner.split_whitespace().count();
                if !inner.trim().is_empty() && (c == '`' || words >= 2) && words <= 40 {
                    facts.push(Fact {
                        kind: if c == '`' { FactKind::Code } else { FactKind::Quote },
                        key: inner.trim().to_lowercase(),
                        text: inner.trim().to_string(),
                    });
                }
                i += j + 2;
                continue;
            }
        }
        i += 1;
    }

    let toks = text::tokenize(&chars);
    let sents = text::sentences(&toks);
    let sentence_starts: std::collections::HashSet<usize> = sents.iter().map(|s| s.tok_start).collect();
    let mut negations = 0usize;
    let mut k = 0;
    while k < toks.len() {
        let t = &toks[k];
        match t.kind {
            TokKind::Number => {
                // Merge "3 pm", "10 %", "5 k".
                // `joined` is the comparison form ("3pm"); `shown` keeps the writer's spacing ("3 pm").
                let mut joined = t.text.clone();
                let mut shown = t.text.clone();
                let mut end = k;
                if let Some(n) = toks.get(k + 2) {
                    if toks[k + 1].kind == TokKind::Space
                        && matches!(n.lower.as_str(), "am" | "pm" | "a.m" | "p.m" | "%" | "percent" | "k" | "lakh" | "crore" | "million" | "billion")
                    {
                        joined = format!("{}{}", t.text, n.lower.replace("percent", "%"));
                        shown = format!("{} {}", t.text, n.text);
                        end = k + 2;
                    }
                }
                if let Some(n) = toks.get(k + 1) {
                    if n.text == "%" {
                        joined = format!("{}%", t.text);
                        shown = joined.clone();
                        end = k + 1;
                    }
                }
                facts.push(Fact { kind: FactKind::Number, key: number_key(&joined), text: shown });
                k = end + 1;
                continue;
            }
            TokKind::Word => {
                if NEGATIONS.contains(&t.lower.as_str()) || t.lower.ends_with("n't") {
                    negations += 1;
                }
                if let Some(full) = month_or_day(&t.lower) {
                    if t.is_capitalized() {
                        facts.push(Fact { kind: FactKind::Date, text: t.text.clone(), key: full.to_string() });
                        k += 1;
                        continue;
                    }
                }
                // Names: capitalised words not at the start of a sentence (sequences merged).
                let at_start = sentence_starts.contains(&k)
                    || (k > 0 && toks[..k].iter().rev().take_while(|x| x.kind != TokKind::Word).any(|x| x.kind == TokKind::Newline));
                if t.is_capitalized() && !at_start && !NOT_NAMES.contains(&t.lower.as_str()) {
                    let mut j = k;
                    let mut parts = vec![t.text.clone()];
                    while j + 2 < toks.len()
                        && toks[j + 1].kind == TokKind::Space
                        && toks[j + 2].kind == TokKind::Word
                        && toks[j + 2].is_capitalized()
                    {
                        parts.push(toks[j + 2].text.clone());
                        j += 2;
                    }
                    let name = parts.join(" ");
                    facts.push(Fact { kind: FactKind::Name, key: name.to_lowercase(), text: name });
                    k = j + 1;
                    continue;
                }
                // Acronyms at the start of a sentence are names too (e.g. "NASA said").
                if at_start && t.text.chars().count() >= 2 && t.text.chars().all(|c| c.is_uppercase() || c.is_ascii_digit()) {
                    facts.push(Fact { kind: FactKind::Name, key: t.lower.clone(), text: t.text.clone() });
                }
            }
            _ => {}
        }
        k += 1;
    }
    // Remove duplicates while keeping first occurrence order.
    let mut seen = std::collections::HashSet::new();
    facts.retain(|f| seen.insert((f.kind, f.key.clone())));
    (facts, negations)
}

fn present(fact: &Fact, others: &[Fact], other_text_lower: &str) -> bool {
    if others.iter().any(|o| o.key == fact.key) {
        return true;
    }
    match fact.kind {
        FactKind::Number => {
            // "2" ↔ "two", "3pm" ↔ "3 p.m."
            if let Some((word, _)) = NUMBER_WORDS.iter().find(|(_, d)| *d == fact.key) {
                if contains_word(other_text_lower, word) {
                    return true;
                }
            }
            let digits: String = fact.key.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
            others.iter().any(|o| o.kind == FactKind::Number && o.key.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect::<String>() == digits && !digits.is_empty())
        }
        FactKind::Name => {
            // A name survives if all of its words appear (possessives and reordering allowed).
            fact.key.split(' ').all(|part| contains_word(other_text_lower, part))
        }
        FactKind::Date => contains_word(other_text_lower, &fact.key)
            || MONTHS.iter().chain(DAYS.iter()).any(|(f, a)| *f == fact.key && contains_word(other_text_lower, a)),
        FactKind::Quote | FactKind::Code => other_text_lower.contains(&fact.key),
        _ => other_text_lower.contains(&fact.key),
    }
}

fn contains_word(hay: &str, needle: &str) -> bool {
    hay.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .any(|w| w == needle || w.trim_end_matches("'s") == needle)
}

/// Compare an original text with a rewrite.
pub fn compare(original: &str, rewrite: &str, mode: FactMode) -> FactReport {
    let (src, src_neg) = extract(original);
    let (out, out_neg) = extract(rewrite);
    let src_lower = original.to_lowercase();
    let out_lower = rewrite.to_lowercase();

    let relevant = |f: &Fact| match mode {
        FactMode::Translate => matches!(f.kind, FactKind::Number | FactKind::Link | FactKind::Email | FactKind::Handle | FactKind::Code),
        _ => true,
    };

    let missing: Vec<Fact> = if matches!(mode, FactMode::Summary) {
        Vec::new()
    } else {
        src.iter().filter(|f| relevant(f) && !present(f, &out, &out_lower)).cloned().collect()
    };
    let added: Vec<Fact> = if matches!(mode, FactMode::Expand) {
        Vec::new()
    } else {
        out.iter()
            .filter(|f| relevant(f) && f.kind != FactKind::Quote && !present(f, &src, &src_lower))
            // A capitalised word that appears lower-case in the source is not a new name.
            .filter(|f| !(f.kind == FactKind::Name && f.key.split(' ').all(|p| contains_word(&src_lower, p))))
            .cloned()
            .collect()
    };
    let negation_changed = !matches!(mode, FactMode::Translate | FactMode::Summary | FactMode::Expand)
        && src_neg > out_neg
        && (out_neg == 0 || src_neg - out_neg >= 2);
    let ok = missing.is_empty() && added.is_empty() && !negation_changed;
    FactReport { missing, added, negation_changed, ok }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_changed_time() {
        let r = compare(
            "Let's meet Priya at 3 pm on Friday to discuss the $2,000 budget.",
            "Let's meet Priya at 4 pm on Friday to discuss the $2,000 budget.",
            FactMode::Strict,
        );
        assert!(!r.ok);
        assert!(r.missing.iter().any(|f| f.text == "3 pm"));
        assert!(r.added.iter().any(|f| f.text == "4 pm"));
    }

    #[test]
    fn accepts_faithful_rewrite() {
        let r = compare(
            "Let's meet Priya at 3 pm on Friday to discuss the $2,000 budget.",
            "Could we meet Priya on Friday at 3 pm to talk about the $2000 budget?",
            FactMode::Strict,
        );
        assert!(r.ok, "{r:?}");
    }

    #[test]
    fn detects_lost_negation() {
        let r = compare("We will not ship the update this week.", "We will ship the update this week.", FactMode::Strict);
        assert!(r.negation_changed);
        assert!(!r.ok);
    }

    #[test]
    fn number_words_count_as_preserved() {
        let r = compare("I have 2 brothers.", "I have two brothers.", FactMode::Strict);
        assert!(r.ok, "{r:?}");
    }

    #[test]
    fn detects_invented_name_and_link() {
        let r = compare(
            "Please send the file to me.",
            "Please send the file to John at https://example.com.",
            FactMode::Strict,
        );
        assert!(r.added.iter().any(|f| f.kind == FactKind::Name && f.text == "John"));
        assert!(r.added.iter().any(|f| f.kind == FactKind::Link));
    }

    #[test]
    fn summary_may_drop_details() {
        let r = compare("The meeting on Monday at 10 am covered the Q3 budget of 5 lakh.", "The meeting covered the budget.", FactMode::Summary);
        assert!(r.ok, "{r:?}");
    }

    #[test]
    fn translation_checks_numbers_only() {
        let r = compare("Meet Ravi at 5 pm.", "रवि से शाम 5 बजे मिलें।", FactMode::Translate);
        assert!(r.ok, "{r:?}");
    }
}
