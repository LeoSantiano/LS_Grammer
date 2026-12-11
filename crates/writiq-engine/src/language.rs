//! Respect for other languages.
//!
//! Many writers mix languages: a Hindi or Tamil phrase in an English email, a sentence of
//! romanised Hindi ("kal milte hain") in a chat, or a quotation in Spanish. Flagging every word
//! of such a sentence as a spelling mistake is wrong and disrespectful. Writiq detects sentences
//! that are mostly not English and stays quiet inside them; surfaces can offer translation instead.

use crate::rules::Ctx;
use crate::text::TokKind;

/// Frequent romanised Hindi/Urdu words that are not English words. Used as a signal that a
/// sentence (or a word inside an English sentence) is deliberately not English.
const ROMANISED_HINDI: &[&str] = &[
    "hai", "hain", "nahi", "nahin", "kya", "kyun", "kyon", "mein", "aur", "bhi", "toh", "yeh",
    "woh", "kal", "aaj", "abhi", "kuch", "bahut", "bohot", "accha", "acha", "achha", "theek",
    "thik", "haan", "ji", "karo", "karna", "karte", "raha", "rahi", "rahe", "tha", "thi", "hoga",
    "hogi", "gaya", "gayi", "diya", "liya", "mera", "meri", "mere", "tera", "teri", "hum", "tum",
    "aap", "apna", "apni", "unka", "uska", "kaise", "kaisa", "kitna", "kahan", "yaar", "bhai",
    "chalo", "matlab", "sab", "lekin", "wala", "wali", "waala", "kar", "ke", "ki", "ka", "ko",
    "se", "milte", "milenge", "dekho", "dekhte", "samajh", "pata", "kab", "kaun", "kisko", "maza",
    "aaya", "jaldi", "zaroor", "bilkul", "shukriya", "dhanyavaad", "namaste", "arre", "achcha",
];

pub fn is_romanised_hindi(word: &str) -> bool {
    ROMANISED_HINDI.contains(&word)
}

/// Char ranges of sentences that appear to be written mostly in another language.
pub fn foreign_sentences(ctx: &Ctx) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for s in ctx.sentences {
        let mut words = 0usize;
        let mut unknown = 0usize;
        let mut markers = 0usize;
        let mut non_latin_letters = 0usize;
        let mut letters = 0usize;
        for i in s.tok_start..s.tok_end {
            let t = &ctx.toks[i];
            if t.kind != TokKind::Word {
                continue;
            }
            for c in t.text.chars().filter(|c| c.is_alphabetic()) {
                letters += 1;
                if !is_latin(c) {
                    non_latin_letters += 1;
                }
            }
            if is_romanised_hindi(&t.lower) {
                markers += 1;
            }
            if t.text.chars().count() < 2 {
                continue;
            }
            words += 1;
            // Capitalised words in the middle of a sentence are likely names; don't count them.
            let mid_sentence_name = i != s.tok_start && t.is_capitalized();
            let known = ctx.dict.contains_word_str(&t.lower)
                || ctx.dict.contains_word_str(&t.text)
                || ctx.config.personal_words.iter().any(|w| w.eq_ignore_ascii_case(&t.text));
            if !known && !mid_sentence_name {
                unknown += 1;
            }
        }
        let mostly_other_script = letters > 0 && non_latin_letters * 2 > letters;
        let code_mixed = markers >= 2 && unknown * 100 >= words * 40;
        let mostly_unknown = words >= 4 && unknown * 100 >= words * 75;
        if mostly_other_script || code_mixed || mostly_unknown {
            out.push((s.start, s.end));
        }
    }
    out
}

fn is_latin(c: char) -> bool {
    matches!(c as u32, 0x0041..=0x024F | 0x1E00..=0x1EFF)
}
