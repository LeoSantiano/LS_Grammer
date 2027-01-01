//! Ranking of spelling corrections.
//!
//! The dictionary search finds words within a few keystrokes of a misspelling, but keystrokes
//! alone put "cumming" before "coming" and "scud" before "should". *Fix all* applies the first
//! suggestion, so the first one has to be the word the writer most likely meant. Two things
//! decide that here: how natural the slip is (a doubled letter, a swapped pair, a vowel that
//! sounds the same, a neighbouring key) and how common the word is.

use std::sync::OnceLock;

use harper_core::Dialect;
use harper_core::spell::{Dictionary, FstDictionary};

/// SCOWL's commonness levels 10, 20 and 35, most common first, separated by blank lines.
/// The notice at the top of the file travels with every build, as its licence asks. See `third_party/SCOWL-COPYRIGHT.txt`.
const COMMON_WORDS: &str = include_str!("../data/common-words.txt");

/// The small words that make up about half of everyday English. When one of them is a natural
/// reading of a slip, it is nearly always the right one.
const EVERYDAY: &[&str] = &[
    "about", "after", "again", "all", "also", "always", "am", "an", "and", "another", "any", "are", "as", "at",
    "be", "because", "been", "before", "being", "between", "both", "but", "by", "can", "come", "coming", "could",
    "day", "did", "different", "do", "does", "doing", "done", "each", "even", "every", "first", "for", "from",
    "get", "give", "go", "going", "good", "had", "has", "have", "he", "her", "here", "him", "his", "how", "if",
    "important", "in", "into", "is", "it", "its", "just", "know", "last", "like", "little", "long", "look", "make",
    "many", "may", "me", "more", "most", "much", "must", "my", "need", "never", "new", "no", "not", "now", "of",
    "on", "one", "only", "or", "other", "our", "out", "over", "own", "people", "place", "please", "really", "right",
    "same", "say", "see", "she", "should", "so", "some", "something", "still", "such", "take", "than", "that",
    "the", "their", "them", "then", "there", "these", "they", "thing", "things", "think", "this", "those",
    "through", "time", "to", "today", "too", "two", "under", "until", "up", "us", "use", "very", "want", "was",
    "way", "we", "well", "went", "were", "what", "when", "where", "which", "while", "who", "why", "will", "with",
    "without", "work", "world", "would", "year", "years", "you", "young", "your",
];

/// Nouns whose missing apostrophe is likelier than anything else: "todays paper", "childrens books".
const USUALLY_POSSESSIVE: &[&str] = &[
    "today", "yesterday", "tomorrow", "tonight", "children", "women", "men", "people", "everyone", "someone",
    "anyone", "nobody", "somebody", "everybody",
];

/// Never offered: a slip must not turn into one of these in someone's letter.
const NEVER_OFFER: &[&str] = &["cum", "cums", "cumming", "cummings"];

const CONTRACTED: &[&str] = &["n't", "'re", "'ve", "'ll", "i'm", "i'd", "he'd", "she'd", "we'd", "they'd", "you'd"];

/// How many suggestions a writer sees.
const SHOWN: usize = 4;

/// Above this cost a correction is a guess, and a missing space is as good an explanation.
pub const CONFIDENT: f32 = 1.45;

#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    pub word: String,
    /// Lower is likelier. About 0.3 for a doubled letter in a common word, 1 per unrelated letter.
    pub cost: f32,
}

/// The likeliest corrections of `word`, best first. Empty when nothing is close.
pub fn suggest(word: &str, dict: &FstDictionary, dialect: Dialect) -> Vec<Ranked> {
    let typed: Vec<char> = word.to_lowercase().chars().map(straight).collect();
    if typed.is_empty() {
        return Vec::new();
    }
    let mut best = ranked(&typed, 2, dict, dialect);
    // Longer words collect more slips ("temparture", "enviromental"): look further when nothing
    // close is convincing.
    if typed.len() >= 7 && best.first().is_none_or(|b| b.cost > CONFIDENT) {
        best = ranked(&typed, 3, dict, dialect);
    }
    best.truncate(SHOWN);
    if word.chars().next().is_some_and(char::is_uppercase) {
        for r in &mut best {
            let mut cs = r.word.chars();
            if let Some(first) = cs.next() {
                r.word = first.to_uppercase().chain(cs).collect();
            }
        }
    }
    best
}

