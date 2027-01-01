//! The checking pipeline: Harper's rules + Writiq's rules → filtering → consolidation.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use harper_core::linting::{Lint, LintGroup, LintKind, Suggestion};
use harper_core::parsers::MarkdownOptions;
use harper_core::spell::{Dictionary, FstDictionary, MergedDictionary, MutableDictionary};
use harper_core::{DictWordMetadata, Document};

use crate::language;
use crate::offsets::Utf16Index;
use crate::rules::{self, Ctx};
use crate::spelling::{self, Ranked};
use crate::text;
use crate::types::*;

/// Harper rules Writiq turns off: either replaced by a Writiq rule, or too opinionated to show
/// by default. Writers can turn any of them back on with `enabledRules`.
const HARPER_OFF: &[&str] = &[
    "LongSentences",               // replaced by writiq.LongSentence (with a word count)
    "OxfordComma",                 // a house-style choice, not an error
    "NoOxfordComma",
    "UseEllipsisCharacter",        // typographic preference
    "FootInchMinuteSecondSymbols", // typographic preference
    "BoringWords",
    "SpelledNumbers",
    "AvoidContractions",
    "PossessiveNoun",
    "PreferPled",
    "PreferSnuck",
    "MoreAdjective",
    // Observed false alarms on professionally edited text (see docs/QUALITY.md, "False-alarm audit").
    "UseTitleCase",           // sentence-case headings are a legitimate house style
    "NumericRangeEnDash",     // flags "Listing 4-1", which is not a range
    "MassNouns",              // "a richness which…", "a leading zero"
    "OrthographicConsistency",
    "CompoundNouns",          // "data type" → "datatype"
    "MissingPreposition",
    "AWhile",                 // "can take a while" → "awhile" is wrong
    "CaseSensitive",
    "Worldwide",              // "World Wide Web" → "WorldWide"
    "MergeWords",
    "MultipleSequentialPronouns",
    "Confident",              // "confidant" is a real word
    "PossessiveYour",
    "MissingTo",              // "long-forgotten ambition" → "forgotten to"
    "TheHowWhy",              // "explore the what-ifs"
    "NounVerbConfusion",      // "does not affect existing Pods" → "effect"
    "OutOfTheWindow",         // "out of the window" is standard British English
];

/// Harper rules that express taste rather than correctness: shown only in Thorough mode.
const HARPER_STYLE: &[&str] = &[
    "Excellent",
    "Freezing",
    "Starving",
    "FillerWords",
    "Hedging",
    "CondenseAllThe",
    "AvoidAndAlso",
    "SendAnEmailTo",
    "FatalOutcome",
    "Really",
    "ExplainLikeImFive",
    "HelloGreeting",
    "JealousOf",
    "TakeMedicine",
    "Dashes",
    "DisjointPrefixes",
    "NoFrenchSpaces",
];

/// The writing engine. Cheap to query, moderately expensive to construct (~hundreds of ms for
/// the dictionary), so surfaces keep one instance alive.
pub struct Engine {
    config: Config,
    base_dict: Arc<FstDictionary>,
    dict: Arc<MergedDictionary>,
    linter: LintGroup,
    descriptions: HashMap<String, String>,
    /// Misspelling → ranked corrections, valid for the current variety.
    spellings: HashMap<String, Vec<Ranked>>,
    /// Paragraph text → analysis, valid for the current configuration.
    cache: HashMap<u64, (Vec<Candidate>, Vec<(usize, usize)>)>,
}

/// A description of one rule, for settings screens.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleDescription {
    pub id: String,
    pub category: Category,
    pub title: String,
    pub description: String,
    pub enabled_by_default: bool,
}

