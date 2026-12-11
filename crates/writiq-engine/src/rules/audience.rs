//! Audience awareness: expressions that are standard in one variety of English but may
//! confuse readers elsewhere.
//!
//! Writiq treats these as *choices*, never as errors. They are raised only when the writer's
//! audience is global, or when the writer has chosen a different variety (in which case the
//! expression is probably unintended). Messages say where the expression is normal.

use super::{find_seq, span_of, tok_at, Ctx, Hit, RuleInfo};
use crate::text::{match_case, TokKind};
use crate::types::{Category, Strictness, Variety};

pub static REGIONAL: RuleInfo = RuleInfo {
    id: "writiq.RegionalExpression",
    category: Category::Audience,
    kind: "regional",
    title: "Regional expression",
    explanation: "This expression is standard in some varieties of English but may be unfamiliar to \
readers elsewhere. It isn't an error. Writiq mentions it because your audience is set to Global; \
switch the audience to Local to hide these notes.",
    min_strictness: Strictness::Relaxed,
};

pub static INDIAN_NUMBERS: RuleInfo = RuleInfo {
    id: "writiq.IndianNumberWords",
    category: Category::Audience,
    kind: "regional",
    title: "Lakh and crore",
    explanation: "A lakh is 100,000 and a crore is 10,000,000. They are everyday words in South Asia \
but most international readers don't know them, so Writiq offers the equivalent figure.",
    min_strictness: Strictness::Relaxed,
};

pub static RULES: &[&RuleInfo] = &[&REGIONAL, &INDIAN_NUMBERS];

const IN: &[Variety] = &[Variety::Indian];

struct Expr {
    pattern: &'static [&'static str],
    /// Replacements, applied with the case of the first matched word.
    replacements: &'static [&'static str],
    message: &'static str,
    home: &'static [Variety],
    /// Optional constraint on the next token.
    next: Option<fn(Option<&crate::text::Tok>) -> bool>,
    /// Optional constraint on the previous token.
    prev: Option<fn(Option<&crate::text::Tok>) -> bool>,
}

fn end_or_punct(t: Option<&crate::text::Tok>) -> bool {
    t.is_none_or(|t| t.kind == TokKind::Punct)
}

fn object_pronoun_or_end(t: Option<&crate::text::Tok>) -> bool {
    t.is_none_or(|t| {
        t.kind == TokKind::Punct || t.is_any(&["to", "back", "at", "on", "with", "by", "asap", "soon", "immediately", "me", "us"])
    })
}

fn person_object(t: Option<&crate::text::Tok>) -> bool {
    t.is_some_and(|t| t.is_any(&["me", "us", "you", "him", "her", "them", "the", "all", "everyone", "hr", "management"]))
}

fn from_or_of(t: Option<&crate::text::Tok>) -> bool {
    t.is_some_and(|t| t.is_any(&["from", "of", "in"]))
}

fn not_copula(t: Option<&crate::text::Tok>) -> bool {
    // "the same" as a pronoun follows an action verb or preposition: "review the same", "find the same".
    t.is_some_and(|t| {
        t.is_any(&[
            "review", "reviewed", "find", "found", "attached", "attach", "send", "sent", "share", "shared",
            "check", "checked", "verify", "verified", "approve", "approved", "process", "processed",
            "forward", "forwarded", "receive", "received", "confirm", "confirmed", "do", "did", "done",
            "update", "updated", "submit", "submitted", "sign", "signed", "of", "for", "about", "regarding",
        ])
    })
}

