//! Wordy phrases and redundancies that have a clearly shorter equivalent.

use super::{find_seq, span_of, tok_at, Ctx, Hit, RuleInfo};
use crate::text::{match_case, TokKind};
use crate::types::{Category, Strictness};

pub static WORDY: RuleInfo = RuleInfo {
    id: "writiq.WordyPhrase",
    category: Category::Clarity,
    kind: "wordiness",
    title: "Wordy phrase",
    explanation: "Shorter phrases are easier to read and usually sound more confident. The longer \
form isn't wrong; Writiq simply offers a tighter equivalent with the same meaning.",
    min_strictness: Strictness::Balanced,
};

pub static WORDY_STYLE: RuleInfo = RuleInfo {
    id: "writiq.WordyPhraseStyle",
    category: Category::Style,
    kind: "wordiness",
    title: "Could be shorter",
    explanation: "A matter of taste: this phrase has a shorter equivalent. Writiq shows these only in \
Thorough mode.",
    min_strictness: Strictness::Thorough,
};

pub static REDUNDANT: RuleInfo = RuleInfo {
    id: "writiq.Redundancy",
    category: Category::Clarity,
    kind: "redundancy",
    title: "Redundant word",
    explanation: "One word already carries the meaning of the other, so the pair can be shortened \
without losing anything: \"return back\" → \"return\", \"past history\" → \"history\".",
    min_strictness: Strictness::Balanced,
};

pub static LONG_SENTENCE: RuleInfo = RuleInfo {
    id: "writiq.LongSentence",
    category: Category::Clarity,
    kind: "readability",
    title: "Long sentence",
    explanation: "Readers find sentences of more than about 35 words hard to follow, especially on \
screens and for people reading in a second language. Consider splitting it into two.",
    min_strictness: Strictness::Balanced,
};

pub static RULES: &[&RuleInfo] = &[&WORDY, &WORDY_STYLE, &REDUNDANT, &LONG_SENTENCE];

struct Phrase {
    pattern: &'static [&'static str],
    replacements: &'static [&'static str],
    thorough: bool,
}

const fn p(pattern: &'static [&'static str], replacements: &'static [&'static str]) -> Phrase {
    Phrase { pattern, replacements, thorough: false }
}
const fn t(pattern: &'static [&'static str], replacements: &'static [&'static str]) -> Phrase {
    Phrase { pattern, replacements, thorough: true }
}

const WORDY_PHRASES: &[Phrase] = &[
    p(&["in", "order", "to"], &["to"]),
    p(&["due", "to", "the", "fact", "that"], &["because"]),
    p(&["owing", "to", "the", "fact", "that"], &["because"]),
    p(&["in", "view", "of", "the", "fact", "that"], &["because"]),
    p(&["in", "spite", "of", "the", "fact", "that"], &["although"]),
    p(&["despite", "the", "fact", "that"], &["although"]),
    p(&["at", "this", "point", "in", "time"], &["now"]),
    p(&["at", "this", "moment", "in", "time"], &["now"]),
    p(&["at", "the", "present", "time"], &["now", "currently"]),
    p(&["in", "the", "event", "that"], &["if"]),
    p(&["in", "the", "near", "future"], &["soon"]),
    p(&["a", "large", "number", "of"], &["many"]),
    p(&["a", "great", "number", "of"], &["many"]),
    p(&["a", "small", "number", "of"], &["a few"]),
    p(&["has", "the", "ability", "to"], &["can"]),
    p(&["have", "the", "ability", "to"], &["can"]),
    p(&["had", "the", "ability", "to"], &["could"]),
    p(&["for", "the", "purpose", "of"], &["for", "to"]),
    p(&["with", "regard", "to"], &["about", "regarding"]),
    p(&["with", "regards", "to"], &["about", "regarding"]),
    p(&["in", "regard", "to"], &["about", "regarding"]),
    p(&["in", "regards", "to"], &["about", "regarding"]),
    p(&["on", "a", "daily", "basis"], &["daily", "every day"]),
    p(&["on", "a", "weekly", "basis"], &["weekly", "every week"]),
    p(&["on", "a", "monthly", "basis"], &["monthly", "every month"]),
    p(&["on", "a", "yearly", "basis"], &["yearly", "every year"]),
    p(&["on", "a", "regular", "basis"], &["regularly"]),
    p(&["take", "into", "consideration"], &["consider"]),
    p(&["takes", "into", "consideration"], &["considers"]),
    p(&["took", "into", "consideration"], &["considered"]),
    p(&["taken", "into", "consideration"], &["considered"]),
    p(&["give", "consideration", "to"], &["consider"]),
    p(&["came", "to", "the", "conclusion"], &["concluded"]),
    p(&["come", "to", "the", "conclusion"], &["conclude"]),
    p(&["in", "close", "proximity", "to"], &["near"]),
    p(&["prior", "to"], &["before"]),
    p(&["subsequent", "to"], &["after"]),
    p(&["in", "the", "absence", "of"], &["without"]),
    p(&["is", "in", "a", "position", "to"], &["can"]),
    p(&["are", "in", "a", "position", "to"], &["can"]),
    p(&["until", "such", "time", "as"], &["until"]),
    p(&["for", "the", "reason", "that"], &["because"]),
    p(&["with", "the", "exception", "of"], &["except"]),
    t(&["make", "a", "decision"], &["decide"]),
    t(&["made", "a", "decision"], &["decided"]),
    t(&["making", "a", "decision"], &["deciding"]),
    t(&["it", "is", "important", "to", "note", "that"], &["note that", ""]),
    t(&["it", "should", "be", "noted", "that"], &["note that", ""]),
    t(&["as", "a", "matter", "of", "fact"], &["in fact"]),
    t(&["each", "and", "every"], &["every", "each"]),
    t(&["first", "and", "foremost"], &["first"]),
    t(&["a", "majority", "of"], &["most"]),
    t(&["the", "majority", "of"], &["most"]),
    t(&["is", "able", "to"], &["can"]),
    t(&["are", "able", "to"], &["can"]),
    t(&["in", "the", "process", "of"], &[""]),
    t(&["at", "all", "times"], &["always"]),
];