impl Engine {
    pub fn new(config: Config) -> Self {
        let base_dict = FstDictionary::curated();
        let dict = build_dict(&base_dict, &config.personal_words);
        let linter = build_linter(&dict, &config);
        let descriptions = linter
            .all_descriptions()
            .into_iter()
            .map(|(k, v)| (k.to_string(), tidy_message(v)))
            .collect();
        Self { config, base_dict, dict, linter, descriptions, spellings: HashMap::new(), cache: HashMap::new() }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Update the configuration, rebuilding only what changed.
    pub fn set_config(&mut self, config: Config) {
        let dict_changed = config.personal_words != self.config.personal_words;
        let linter_changed = dict_changed
            || config.variety != self.config.variety
            || config.disabled_rules != self.config.disabled_rules
            || config.enabled_rules != self.config.enabled_rules;
        if dict_changed {
            self.dict = build_dict(&self.base_dict, &config.personal_words);
        }
        self.config = config;
        self.cache.clear();
        self.spellings.clear();
        if linter_changed {
            self.linter = build_linter(&self.dict, &self.config);
        }
    }

    /// Whether `word` is known (curated dictionary or personal words).
    pub fn knows_word(&self, word: &str) -> bool {
        self.dict.contains_word_str(word) || self.dict.contains_word_str(&word.to_lowercase())
    }

    /// Check a document.
    ///
    /// The document is checked paragraph by paragraph and results are cached, so re-checking
    /// after an edit only re-analyses the paragraphs that changed.
    pub fn check(&mut self, text: &str) -> CheckResult {
        let timer = Timer::start();
        let chars: Vec<char> = text.chars().collect();
        let utf16 = Utf16Index::new(&chars);

        if self.cache.len() > 4096 {
            self.cache.clear();
        }
        let mut cands: Vec<Candidate> = Vec::new();
        let mut foreign: Vec<(usize, usize)> = Vec::new();
        for (ps, pe) in paragraphs(&chars, self.config.markup) {
            let para: String = chars[ps..pe].iter().collect();
            let key = para_key(&para);
            let (pc, pf) = match self.cache.get(&key) {
                Some(hit) => hit.clone(),
                None => {
                    let computed = self.check_paragraph(&para);
                    self.cache.insert(key, computed.clone());
                    computed
                }
            };
            cands.extend(pc.into_iter().map(|mut c| {
                c.start += ps;
                c.end += ps;
                c
            }));
            foreign.extend(pf.into_iter().map(|(a, b)| (a + ps, b + ps)));
        }

        // Deliberate jargon: the same unknown word used three or more times, and not a near miss
        // of its suggestion ("kubelet" → "sublet"), is intentional. ("recieve" → "receive" stays.)
        let word_of = |c: &Candidate| chars[c.start..c.end].iter().collect::<String>();
        let mut counts: HashMap<String, usize> = HashMap::new();
        for c in cands.iter().filter(|c| c.kind == "spelling") {
            *counts.entry(word_of(c)).or_default() += 1;
        }
        cands.retain(|c| {
            if c.kind != "spelling" {
                return true;
            }
            let w = word_of(c);
            let repeated = counts.get(&w).copied().unwrap_or(0) >= 3;
            let near_miss = c.replacements.first().is_some_and(|r| osa_distance(&w.to_lowercase(), &r.to_lowercase()) <= 1);
            !(repeated && !near_miss)
        });

        let variety_hint = crate::variety::hint(&chars, self.config.variety);
        let issues = consolidate(cands, &chars, &utf16);
        let foreign_spans = foreign
            .iter()
            .map(|(s, e)| ForeignSpan { start: utf16.to_utf16(*s), end: utf16.to_utf16(*e) })
            .collect();
        CheckResult { issues, foreign_spans, variety_hint, elapsed_micros: timer.micros() }
    }

    /// Analyse one paragraph: returns filtered candidates and foreign spans (paragraph-relative
    /// char offsets).
    fn check_paragraph(&mut self, text: &str) -> (Vec<Candidate>, Vec<(usize, usize)>) {
        let chars: Vec<char> = text.chars().collect();
        // --- Harper -------------------------------------------------------------------------
        let document = match self.config.markup {
            Markup::Plain => Document::new_plain_english(text, &*self.dict),
            Markup::Markdown => Document::new_markdown(text, MarkdownOptions::default(), &*self.dict),
        };
        let organized = self.linter.organized_lints(&document);

        // --- Writiq rules -------------------------------------------------------------------
        let toks = text::tokenize(&chars);
        let sentences = text::sentences(&toks);
        let ctx = Ctx {
            chars: &chars,
            toks: &toks,
            sentences: &sentences,
            config: &self.config,
            dict: &*self.dict,
        };
        let writiq_hits = rules::run_all(&ctx);

        // --- Other languages ----------------------------------------------------------------
        let foreign: Vec<(usize, usize)> = if self.config.respect_other_languages {
            language::foreign_sentences(&ctx)
        } else {
            Vec::new()
        };
        let in_foreign = |s: usize, e: usize| foreign.iter().any(|(fs, fe)| s >= *fs && e <= *fe);

        // --- Candidates ---------------------------------------------------------------------
        let mut cands: Vec<Candidate> = Vec::new();
        for (rule_key, lints) in organized {
            for lint in lints {
                if let Some(c) = self.from_harper(&rule_key, &lint, &chars) {
                    cands.push(c);
                }
            }
        }
        for h in writiq_hits {
            cands.push(Candidate {
                start: h.start,
                end: h.end,
                category: h.rule.category,
                kind: h.rule.kind.to_string(),
                rule: h.rule.id.to_string(),
                title: h.rule.title.to_string(),
                message: h.message,
                explanation: Some(h.rule.explanation.to_string()),
                replacements: h.replacements,
                priority: 10,
                precedence: 3,
                min_strictness: h.rule.min_strictness,
                sentence_level: h.rule.id == "writiq.LongSentence",
            });
        }

        // --- Filtering ----------------------------------------------------------------------
        let disabled: HashSet<&str> = self.config.disabled_rules.iter().map(String::as_str).collect();
        let audience_spans: Vec<(usize, usize)> = cands
            .iter()
            .filter(|c| c.category == Category::Audience)
            .map(|c| (c.start, c.end))
            .collect();
        let writiq_audience_spans: Vec<(usize, usize)> = cands
            .iter()
            .filter(|c| c.category == Category::Audience && c.rule.starts_with("writiq."))
            .map(|c| (c.start, c.end))
            .collect();
        let overlaps_any = |spans: &[(usize, usize)], s: usize, e: usize| spans.iter().any(|(a, b)| s < *b && *a < e);

        cands.retain(|c| {
            if disabled.contains(c.rule.as_str()) || self.config.disabled_categories.contains(&c.category) {
                return false;
            }
            if c.min_strictness > self.config.strictness {
                return false;
            }
            if self.config.strictness == Strictness::Relaxed && !matches!(c.category, Category::Correctness | Category::Audience) {
                return false;
            }
            if in_foreign(c.start, c.end) && c.category != Category::Audience {
                return false;
            }
            // A romanised Hindi word inside an English sentence is a choice, not a typo.
            if self.config.respect_other_languages
                && matches!(c.kind.as_str(), "spelling" | "typo")
                && c.end - c.start <= 12
                && chars[c.start..c.end].iter().all(|ch| ch.is_alphabetic())
                && language::is_romanised_hindi(&chars[c.start..c.end].iter().collect::<String>().to_lowercase())
            {
                return false;
            }
            if c.kind == "spelling" && !worth_spellchecking(&chars[c.start..c.end], &c.replacements) {
                return false;
            }
            // "Where you are going" is never "Were you are going": the word order is the question.
            if c.rule == "harper.WereWhere" && followed_by_subject_and_be(&toks, c.end) {
                return false;
            }
            if c.rule == "harper.SplitWords" && splits_after_prefix(&c.replacements) {
                return false;
            }
            if c.rule == "harper.UnclosedQuotes" && quotes_balanced(&chars) {
                return false;
            }
            if c.rule == "harper.SentenceCapitalization" && c.start > 0 && matches!(chars[c.start - 1], '.' | '/' | '\\' | '_') {
                return false;
            }
            // Respect names: an unknown capitalised word is usually a name (Priya, Nguyen, Oluwaseun),
            // unless the suggestions point to a known proper noun ("Mondya" → "Monday") or, at the
            // start of a sentence, a one-keystroke slip ("Teh" → "The").
            if c.kind == "spelling" && looks_like_name(&chars, &toks, &sentences, c.start, c.end, &c.replacements, &*self.dict) {
                return false;
            }
            // A regional word is a real word: don't call it a misspelling.
            if c.kind == "spelling" && overlaps_any(&audience_spans, c.start, c.end) {
                return false;
            }
            // Writiq's richer audience note replaces Harper's generic regionalism note.
            if c.rule == "harper.Regionalisms" && overlaps_any(&writiq_audience_spans, c.start, c.end) {
                return false;
            }
            // Harper's regionalism notes respect the writer's own variety already; when the audience
            // is local and the word comes from the writer's variety, nothing is raised by Harper.
            true
        });

        self.rank_spellings(&mut cands, &chars);
        for c in &mut cands {
            match c.rule.as_str() {
                // "I want be a doctor" is missing "to"; "won't be" would reverse the meaning.
                "harper.WantBe" => c.replacements.sort_by_key(|r| !r.ends_with("to be")),
                // Two dots that end a sentence are a full stop typed twice.
                "harper.EllipsisLength" if chars[c.start..c.end] == ['.', '.'] && ends_sentence(&chars, c.end) => {
                    c.replacements = vec![".".into(), "...".into()];
                    c.message = "One full stop ends a sentence; an ellipsis has three dots.".into();
                }
                _ => {}
            }
        }

        (cands, foreign)
    }

    /// Put the likeliest correction of each misspelling first, and drop "int rested" where
    /// "interested" explains the slip better than a missing space does.
    fn rank_spellings(&mut self, cands: &mut Vec<Candidate>, chars: &[char]) {
        if self.spellings.len() > 4096 {
            self.spellings.clear();
        }
        let dialect = self.config.variety.harper();
        let misspelt: Vec<(usize, usize)> =
            cands.iter().filter(|c| c.rule == "harper.SpellCheck").map(|c| (c.start, c.end)).collect();
        for (start, end) in misspelt {
            let word: String = chars[start..end].iter().collect();
            let dict = &self.base_dict;
            let ranked = self.spellings.entry(word.clone()).or_insert_with(|| spelling::suggest(&word, dict, dialect));
            let Some(best) = ranked.first() else { continue };
            if best.cost <= spelling::CONFIDENT {
                cands.retain(|c| !(c.rule == "harper.SplitWords" && c.start == start && c.end == end));
            }
            for c in cands.iter_mut().filter(|c| c.rule == "harper.SpellCheck" && c.start == start && c.end == end) {
                c.replacements = ranked.iter().map(|r| r.word.clone()).collect();
            }
        }
    }

    fn from_harper(&self, rule_key: &str, lint: &Lint, chars: &[char]) -> Option<Candidate> {
        let mut start = lint.span.start.min(chars.len());
        let mut end = lint.span.end.min(chars.len());
        if start > end {
            return None;
        }
        let original: String = chars[start..end].iter().collect();
        let mut replacements: Vec<String> = Vec::new();
        let mut has_remove = false;
        for s in &lint.suggestions {
            match s {
                Suggestion::ReplaceWith(cs) => replacements.push(cs.iter().collect()),
                Suggestion::InsertAfter(cs) => {
                    let ins: String = cs.iter().collect();
                    replacements.push(format!("{original}{ins}"));
                }
                Suggestion::Remove => {
                    has_remove = true;
                    replacements.push(String::new());
                }
            }
        }
        // Removing a word should also remove one neighbouring space.
        if has_remove {
            if start > 0 && chars[start - 1] == ' ' && (end == chars.len() || !chars[end].is_alphanumeric()) {
                start -= 1;
                for r in replacements.iter_mut().filter(|r| !r.is_empty()) {
                    r.insert(0, ' ');
                }
            } else if end < chars.len() && chars[end] == ' ' {
                end += 1;
                for r in replacements.iter_mut().filter(|r| !r.is_empty()) {
                    r.push(' ');
                }
            }
        }
        // Drop no-op and duplicate replacements; keep at most five.
        let shown: String = chars[start..end].iter().collect();
        let mut seen = HashSet::new();
        replacements.retain(|r| r != &shown && seen.insert(r.trim().to_string()));
        replacements.truncate(5);

        let (category, kind, title, precedence) = classify(rule_key, lint.lint_kind);
        let min_strictness = if HARPER_STYLE.contains(&rule_key) || category == Category::Style {
            Strictness::Thorough
        } else if category == Category::Clarity {
            Strictness::Balanced
        } else {
            Strictness::Relaxed
        };
        let category = if HARPER_STYLE.contains(&rule_key) { Category::Style } else { category };
        Some(Candidate {
            start,
            end,
            category,
            kind: kind.to_string(),
            rule: format!("harper.{rule_key}"),
            title: title.to_string(),
            message: tidy_message(&lint.message),
            explanation: self.descriptions.get(rule_key).cloned(),
            replacements,
            priority: lint.priority,
            precedence,
            min_strictness,
            sentence_level: false,
        })
    }

    /// Descriptions of every rule, for settings screens.
    pub fn rules(&self) -> Vec<RuleDescription> {
        let mut out: Vec<RuleDescription> = rules::all_rules()
            .into_iter()
            .map(|r| RuleDescription {
                id: r.id.to_string(),
                category: r.category,
                title: r.title.to_string(),
                description: r.explanation.to_string(),
                enabled_by_default: true,
            })
            .collect();
        let mut keys: Vec<&String> = self.descriptions.keys().collect();
        keys.sort();
        let defaults = LintGroup::new_curated(self.dict.clone(), self.config.variety.harper());
        for k in keys {
            out.push(RuleDescription {
                id: format!("harper.{k}"),
                category: if HARPER_STYLE.contains(&k.as_str()) { Category::Style } else { Category::Correctness },
                title: split_camel(k),
                description: self.descriptions[k].clone(),
                enabled_by_default: defaults.config.is_rule_enabled(k) && !HARPER_OFF.contains(&k.as_str()),
            });
        }
        out
    }
}

#[derive(Clone)]
struct Candidate {
    start: usize,
    end: usize,
    category: Category,
    kind: String,
    rule: String,
    title: String,
    message: String,
    explanation: Option<String>,
    replacements: Vec<String>,
    priority: u8,
    /// Higher wins when two pieces of advice cover the same text.
    precedence: u8,
    min_strictness: Strictness,
    /// Advice about a whole sentence; may overlap other advice.
    sentence_level: bool,
}

/// Split a document into paragraphs (char ranges) at blank lines. In Markdown, blank lines inside
/// fenced code blocks don't split.
fn paragraphs(chars: &[char], markup: Markup) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut line_start = 0usize;
    let mut para_start = 0usize;
    let mut in_fence = false;
    let mut i = 0usize;
    while i <= chars.len() {
        if i == chars.len() || chars[i] == '\n' {
            let line: String = chars[line_start..i].iter().collect();
            let trimmed = line.trim();
            if markup == Markup::Markdown && (trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
                in_fence = !in_fence;
            }
            if trimmed.is_empty() && !in_fence {
                if line_start > para_start {
                    out.push((para_start, line_start));
                }
                para_start = (i + 1).min(chars.len());
            }
            line_start = i + 1;
        }
        i += 1;
    }
    if para_start < chars.len() {
        out.push((para_start, chars.len()));
    }
    out
}