const EXPRESSIONS: &[Expr] = &[
    Expr { pattern: &["prepone"], replacements: &["bring forward", "move up"], message: "\u{201c}Prepone\u{201d} is common in Indian English; elsewhere, \u{201c}bring forward\u{201d} is clearer.", home: IN, next: None, prev: None },
    Expr { pattern: &["prepones"], replacements: &["brings forward", "moves up"], message: "\u{201c}Prepone\u{201d} is common in Indian English; elsewhere, \u{201c}bring forward\u{201d} is clearer.", home: IN, next: None, prev: None },
    Expr { pattern: &["preponed"], replacements: &["brought forward", "moved up"], message: "\u{201c}Prepone\u{201d} is common in Indian English; elsewhere, \u{201c}bring forward\u{201d} is clearer.", home: IN, next: None, prev: None },
    Expr { pattern: &["preponing"], replacements: &["bringing forward", "moving up"], message: "\u{201c}Prepone\u{201d} is common in Indian English; elsewhere, \u{201c}bring forward\u{201d} is clearer.", home: IN, next: None, prev: None },
    Expr { pattern: &["do", "the", "needful"], replacements: &["take care of this", "do what is needed"], message: "\u{201c}Do the needful\u{201d} is common in Indian English; international readers may prefer a specific request.", home: IN, next: None, prev: None },
    Expr { pattern: &["revert", "back"], replacements: &["reply", "get back"], message: "\u{201c}Revert back\u{201d} is redundant, and \u{201c}revert\u{201d} means \u{201c}reply\u{201d} mainly in South Asia.", home: &[], next: None, prev: None },
    Expr { pattern: &["revert"], replacements: &["reply"], message: "In Indian English \u{201c}revert\u{201d} often means \u{201c}reply\u{201d}; elsewhere it means \u{201c}go back to an earlier state\u{201d}.", home: IN, next: Some(object_pronoun_or_end), prev: Some(|p| p.is_some_and(|p| p.is_any(&["please", "kindly", "will", "to", "shall", "pls", "can", "could", "would", "and", "i", "we"]))) },
    Expr { pattern: &["at", "the", "earliest"], replacements: &["as soon as possible"], message: "\u{201c}At the earliest\u{201d} on its own is mainly South Asian usage; \u{201c}as soon as possible\u{201d} is understood everywhere.", home: IN, next: Some(end_or_punct), prev: None },
    Expr { pattern: &["updation"], replacements: &["update", "updating"], message: "\u{201c}Updation\u{201d} is used in Indian English; elsewhere \u{201c}update\u{201d} is the usual word.", home: IN, next: None, prev: None },
    Expr { pattern: &["out", "of", "station"], replacements: &["out of town", "travelling"], message: "\u{201c}Out of station\u{201d} is Indian English; \u{201c}out of town\u{201d} is understood more widely.", home: IN, next: None, prev: None },
    Expr { pattern: &["passed", "out"], replacements: &["graduated"], message: "In Indian English \u{201c}passed out\u{201d} can mean \u{201c}graduated\u{201d}; elsewhere it means \u{201c}fainted\u{201d}.", home: IN, next: Some(from_or_of), prev: None },
    Expr { pattern: &["pass", "out"], replacements: &["graduate"], message: "In Indian English \u{201c}pass out\u{201d} can mean \u{201c}graduate\u{201d}; elsewhere it means \u{201c}faint\u{201d}.", home: IN, next: Some(from_or_of), prev: None },
    Expr { pattern: &["cousin", "brother|sister"], replacements: &["cousin"], message: "In most varieties of English a cousin is simply a \u{201c}cousin\u{201d}.", home: IN, next: None, prev: None },
    Expr { pattern: &["cousin", "brothers|sisters"], replacements: &["cousins"], message: "In most varieties of English cousins are simply \u{201c}cousins\u{201d}.", home: IN, next: None, prev: None },
    Expr { pattern: &["good", "name"], replacements: &["name"], message: "\u{201c}Good name\u{201d} is a polite Indian English form; elsewhere it can read as odd.", home: IN, next: None, prev: Some(|p| p.is_some_and(|p| p.is_any(&["your", "his", "her", "their"]))) },
    Expr { pattern: &["the", "same"], replacements: &["it"], message: "Using \u{201c}the same\u{201d} as a pronoun is common in Indian business English; \u{201c}it\u{201d} or naming the thing is clearer elsewhere.", home: IN, next: Some(end_or_punct), prev: Some(not_copula) },
    Expr { pattern: &["intimate|intimated|intimating"], replacements: &["inform"], message: "In Indian English \u{201c}intimate\u{201d} can mean \u{201c}inform\u{201d}; elsewhere it usually means \u{201c}close and personal\u{201d}.", home: IN, next: Some(person_object), prev: Some(|p| p.is_some_and(|p| p.is_any(&["please", "kindly", "will", "to", "shall", "be", "been", "was", "were", "is", "are", "and", "i", "we"]))) },
    Expr { pattern: &["today|now|tomorrow|yesterday|here|there", "itself"], replacements: &[], message: "\u{201c}Itself\u{201d} for emphasis (\u{201c}today itself\u{201d}) is Indian English; elsewhere write \u{201c}this very day\u{201d}, \u{201c}right now\u{201d} or just the time word.", home: IN, next: None, prev: None },
    Expr { pattern: &["ask|asked|asking|clear|cleared|clearing|clarify|clarified|clarifying", "my|your|a|the|some|all|these|this|our|his|her|their", "doubt|doubts"], replacements: &[], message: "In Indian English a \u{201c}doubt\u{201d} can mean a question; elsewhere it means uncertainty, so \u{201c}question\u{201d} is clearer.", home: IN, next: None, prev: None },
    Expr { pattern: &["fresher"], replacements: &["recent graduate", "entry-level candidate"], message: "\u{201c}Fresher\u{201d} (a new graduate) is South Asian usage; it may be unfamiliar elsewhere.", home: IN, next: None, prev: None },
    Expr { pattern: &["freshers"], replacements: &["recent graduates", "entry-level candidates"], message: "\u{201c}Freshers\u{201d} (new graduates) is South Asian usage; in the UK it means first-year students.", home: IN, next: None, prev: None },
    Expr { pattern: &["pfa"], replacements: &["Please find attached", "I've attached"], message: "\u{201c}PFA\u{201d} is an abbreviation many readers won't recognise.", home: &[], next: None, prev: None },
    Expr { pattern: &["co-brother"], replacements: &["brother-in-law"], message: "\u{201c}Co-brother\u{201d} is Indian English; elsewhere \u{201c}brother-in-law\u{201d} is used.", home: IN, next: None, prev: None },
    Expr { pattern: &["co-sister"], replacements: &["sister-in-law"], message: "\u{201c}Co-sister\u{201d} is Indian English; elsewhere \u{201c}sister-in-law\u{201d} is used.", home: IN, next: None, prev: None },
    Expr { pattern: &["timepass"], replacements: &["a way to pass the time"], message: "\u{201c}Timepass\u{201d} is Indian English slang; it may be unfamiliar elsewhere.", home: IN, next: None, prev: None },
];