fn ranked(typed: &[char], distance: u8, dict: &FstDictionary, dialect: Dialect) -> Vec<Ranked> {
    let mut out: Vec<Ranked> = dict
        .fuzzy_match(typed, distance, 5000)
        .into_iter()
        .filter(|m| m.metadata.dialects.is_dialect_enabled(dialect) && !m.metadata.is_swear())
        .filter_map(|m| {
            let word: String = m.word.iter().collect();
            let lower: Vec<char> = word.to_lowercase().chars().map(straight).collect();
            let key: String = lower.iter().collect();
            if NEVER_OFFER.contains(&key.as_str()) {
                return None;
            }
            // "Young" and "young" are both in the dictionary; a plain word is the likelier one.
            let proper = word != key;
            let cost = if lower == typed {
                // Only the capitals are missing: "delhi" means "Delhi", not "deli".
                0.6
            } else {
                slip_cost(typed, &lower) + rarity(&key, m.metadata.common, proper) + if proper { 0.05 } else { 0.0 }
            };
            Some(Ranked { word, cost })
        })
        .collect();
    out.sort_by(|a, b| a.cost.total_cmp(&b.cost).then_with(|| a.word.cmp(&b.word)));
    let mut seen = std::collections::HashSet::new();
    out.retain(|r| seen.insert(r.word.to_lowercase()));
    // Far-fetched words only distract when a good one leads.
    if let Some(top) = out.first().map(|r| r.cost) {
        out.retain(|r| r.cost <= top + 1.2);
    }
    out
}

/// The penalty for an uncommon word.
fn rarity(word: &str, marked_common: bool, proper_noun: bool) -> f32 {
    if EVERYDAY.binary_search(&word).is_ok() {
        return -0.25;
    }
    // "don't", "we're", "I'm": everyday words that commonness lists leave out.
    if CONTRACTED.iter().any(|end| word.ends_with(end)) {
        return -0.1;
    }
    let (base, possessive) = match word.strip_suffix("'s") {
        Some(b) => (b, true),
        None => (word, false),
    };
    let level = match level(base) {
        Some(0) => 0.0,
        Some(1) => 0.25,
        Some(_) => 0.55,
        None if marked_common => 0.8,
        None if proper_noun => 1.0,
        None => 1.2,
    };
    if possessive && !USUALLY_POSSESSIVE.contains(&base) { level + 0.55 } else { level }
}

fn level(word: &str) -> Option<usize> {
    static LEVELS: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    let levels = LEVELS.get_or_init(|| {
        let mut levels = vec![Vec::new()];
        for line in COMMON_WORDS.lines().filter(|l| !l.starts_with('#')) {
            if line.is_empty() {
                levels.push(Vec::new());
            } else if let Some(l) = levels.last_mut() {
                l.push(line);
            }
        }
        levels
    });
    levels.iter().position(|l| l.binary_search(&word).is_ok())
}

fn straight(c: char) -> char {
    if c == '\u{2019}' { '\'' } else { c }
}

/// How unlikely it is that someone who meant `meant` typed `typed`: an edit distance in which
/// the slips people really make cost less.
fn slip_cost(typed: &[char], meant: &[char]) -> f32 {
    let (n, m) = (typed.len(), meant.len());
    let mut d = vec![vec![0f32; m + 1]; n + 1];
    for i in 1..=n {
        d[i][0] = d[i - 1][0] + extra_letter(typed, i - 1);
    }
    for j in 1..=m {
        d[0][j] = d[0][j - 1] + missing_letter(meant, j - 1);
    }
    for i in 1..=n {
        for j in 1..=m {
            let (a, b) = (typed[i - 1], meant[j - 1]);
            let swap = if a == b { 0.0 } else { wrong_letter(a, b) + if i == 1 && j == 1 { 0.4 } else { 0.0 } };
            let mut best = (d[i - 1][j - 1] + swap)
                .min(d[i - 1][j] + extra_letter(typed, i - 1))
                .min(d[i][j - 1] + missing_letter(meant, j - 1));
            if i > 1 && j > 1 && a == meant[j - 2] && typed[i - 2] == b && a != b {
                best = best.min(d[i - 2][j - 2] + 0.5);
            }
            // "familes"/"families", "enviroment"/"environment": whole sounds, not single letters.
            for (from, to, cost) in SOUNDS {
                if ends_with(&typed[..i], from) && ends_with(&meant[..j], to) {
                    best = best.min(d[i - from.len()][j - to.len()] + cost);
                }
            }
            d[i][j] = best;
        }
    }
    d[n][m]
}