fn para_key(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h ^ (text.len() as u64).rotate_left(32)
}

fn build_dict(base: &Arc<FstDictionary>, personal: &[String]) -> Arc<MergedDictionary> {
    let mut merged = MergedDictionary::new();
    merged.add_dictionary(base.clone());
    if !personal.is_empty() {
        let mut user = MutableDictionary::new();
        for w in personal {
            let w = w.trim();
            if w.is_empty() {
                continue;
            }
            user.append_word_str(w, DictWordMetadata::default());
        }
        merged.add_dictionary(Arc::new(user));
    }
    Arc::new(merged)
}

fn build_linter(dict: &Arc<MergedDictionary>, config: &Config) -> LintGroup {
    let mut lg = LintGroup::new_curated(dict.clone(), config.variety.harper());
    for r in HARPER_OFF {
        lg.config.set_rule_enabled(*r, false);
    }
    for r in &config.enabled_rules {
        if let Some(k) = r.strip_prefix("harper.") {
            lg.config.set_rule_enabled(k, true);
        }
    }
    for r in &config.disabled_rules {
        if let Some(k) = r.strip_prefix("harper.") {
            lg.config.set_rule_enabled(k, false);
        }
    }
    lg
}

/// Map a Harper lint kind to Writiq's category, a kind slug, a title and a precedence.
fn classify(rule_key: &str, kind: LintKind) -> (Category, &'static str, &'static str, u8) {
    use Category::*;
    // "More better" is a mistake, not a wordy choice.
    if rule_key == "AdjectiveDoubleDegree" {
        return (Correctness, "grammar", "Grammar", 2);
    }
    match kind {
        LintKind::Spelling => (Correctness, "spelling", "Spelling", 0),
        LintKind::Typo => (Correctness, "typo", "Typo", 1),
        LintKind::Grammar => (Correctness, "grammar", "Grammar", 2),
        LintKind::Agreement => (Correctness, "agreement", "Agreement", 2),
        LintKind::WordOrder => (Correctness, "word-order", "Word order", 2),
        LintKind::Punctuation => (Correctness, "punctuation", "Punctuation", 2),
        LintKind::Capitalization => (Correctness, "capitalization", "Capitalization", 2),
        LintKind::BoundaryError => (Correctness, "spacing", "Word boundary", 2),
        LintKind::Repetition => (Correctness, "repetition", "Repeated word", 2),
        LintKind::Eggcorn | LintKind::Malapropism | LintKind::WordChoice => (Correctness, "word-choice", "Word choice", 2),
        LintKind::Usage => (Correctness, "usage", "Usage", 2),
        LintKind::Nonstandard => (Correctness, "nonstandard", "Nonstandard form", 2),
        LintKind::Formatting => (Correctness, "formatting", "Formatting", 1),
        LintKind::Miscellaneous => {
            if rule_key == "AnA" { (Correctness, "grammar", "Article", 2) } else { (Correctness, "grammar", "Grammar", 2) }
        }
        LintKind::Redundancy => (Clarity, "redundancy", "Redundancy", 2),
        LintKind::Readability => (Clarity, "readability", "Readability", 2),
        LintKind::Regionalism => (Audience, "regional", "Regional word", 2),
        LintKind::Style => (Style, "style", "Style", 2),
        LintKind::Enhancement => (Style, "enhancement", "Stronger wording", 2),
        #[allow(unreachable_patterns)]
        _ => (Correctness, "grammar", "Grammar", 2),
    }
}