const REDUNDANCIES: &[(&[&str], &str)] = &[
    (&["return", "back"], "return"),
    (&["returned", "back"], "returned"),
    (&["returning", "back"], "returning"),
    (&["reply", "back"], "reply"),
    (&["replied", "back"], "replied"),
    (&["repeat", "again"], "repeat"),
    (&["repeated", "again"], "repeated"),
    (&["past", "history"], "history"),
    (&["future", "plans"], "plans"),
    (&["end", "result"], "result"),
    (&["final", "outcome"], "outcome"),
    (&["close", "proximity"], "proximity"),
    (&["advance", "planning"], "planning"),
    (&["added", "bonus"], "bonus"),
    (&["unexpected", "surprise"], "surprise"),
    (&["completely", "finished"], "finished"),
    (&["absolutely", "essential"], "essential"),
    (&["true", "fact"], "fact"),
    (&["true", "facts"], "facts"),
    (&["personal", "opinion"], "opinion"),
    (&["join", "together"], "join"),
    (&["merge", "together"], "merge"),
    (&["combine", "together"], "combine"),
    (&["collaborate", "together"], "collaborate"),
    (&["revert", "back"], "revert"),
    (&["new", "innovation"], "innovation"),
    (&["new", "innovations"], "innovations"),
    (&["still", "remains"], "remains"),
    (&["mutual", "cooperation"], "cooperation"),
];

pub fn run(ctx: &Ctx, out: &mut Vec<Hit>) {
    for s in ctx.sentences {
        let content = ctx.content(s);
        for ph in WORDY_PHRASES {
            for (a, b) in find_seq(ctx, &content, ph.pattern) {
                let (mut start, mut end) = span_of(ctx, &content, a, b);
                let first = &ctx.toks[content[a]].text;
                let mut reps: Vec<String> = Vec::new();
                for r in ph.replacements {
                    if r.is_empty() {
                        // Removing the phrase: also remove one adjacent space.
                        reps.push(String::new());
                    } else {
                        reps.push(match_case(r, first));
                    }
                }
                if reps.iter().any(|r| r.is_empty()) {
                    // widen to eat the following space so removal leaves clean text
                    if end < ctx.chars.len() && ctx.chars[end] == ' ' {
                        end += 1;
                        for r in reps.iter_mut().filter(|r| !r.is_empty()) {
                            r.push(' ');
                        }
                    } else if start > 0 && ctx.chars[start - 1] == ' ' {
                        start -= 1;
                        for r in reps.iter_mut().filter(|r| !r.is_empty()) {
                            r.insert(0, ' ');
                        }
                    }
                    // After removing a sentence-initial phrase, the next word should be capitalised.
                    let next = tok_at(ctx, &content, b + 1);
                    if super::is_sentence_initial(ctx, &content, a) {
                        if let Some(n) = next {
                            if n.kind == TokKind::Word {
                                end = n.end;
                                let cap = match_case(&n.text, "X");
                                for r in reps.iter_mut() {
                                    if r.is_empty() {
                                        *r = cap.clone();
                                    } else {
                                        r.push_str(&n.text);
                                    }
                                }
                            }
                        }
                    }
                }
                let shown = ctx.text(span_of(ctx, &content, a, b).0, span_of(ctx, &content, a, b).1);
                let msg = match ph.replacements.first() {
                    Some(r) if r.is_empty() => format!("\u{201c}{shown}\u{201d} can usually be left out."),
                    Some(r) => format!("\u{201c}{r}\u{201d} says the same as \u{201c}{shown}\u{201d} in fewer words."),
                    None => String::new(),
                };
                out.push(Hit {
                    rule: if ph.thorough { &WORDY_STYLE } else { &WORDY },
                    start,
                    end,
                    message: msg,
                    replacements: reps,
                });
            }
        }
        for (pat, rep) in REDUNDANCIES {
            // "revert back" is handled with a richer message by the audience rules.
            if pat[0] == "revert" {
                continue;
            }
            for (a, b) in find_seq(ctx, &content, pat) {
                let (start, end) = span_of(ctx, &content, a, b);
                let first = &ctx.toks[content[a]].text;
                let shown = ctx.text(start, end);
                out.push(Hit {
                    rule: &REDUNDANT,
                    start,
                    end,
                    message: format!("\u{201c}{shown}\u{201d} repeats itself; \u{201c}{rep}\u{201d} is enough."),
                    replacements: vec![match_case(rep, first)],
                });
            }
        }
        long_sentence(ctx, s, &content, out);
    }
}

const LONG_SENTENCE_WORDS: usize = 35;

fn long_sentence(ctx: &Ctx, s: &crate::text::Sentence, content: &[usize], out: &mut Vec<Hit>) {
    let words = content
        .iter()
        .filter(|&&i| matches!(ctx.toks[i].kind, TokKind::Word | TokKind::Number))
        .count();
    if words <= LONG_SENTENCE_WORDS {
        return;
    }
    out.push(Hit {
        rule: &LONG_SENTENCE,
        start: s.start,
        end: s.end,
        message: format!("This sentence has {words} words. Splitting it would make it easier to follow."),
        replacements: vec![],
    });
}