/// Spellings of the same sound or ending: (typed, meant, cost).
const SOUNDS: &[(&[char], &[char], f32)] = &[
    (&['f'], &['p', 'h'], 0.5),
    (&['y', 's'], &['i', 'e', 's'], 0.4),
    (&['e', 's'], &['i', 'e', 's'], 0.5),
    (&['y', 'e', 'd'], &['i', 'e', 'd'], 0.4),
    (&['u', 'd'], &['o', 'u', 'l', 'd'], 0.5),
    (&['o', 'u', 'd'], &['o', 'u', 'l', 'd'], 0.3),
    (&['s', 'h', 'o', 'n'], &['t', 'i', 'o', 'n'], 0.6),
    (&['s', 'i', 'o', 'n'], &['t', 'i', 'o', 'n'], 0.4),
    (&['t', 'i', 'o', 'n'], &['s', 'i', 'o', 'n'], 0.4),
    (&['k'], &['c', 'k'], 0.5),
    (&['c'], &['c', 'k'], 0.6),
    (&['k', 's'], &['x'], 0.6),
    (&['d', 'n', 't'], &['d', 'n', '\'', 't'], 0.1),
    (&['e', 'n', 't'], &['n', '\'', 't'], 0.3),
    (&['i', 'n', 'g'], &['y', 'i', 'n', 'g'], 0.4),
    (&['e', 'd'], &['t'], 0.6),
    (&['i', 's', 'e'], &['i', 'z', 'e'], 0.1),
    (&['i', 'z', 'e'], &['i', 's', 'e'], 0.1),
    (&['n', 's', '\'', 't'], &['s', 'n', '\'', 't'], 0.4),
];

fn ends_with(text: &[char], tail: &[char]) -> bool {
    text.ends_with(tail)
}

/// The writer typed a letter too many.
fn extra_letter(typed: &[char], i: usize) -> f32 {
    let c = typed[i];
    if i > 0 && typed[i - 1] == c {
        return 0.3;
    }
    match c {
        '\'' => 0.2,
        _ if i == 0 => 1.2,
        // "pollutions", "equipments": a plural where English has none.
        's' if i + 1 == typed.len() => 0.6,
        'e' | 'h' => 0.7,
        _ => 0.95,
    }
}

/// The writer left a letter out.
fn missing_letter(meant: &[char], j: usize) -> f32 {
    let c = meant[j];
    if j > 0 && meant[j - 1] == c {
        return 0.3;
    }
    match c {
        '\'' | '.' | '-' => 0.15,
        _ if j == 0 => 1.2,
        'e' | 'h' => 0.5,
        'a' | 'i' | 'o' | 'u' => 0.65,
        _ => 0.85,
    }
}

/// The writer typed `a` for `b`.
fn wrong_letter(a: char, b: char) -> f32 {
    const VOWELS: &str = "aeiouy";
    const ALIKE: &[&str] = &["csz", "ckq", "dt", "bp", "vwf", "gj", "mn", "iy"];
    if VOWELS.contains(a) && VOWELS.contains(b) {
        return 0.55;
    }
    if ALIKE.iter().any(|g| g.contains(a) && g.contains(b)) {
        return 0.65;
    }
    if neighbours(a, b) { 0.8 } else { 1.05 }
}

/// Keys next to each other on a QWERTY keyboard.
fn neighbours(a: char, b: char) -> bool {
    const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
    let at = |c: char| ROWS.iter().enumerate().find_map(|(r, row)| row.find(c).map(|x| (r as i32, x as i32)));
    match (at(a), at(b)) {
        (Some((ra, xa)), Some((rb, xb))) => {
            let (up, down) = if ra <= rb { ((ra, xa), (rb, xb)) } else { ((rb, xb), (ra, xa)) };
            match down.0 - up.0 {
                0 => (xa - xb).abs() == 1,
                1 => down.1 == up.1 || down.1 == up.1 - 1,
                _ => false,
            }
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_are_sorted_for_searching() {
        assert!(EVERYDAY.is_sorted());
        for level in COMMON_WORDS.split("\n\n") {
            let words: Vec<&str> = level.lines().filter(|l| !l.starts_with('#')).collect();
            assert!(words.is_sorted() && words.len() > 1000);
        }
        assert_eq!((level("there"), level("kidney"), level("zyzzyva")), (Some(0), Some(1), None));
    }

    #[test]
    fn natural_slips_cost_less() {
        let c = |a: &str, b: &str| slip_cost(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>());
        assert_eq!(c("same", "same"), 0.0);
        assert!(c("comming", "coming") < c("comming", "combing"));
        assert!(c("palce", "place") < c("palce", "pace"));
        assert!(c("ypu", "you") < c("ypu", "yeu"));
        assert!(c("fone", "phone") < 1.0);
    }

    #[test]
    fn keeps_a_leading_capital() {
        let dict = FstDictionary::curated();
        assert_eq!(suggest("Wich", &dict, Dialect::American)[0].word, "Which");
        assert!(suggest("", &dict, Dialect::American).is_empty());
    }
}