fn category_rank(c: Category) -> u8 {
    match c {
        Category::Correctness => 0,
        Category::Audience => 1,
        Category::Clarity => 2,
        Category::Style => 3,
    }
}

/// Merge duplicate advice, resolve overlaps and convert to the public representation.
fn consolidate(mut cands: Vec<Candidate>, chars: &[char], utf16: &Utf16Index) -> Vec<Issue> {
    // 1. Merge candidates with identical spans.
    cands.sort_by(|a, b| {
        (a.start, a.end, category_rank(a.category), std::cmp::Reverse(a.precedence), a.priority)
            .cmp(&(b.start, b.end, category_rank(b.category), std::cmp::Reverse(b.precedence), b.priority))
    });
    let mut merged: Vec<Candidate> = Vec::new();
    for c in cands {
        if let Some(last) = merged.last_mut() {
            if last.start == c.start && last.end == c.end && !last.sentence_level && !c.sentence_level {
                // A specific correction ("bought") shouldn't be diluted by generic spelling guesses.
                let compatible = last.replacements.is_empty() || c.kind != "spelling" || last.kind == "spelling";
                if !compatible {
                    continue;
                }
                for r in c.replacements {
                    if !last.replacements.contains(&r) {
                        last.replacements.push(r);
                    }
                }
                last.replacements.truncate(5);
                continue;
            }
        }
        merged.push(c);
    }

    // 2. Resolve overlaps: keep the most important piece of advice for any stretch of text.
    let (sentence_level, mut spans): (Vec<Candidate>, Vec<Candidate>) =
        merged.into_iter().partition(|c| c.sentence_level);
    spans.sort_by(|a, b| {
        (category_rank(a.category), std::cmp::Reverse(a.precedence), a.priority, std::cmp::Reverse(a.end - a.start), a.start)
            .cmp(&(category_rank(b.category), std::cmp::Reverse(b.precedence), b.priority, std::cmp::Reverse(b.end - b.start), b.start))
    });
    let mut kept: Vec<Candidate> = Vec::new();
    for c in spans {
        let clash = kept.iter().any(|k| c.start < k.end && k.start < c.end || (c.start == c.end && c.start == k.start));
        if !clash {
            kept.push(c);
        }
    }
    kept.extend(sentence_level);
    kept.sort_by_key(|c| (c.start, c.end));

    kept.into_iter()
        .map(|c| {
            let original: String = chars[c.start..c.end].iter().collect();
            let id = fingerprint(&c.rule, &original);
            Issue {
                id,
                start: utf16.to_utf16(c.start),
                end: utf16.to_utf16(c.end),
                category: c.category,
                kind: c.kind,
                rule: c.rule,
                title: c.title,
                message: c.message,
                explanation: c.explanation,
                original,
                replacements: c.replacements,
                priority: c.priority,
            }
        })
        .collect()
}