pub fn run(ctx: &Ctx, out: &mut Vec<Hit>) {
    for s in ctx.sentences {
        let content = ctx.content(s);
        for e in EXPRESSIONS {
            if !e.home.is_empty() && !ctx.audience_needs(e.home) {
                continue;
            }
            for (a, b) in find_seq(ctx, &content, e.pattern) {
                if let Some(check) = e.next {
                    if !check(tok_at(ctx, &content, b + 1)) {
                        continue;
                    }
                }
                if let Some(check) = e.prev {
                    if !check(if a == 0 { None } else { tok_at(ctx, &content, a - 1) }) {
                        continue;
                    }
                }
                let (mut start, mut end) = span_of(ctx, &content, a, b);
                let first = &ctx.toks[content[a]];
                let mut reps: Vec<String> =
                    e.replacements.iter().map(|r| match_case(r, &first.text)).collect();
                // Special shapes: "doubt" → "question" keeps the rest of the phrase.
                if e.pattern.len() == 3 && e.pattern[2].starts_with("doubt") {
                    let d = &ctx.toks[content[b]];
                    start = d.start;
                    end = d.end;
                    reps = vec![if d.lower == "doubts" { "questions".into() } else { "question".into() }];
                }
                if e.pattern.len() == 2 && e.pattern[1] == "itself" {
                    let w = &ctx.toks[content[a]];
                    reps = match w.lower.as_str() {
                        "now" => vec![match_case("right now", &w.text)],
                        "here" => vec![match_case("right here", &w.text)],
                        "there" => vec![match_case("right there", &w.text)],
                        other => vec![match_case(other, &w.text), match_case(&format!("this very day"), &w.text)]
                            .into_iter()
                            .take(if other == "today" { 2 } else { 1 })
                            .collect(),
                    };
                }
                out.push(Hit {
                    rule: &REGIONAL,
                    start,
                    end,
                    message: e.message.to_string(),
                    replacements: reps,
                });
            }
        }
        indian_numbers(ctx, &content, out);
    }
}

fn parse_amount(s: &str) -> Option<f64> {
    s.replace(',', "").parse::<f64>().ok()
}

/// Format a whole number with Western thousands separators.
fn group_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn western_amount(value: f64) -> String {
    if value >= 1_000_000_000.0 {
        let b = value / 1_000_000_000.0;
        format!("{} billion", trim_float(b))
    } else if value >= 1_000_000.0 {
        let m = value / 1_000_000.0;
        format!("{} million", trim_float(m))
    } else {
        group_thousands(value.round() as u64)
    }
}

fn trim_float(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn indian_numbers(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    if !ctx.audience_needs(IN) {
        return;
    }
    for i in 1..content.len() {
        let t = &ctx.toks[content[i]];
        let mult = match t.lower.as_str() {
            "lakh" | "lakhs" | "lac" | "lacs" => 100_000.0,
            "crore" | "crores" => 10_000_000.0,
            _ => continue,
        };
        let n = &ctx.toks[content[i - 1]];
        if n.kind != TokKind::Number {
            continue;
        }
        let Some(v) = parse_amount(&n.text) else { continue };
        let value = v * mult;
        let western = western_amount(value);
        out.push(Hit {
            rule: &INDIAN_NUMBERS,
            start: n.start,
            end: t.end,
            message: format!(
                "International readers may not know \u{201c}{}\u{201d}. {} {} is {}.",
                t.lower,
                n.text,
                t.lower,
                western
            ),
            replacements: vec![western.clone(), format!("{western} ({} {})", n.text, t.text)],
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_formatting() {
        assert_eq!(western_amount(200_000.0), "200,000");
        assert_eq!(western_amount(150_000.0), "150,000");
        assert_eq!(western_amount(50_000_000.0), "50 million");
        assert_eq!(western_amount(25_000_000.0), "25 million");
        assert_eq!(western_amount(1_500_000_000.0), "1.5 billion");
    }
}
