//! A small, predictable tokenizer used by Writiq's own rules, insights and safety checks.
//!
//! Harper has a richer tokenizer, but Writiq's rules are deliberately written against a
//! simple stream of words so that each rule is easy to read, test and reason about.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokKind {
    Word,
    Number,
    Punct,
    Space,
    Newline,
}

#[derive(Debug, Clone)]
pub struct Tok {
    pub kind: TokKind,
    /// Char offsets into the source.
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub lower: String,
}

impl Tok {
    pub fn is_word(&self) -> bool {
        self.kind == TokKind::Word
    }
    pub fn is(&self, w: &str) -> bool {
        self.kind == TokKind::Word && self.lower == w
    }
    pub fn is_any(&self, ws: &[&str]) -> bool {
        self.kind == TokKind::Word && ws.iter().any(|w| self.lower == *w)
    }
    pub fn is_capitalized(&self) -> bool {
        self.text.chars().next().is_some_and(|c| c.is_uppercase())
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || c == '\'' || c == '’' || c.is_alphanumeric()
}

/// Tokenize `chars` into words, numbers, punctuation, spaces and newlines.
pub fn tokenize(chars: &[char]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let kind;
        if c == '\n' || c == '\r' {
            while i < chars.len() && (chars[i] == '\n' || chars[i] == '\r') {
                i += 1;
            }
            kind = TokKind::Newline;
        } else if c.is_whitespace() {
            while i < chars.len() && chars[i].is_whitespace() && chars[i] != '\n' && chars[i] != '\r' {
                i += 1;
            }
            kind = TokKind::Space;
        } else if c.is_ascii_digit() {
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || ((chars[i] == '.' || chars[i] == ',')
                        && i + 1 < chars.len()
                        && chars[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            // Attached suffixes such as 3rd, 10am, 5k.
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            kind = TokKind::Number;
        } else if c.is_alphabetic() {
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_alphanumeric() {
                    i += 1;
                } else if (ch == '\'' || ch == '’' || ch == '-')
                    && i + 1 < chars.len()
                    && chars[i + 1].is_alphabetic()
                {
                    i += 1;
                } else {
                    break;
                }
            }
            kind = TokKind::Word;
        } else {
            i += 1;
            kind = TokKind::Punct;
        }
        let text: String = chars[start..i].iter().collect();
        let lower = text.to_lowercase().replace('’', "'");
        out.push(Tok { kind, start, end: i, text, lower });
    }
    let _ = is_word_char;
    out
}

/// A sentence as a range of token indices `[first, last)` and char offsets.
#[derive(Debug, Clone)]
pub struct Sentence {
    pub tok_start: usize,
    pub tok_end: usize,
    pub start: usize,
    pub end: usize,
}

const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "sr", "jr", "st", "vs", "etc", "e.g", "i.e", "approx", "dept",
    "inc", "ltd", "co", "no", "fig", "vol", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep",
    "sept", "oct", "nov", "dec", "mt", "rs", "govt", "pvt",
];

/// Split tokens into sentences on `.`, `!`, `?` (and paragraph breaks), aware of common abbreviations.
pub fn sentences(toks: &[Tok]) -> Vec<Sentence> {
    let mut out = Vec::new();
    let mut s = 0usize;
    let mut i = 0usize;
    while i < toks.len() {
        let t = &toks[i];
        let mut boundary = false;
        let mut end_after = i + 1;
        if t.kind == TokKind::Newline && newline_ends_sentence(toks, i) {
            boundary = true;
            end_after = i; // newline itself is not part of the sentence
        } else if t.kind == TokKind::Punct && matches!(t.text.as_str(), "." | "!" | "?" | "…") {
            // Abbreviation check for '.'
            let prev_word = toks[..i].iter().rev().find(|x| x.kind != TokKind::Space);
            let is_abbrev = t.text == "."
                && prev_word.is_some_and(|p| {
                    p.kind == TokKind::Word
                        && (ABBREVIATIONS.contains(&p.lower.as_str())
                            || (p.text.chars().count() == 1 && p.is_capitalized()))
                });
            // Decimal numbers are already part of Number tokens.
            if !is_abbrev {
                // absorb trailing closing punctuation and repeated terminators
                let mut j = i + 1;
                while j < toks.len()
                    && toks[j].kind == TokKind::Punct
                    && matches!(toks[j].text.as_str(), "." | "!" | "?" | "\"" | "'" | "”" | "’" | ")" | "]")
                {
                    j += 1;
                }
                end_after = j;
                boundary = true;
            }
        }
        if boundary {
            push_sentence(&mut out, toks, s, end_after);
            i = end_after.max(i + 1);
            s = i;
            continue;
        }
        i += 1;
    }
    push_sentence(&mut out, toks, s, toks.len());
    out
}