/// Words that look like code, acronyms or deliberate casing are not spell-checked.
fn worth_spellchecking(word: &[char], suggestions: &[String]) -> bool {
    let letters: Vec<char> = word.iter().copied().filter(|c| c.is_alphabetic()).collect();
    if letters.len() <= 1 || word.last() == Some(&'.') {
        return false;
    }
    // "The dos and don'ts."
    if matches!(word.iter().collect::<String>().to_lowercase().replace('\u{2019}', "'").as_str(), "don'ts" | "do's") {
        return false;
    }
    if word.iter().any(|c| c.is_ascii_digit() || *c == '_') {
        return false;
    }
    // ALL CAPS acronyms (W3C, CIDR) and internal capitals (camelCase, PaaS, eBook).
    if letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase()) {
        return false;
    }
    if letters.iter().skip(1).any(|c| c.is_uppercase()) {
        return false;
    }
    // A suggestion that only changes case (kubernetes → Kubernetes) is a capitalisation choice.
    let w: String = word.iter().collect();
    if suggestions.first().is_some_and(|s| s.to_lowercase() == w.to_lowercase()) {
        return false;
    }
    true
}

/// "overthinkers" → "over thinkers" and "subversions" → "sub versions" are prefixed words, not
/// missing spaces.
fn splits_after_prefix(suggestions: &[String]) -> bool {
    const PREFIXES: &[&str] = &[
        "over", "under", "sub", "super", "re", "un", "pre", "non", "co", "multi", "inter", "anti",
        "counter", "out", "mis", "semi", "self", "post", "micro", "macro", "mega", "hyper", "ultra",
        "cyber", "web", "data", "hash", "third", "auto", "bio", "eco", "geo", "meta", "mini", "neo", "tele",
    ];
    suggestions.first().is_some_and(|s| {
        s.split_whitespace().next().is_some_and(|first| PREFIXES.contains(&first.to_lowercase().as_str()))
    })
}

/// Whether the words after `end` are a subject and a form of "be": "you are", "he was".
fn followed_by_subject_and_be(toks: &[text::Tok], end: usize) -> bool {
    let mut next = toks.iter().filter(|t| t.start >= end && t.kind != text::TokKind::Space);
    next.next().is_some_and(|t| t.is_any(&["i", "you", "he", "she", "it", "we", "they"]))
        && next.next().is_some_and(|t| t.is_any(&["am", "is", "are", "was", "were"]))
}

/// Whether nothing, or a new sentence, follows `end`.
fn ends_sentence(chars: &[char], end: usize) -> bool {
    chars[end..].iter().find(|c| !c.is_whitespace()).is_none_or(|c| c.is_uppercase())
}

fn quotes_balanced(chars: &[char]) -> bool {
    let straight = chars.iter().filter(|c| **c == '"').count();
    let open = chars.iter().filter(|c| **c == '\u{201c}').count();
    let close = chars.iter().filter(|c| **c == '\u{201d}').count();
    straight % 2 == 0 && open == close
}

/// Whether a flagged word is probably a name rather than a misspelling.
fn looks_like_name(
    chars: &[char],
    toks: &[text::Tok],
    sentences: &[text::Sentence],
    start: usize,
    end: usize,
    suggestions: &[String],
    dict: &dyn Dictionary,
) -> bool {
    let word: String = chars[start..end].iter().collect();
    let mut cs = word.chars();
    let Some(first) = cs.next() else { return false };
    if !first.is_uppercase() || word.chars().count() < 2 {
        return false;
    }
    // ALL-CAPS words are acronyms; treat them like names too.
    let sentence_initial = sentences.iter().any(|s| s.start == start)
        || toks.iter().any(|t| t.start == start && {
            // first word after a newline
            let before: String = chars[..start].iter().rev().take_while(|c| **c != '\n').collect();
            before.trim().is_empty()
        });
    if follows_sign_off(chars, start) {
        return true;
    }
    let lw = word.to_lowercase();
    let suggests_proper_noun = suggestions.iter().take(3).any(|s| {
        osa_distance(&lw, &s.to_lowercase()) <= 1 && dict.get_word_metadata_str(s).is_some_and(|m| m.is_proper_noun())
    });
    if suggests_proper_noun {
        return false;
    }
    if sentence_initial {
        return !suggestions.iter().take(3).any(|s| osa_distance(&lw, &s.to_lowercase()) <= 1);
    }
    true
}