/// Blank lines always end a sentence. A single line break ends one only when the line looks
/// like a line of its own (short, a heading, a list item) rather than hard-wrapped prose.
fn newline_ends_sentence(toks: &[Tok], i: usize) -> bool {
    if toks[i].text.chars().filter(|c| *c == '\n').count() >= 2 {
        return true;
    }
    // Length of the line that ends here.
    let mut line_len = 0usize;
    let mut j = i;
    while j > 0 {
        j -= 1;
        if toks[j].kind == TokKind::Newline {
            break;
        }
        line_len += toks[j].end - toks[j].start;
    }
    if line_len < 60 {
        return true;
    }
    // Next line starts a list item or heading.
    match toks.get(i + 1) {
        Some(n) if n.kind == TokKind::Punct && matches!(n.text.as_str(), "-" | "*" | "•" | "#" | ">" | "|") => true,
        Some(n) if n.kind == TokKind::Number => true,
        None => true,
        _ => false,
    }
}

fn push_sentence(out: &mut Vec<Sentence>, toks: &[Tok], mut a: usize, mut b: usize) {
    while a < b && matches!(toks[a].kind, TokKind::Space | TokKind::Newline) {
        a += 1;
    }
    while b > a && matches!(toks[b - 1].kind, TokKind::Space | TokKind::Newline) {
        b -= 1;
    }
    if a < b && toks[a..b].iter().any(|t| matches!(t.kind, TokKind::Word | TokKind::Number)) {
        out.push(Sentence { tok_start: a, tok_end: b, start: toks[a].start, end: toks[b - 1].end });
    }
}

/// Indices of the word/number tokens of a sentence, skipping whitespace (punctuation kept).
pub fn content_indices(toks: &[Tok], s: &Sentence) -> Vec<usize> {
    (s.tok_start..s.tok_end).filter(|&i| !matches!(toks[i].kind, TokKind::Space | TokKind::Newline)).collect()
}

/// Copy the capitalisation pattern of `template` onto `replacement` (first letter / all caps).
pub fn match_case(replacement: &str, template: &str) -> String {
    let letters: Vec<char> = template.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() > 1 && letters.iter().all(|c| c.is_uppercase()) {
        return replacement.to_uppercase();
    }
    if template.chars().next().is_some_and(|c| c.is_uppercase()) {
        let mut cs = replacement.chars();
        return match cs.next() {
            Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
            None => String::new(),
        };
    }
    replacement.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sents(s: &str) -> Vec<String> {
        let chars: Vec<char> = s.chars().collect();
        let toks = tokenize(&chars);
        sentences(&toks).iter().map(|x| chars[x.start..x.end].iter().collect()).collect()
    }

    #[test]
    fn splits_sentences_with_abbreviations() {
        assert_eq!(
            sents("Dr. Rao arrived at 3.30 pm. He left! Did he?"),
            vec!["Dr. Rao arrived at 3.30 pm.", "He left!", "Did he?"]
        );
    }

    #[test]
    fn paragraph_breaks_end_sentences() {
        assert_eq!(sents("Hello there\nNew line here"), vec!["Hello there", "New line here"]);
    }

    #[test]
    fn match_case_works() {
        assert_eq!(match_case("bring forward", "Prepone"), "Bring forward");
        assert_eq!(match_case("bring forward", "PREPONE"), "BRING FORWARD");
        assert_eq!(match_case("bring forward", "prepone"), "bring forward");
    }
}