/// Whether the word sits on a line straight after a sign-off such as "Warm regards," — the
/// line that holds the writer's name.
fn follows_sign_off(chars: &[char], start: usize) -> bool {
    let line_start = chars[..start].iter().rposition(|c| *c == '\n').map_or(0, |i| i + 1);
    if line_start == 0 {
        return false;
    }
    let line_end = chars[start..].iter().position(|c| *c == '\n').map_or(chars.len(), |i| start + i);
    let this_line: String = chars[line_start..line_end].iter().collect();
    if this_line.split_whitespace().count() > 4 {
        return false;
    }
    let prev_start = chars[..line_start - 1].iter().rposition(|c| *c == '\n').map_or(0, |i| i + 1);
    let prev: String = chars[prev_start..line_start - 1].iter().collect::<String>().trim().to_lowercase();
    let prev = prev.trim_end_matches([',', '.', '!']);
    const SIGN_OFFS: &[&str] = &[
        "regards", "warm regards", "kind regards", "best regards", "warmest regards", "with regards", "thanks and regards",
        "thanks & regards", "sincerely", "yours sincerely", "sincerely yours", "yours faithfully", "yours truly", "yours",
        "thanks", "thank you", "many thanks", "cheers", "best", "best wishes", "all the best", "love", "warmly",
        "respectfully", "with gratitude", "gratefully", "cordially", "take care",
    ];
    SIGN_OFFS.contains(&prev)
}

/// Optimal string alignment distance (Levenshtein with adjacent transpositions).
fn osa_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[n][m]
}

/// FNV-1a 64-bit fingerprint of the rule and the (lower-cased) flagged text.
pub fn fingerprint(rule: &str, original: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in rule.bytes().chain([0u8]).chain(original.to_lowercase().bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// Harper messages use `backticks` for quoting; show typographic quotes instead.
fn tidy_message(m: &str) -> String {
    let mut out = String::with_capacity(m.len());
    let mut open = true;
    for ch in m.chars() {
        if ch == '`' {
            out.push(if open { '\u{201c}' } else { '\u{201d}' });
            open = !open;
        } else {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

fn split_camel(s: &str) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && ch.is_uppercase() {
            out.push(' ');
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Wall-clock timing that is safe on `wasm32-unknown-unknown` (where it reports 0).
struct Timer {
    #[cfg(not(target_arch = "wasm32"))]
    start: std::time::Instant,
}

impl Timer {
    fn start() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            start: std::time::Instant::now(),
        }
    }
    fn micros(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.start.elapsed().as_micros() as u64
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }
}
