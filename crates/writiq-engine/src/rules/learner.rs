//! Rules for constructions that are common when English is an additional language.
//!
//! Every rule here is written for precision over recall: it is better to miss an
//! error than to interrupt a writer with a wrong correction.

use super::{find_seq, is_sentence_initial, span_of, tok_at, Ctx, Hit, RuleInfo};
use crate::text::{match_case, TokKind};
use crate::types::{Category, Strictness};

pub static STATIVE: RuleInfo = RuleInfo {
    id: "writiq.StativeProgressive",
    category: Category::Correctness,
    kind: "grammar",
    title: "Verb form",
    explanation: "Verbs that describe a state rather than an action (know, understand, belong, own, \
need, prefer, consist, contain…) are normally used in the simple form, not the continuous \
\"-ing\" form: \"I know the answer\", not \"I am knowing the answer\". The continuous form is \
common in spoken Indian and East African English, but formal written English everywhere uses \
the simple form.",
    min_strictness: Strictness::Relaxed,
};

pub static SUGGEST_INF: RuleInfo = RuleInfo {
    id: "writiq.SuggestSomeoneTo",
    category: Category::Correctness,
    kind: "grammar",
    title: "Sentence structure",
    explanation: "\"Suggest\" and \"recommend\" are not followed by a person and \"to\": instead of \
\"She suggested me to apply\", write \"She suggested that I apply\" or \"She suggested applying\". \
Verbs such as \"advise\", \"ask\" and \"tell\" do work with that pattern: \"She advised me to apply\".",
    min_strictness: Strictness::Relaxed,
};

pub static EXPLAIN_ME: RuleInfo = RuleInfo {
    id: "writiq.ExplainToMe",
    category: Category::Correctness,
    kind: "grammar",
    title: "Missing preposition",
    explanation: "\"Explain\" needs \"to\" before the person: \"Can you explain to me how it works?\" \
or \"Can you explain how it works?\", not \"Can you explain me how it works?\".",
    min_strictness: Strictness::Relaxed,
};

pub static EXTRA_PREP: RuleInfo = RuleInfo {
    id: "writiq.ExtraPreposition",
    category: Category::Correctness,
    kind: "usage",
    title: "Extra word",
    explanation: "Some verbs take their object directly, without a preposition: we discuss a topic, \
mention an idea, emphasise a point, reach a place and request a document. Adding \"about\", \"on\", \
\"to\" or \"for\" after them is a common slip.",
    min_strictness: Strictness::Relaxed,
};

pub static MYSELF_INTRO: RuleInfo = RuleInfo {
    id: "writiq.MyselfIntroduction",
    category: Category::Correctness,
    kind: "grammar",
    title: "Introducing yourself",
    explanation: "\"Myself\" can't be the subject of a sentence. To introduce yourself, write \
\"I am Priya\" or \"My name is Priya\" rather than \"Myself Priya\".",
    min_strictness: Strictness::Relaxed,
};

pub static SUBJECT_PRONOUNS: RuleInfo = RuleInfo {
    id: "writiq.CompoundSubjectPronoun",
    category: Category::Correctness,
    kind: "grammar",
    title: "Pronoun",
    explanation: "When pronouns are the subject of a sentence, use the subject forms (I, he, she, we, \
they), and put yourself last out of courtesy: \"He and I went\", not \"Me and him went\". A quick \
test: remove the other person — you'd say \"I went\", not \"me went\".",
    min_strictness: Strictness::Relaxed,
};

pub static TO_TOO: RuleInfo = RuleInfo {
    id: "writiq.ToToo",
    category: Category::Correctness,
    kind: "word-choice",
    title: "To or too",
    explanation: "\"Too\" means \"excessively\" or \"also\": \"it was too late\", \"me too\". \"To\" is a \
preposition or part of a verb: \"go to Delhi\", \"to read\".",
    min_strictness: Strictness::Relaxed,
};

pub static YOURE_YOUR: RuleInfo = RuleInfo {
    id: "writiq.YoureYour",
    category: Category::Correctness,
    kind: "word-choice",
    title: "Your or you're",
    explanation: "\"Your\" shows possession: \"your reply\", \"your team\". \"You're\" is short for \"you are\": \
\"you're right\".",
    min_strictness: Strictness::Relaxed,
};

pub static RULES: &[&RuleInfo] = &[&STATIVE, &SUGGEST_INF, &EXPLAIN_ME, &EXTRA_PREP, &MYSELF_INTRO, &SUBJECT_PRONOUNS, &TO_TOO, &YOURE_YOUR];

pub fn run(ctx: &Ctx, out: &mut Vec<Hit>) {
    for s in ctx.sentences {
        let content = ctx.content(s);
        stative(ctx, &content, out);
        suggest_inf(ctx, &content, out);
        explain_me(ctx, &content, out);
        extra_prep(ctx, &content, out);
        myself_intro(ctx, &content, out);
        compound_subject(ctx, &content, out);
        to_too(ctx, &content, out);
        youre_your(ctx, &content, out);
    }
}

/// Words after which "you're" (you are) cannot follow, so "your" was meant:
/// "thank you for you're reply", "I read you're message".
const BEFORE_POSSESSIVE: &[&str] = &[
    "for", "to", "with", "of", "about", "on", "in", "at", "by", "from", "into", "under", "after",
    "before", "through", "during", "without", "within", "upon", "appreciate", "appreciated", "received",
    "receive", "read", "got", "saw", "liked", "love", "loved", "need", "share", "shared", "send", "sent",
    "check", "checked", "forward", "attach", "attached", "update", "updated", "submit", "submitted",
];

fn youre_your(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for i in 1..content.len() {
        let t = &ctx.toks[content[i]];
        if !t.is_any(&["you're", "youre"]) {
            continue;
        }
        let prev = &ctx.toks[content[i - 1]];
        let Some(next) = tok_at(ctx, content, i + 1) else { continue };
        if !prev.is_any(BEFORE_POSSESSIVE) || next.kind != TokKind::Word {
            continue;
        }
        // "about you're going" is still wrong, but "for you're not" etc. is better left to a human.
        if next.lower.ends_with("ing") || next.is_any(&["not", "a", "an", "the", "so", "very", "too", "right", "welcome", "here", "there"]) {
            continue;
        }
        if !(ctx.is_noun(&next.lower) || ctx.dict.get_word_metadata_str(&next.lower).is_some_and(|m| m.is_adjective())) {
            continue;
        }
        out.push(Hit {
            rule: &YOURE_YOUR,
            start: t.start,
            end: t.end,
            message: "Use \u{201c}your\u{201d} for something that belongs to the reader. \u{201c}You\u{2019}re\u{201d} means \u{201c}you are\u{201d}."
                .to_string(),
            replacements: vec![match_case("your", &t.text)],
        });
    }
}

const LINKING: &[&str] = &[
    "is", "was", "are", "were", "be", "been", "being", "am", "it's", "that's", "seems", "seemed",
    "looks", "looked", "feel", "felt", "feels", "getting", "got", "far", "way", "much",
];
const DEGREE_ADJ: &[&str] = &[
    "late", "early", "much", "many", "big", "small", "long", "short", "fast", "slow", "hard",
    "soon", "expensive", "difficult", "tired", "busy", "young", "old", "hot", "cold", "close",
    "high", "low", "heavy", "loud", "quiet", "costly", "complicated", "risky", "good", "bad",
];

fn to_too(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for i in 1..content.len() {
        let t = &ctx.toks[content[i]];
        if !t.is("to") {
            continue;
        }
        let prev = &ctx.toks[content[i - 1]];
        let Some(next) = tok_at(ctx, content, i + 1) else { continue };
        if !prev.is_any(LINKING) || !next.is_any(DEGREE_ADJ) {
            continue;
        }
        // "is to good effect" / "was to much acclaim": a noun after the adjective means "to" is a preposition.
        if let Some(after) = tok_at(ctx, content, i + 2) {
            if after.kind == TokKind::Word && ctx.is_noun(&after.lower) && !ctx.is_verb(&after.lower) && !after.is_any(&["to", "for", "and", "or", "but"]) {
                continue;
            }
        }
        out.push(Hit {
            rule: &TO_TOO,
            start: t.start,
            end: t.end,
            message: format!("Use \u{201c}too\u{201d} before \u{201c}{}\u{201d} to mean \u{201c}excessively\u{201d}.", next.lower),
            replacements: vec![match_case("too", &t.text)],
        });
    }
}

fn object_to_subject(w: &str) -> Option<&'static str> {
    Some(match w {
        "me" => "I",
        "him" => "he",
        "her" => "she",
        "us" => "we",
        "them" => "they",
        _ => return None,
    })
}

/// "Me and him went…" / "Him and me went…" at the start of a sentence.
fn compound_subject(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    if content.len() < 4 || !is_sentence_initial(ctx, content, 0) {
        return;
    }
    let a = &ctx.toks[content[0]];
    let and = &ctx.toks[content[1]];
    let b = &ctx.toks[content[2]];
    let verb = &ctx.toks[content[3]];
    if !and.is("and") || verb.kind != TokKind::Word || !ctx.is_verb(&verb.lower) {
        return;
    }
    let (Some(sa), Some(sb)) = (object_to_subject(&a.lower), object_to_subject(&b.lower)) else { return };
    // Both already subject forms? Nothing to do. ("she and I" are not in the object list.)
    let (other, me_first) = if sa == "I" { (sb, true) } else if sb == "I" { (sa, false) } else { (sa, false) };
    let replacement = if sa == "I" || sb == "I" {
        format!("{} and I", match_case(other, "X"))
    } else {
        format!("{} and {}", match_case(sa, "X"), sb)
    };
    let _ = me_first;
    out.push(Hit {
        rule: &SUBJECT_PRONOUNS,
        start: a.start,
        end: b.end,
        message: "Use subject pronouns (I, he, she, we, they) for the people doing the action.".into(),
        replacements: vec![replacement],
    });
}

/// (base, third-person singular, past, -ing)
const STATIVE_VERBS: &[(&str, &str, &str, &str)] = &[
    ("know", "knows", "knew", "knowing"),
    ("understand", "understands", "understood", "understanding"),
    ("believe", "believes", "believed", "believing"),
    ("belong", "belongs", "belonged", "belonging"),
    ("own", "owns", "owned", "owning"),
    ("possess", "possesses", "possessed", "possessing"),
    ("need", "needs", "needed", "needing"),
    ("prefer", "prefers", "preferred", "preferring"),
    ("seem", "seems", "seemed", "seeming"),
    ("consist", "consists", "consisted", "consisting"),
    ("contain", "contains", "contained", "containing"),
    ("resemble", "resembles", "resembled", "resembling"),
    ("deserve", "deserves", "deserved", "deserving"),
    ("depend", "depends", "depended", "depending"),
    ("agree", "agrees", "agreed", "agreeing"),
    ("have", "has", "had", "having"),
];

/// Words that, right after "having", show possession rather than an activity
/// ("is having two brothers" vs. "is having lunch").
const POSSESSION_OBJECTS: &[&str] = &[
    "experience", "knowledge", "brothers", "sisters", "siblings", "children", "kids", "sons",
    "daughters", "cousins", "many", "several", "few", "no", "any", "expertise", "skills",
];
const POSSESSION_AFTER_ARTICLE: &[&str] = &[
    "brother", "sister", "son", "daughter", "sibling", "car", "house", "flat", "laptop", "bike",
    "doubt", "query", "degree", "dog", "cat", "pet",
];
const NUMBER_WORDS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "fifteen", "twenty", "thirty", "hundred", "thousand", "both",
];

#[derive(Clone, Copy, PartialEq)]
enum Person {
    First,
    Third,
    Plural,
    PastSingular,
    PastPlural,
}

fn aux_person(word: &str) -> Option<Person> {
    Some(match word {
        "am" => Person::First,
        "is" => Person::Third,
        "are" => Person::Plural,
        "was" => Person::PastSingular,
        "were" => Person::PastPlural,
        _ => return None,
    })
}

/// Contractions that carry the auxiliary: returns (subject, person).
fn contraction_person(word: &str) -> Option<(&'static str, Person)> {
    Some(match word {
        "i'm" => ("I", Person::First),
        "he's" => ("he", Person::Third),
        "she's" => ("she", Person::Third),
        "it's" => ("it", Person::Third),
        "that's" => ("that", Person::Third),
        "we're" => ("we", Person::Plural),
        "you're" => ("you", Person::Plural),
        "they're" => ("they", Person::Plural),
        _ => return None,
    })
}

fn conjugate(v: &(&str, &str, &str, &str), p: Person, negated: bool) -> String {
    let (base, third, past, _) = *v;
    if negated {
        let aux = match p {
            Person::First | Person::Plural => "do not",
            Person::Third => "does not",
            Person::PastSingular | Person::PastPlural => "did not",
        };
        return format!("{aux} {base}");
    }
    match p {
        Person::First | Person::Plural => base.to_string(),
        Person::Third => third.to_string(),
        Person::PastSingular | Person::PastPlural => past.to_string(),
    }
}

fn stative(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for i in 0..content.len() {
        let t = &ctx.toks[content[i]];
        if t.kind != TokKind::Word {
            continue;
        }
        // Determine the auxiliary (plain or contracted) and the position of the -ing verb.
        let (person, subject, mut j) = if let Some(p) = aux_person(&t.lower) {
            (p, None, i + 1)
        } else if let Some((subj, p)) = contraction_person(&t.lower) {
            (p, Some(subj), i + 1)
        } else {
            continue;
        };
        let mut negated = false;
        if tok_at(ctx, content, j).is_some_and(|x| x.is("not")) {
            negated = true;
            j += 1;
        }
        let Some(v_tok) = tok_at(ctx, content, j) else { continue };
        let Some(verb) = STATIVE_VERBS.iter().find(|v| v_tok.is(v.3)) else { continue };

        // Guard: "being" questions, and "-ing" used as an adjective/noun after the verb.
        let next = tok_at(ctx, content, j + 1);
        if verb.0 == "have" {
            let Some(n) = next else { continue };
            let possessive = (n.kind == TokKind::Number)
                || n.is_any(NUMBER_WORDS)
                || n.is_any(POSSESSION_OBJECTS)
                || ((n.is("a") || n.is("an") || n.is("one"))
                    && tok_at(ctx, content, j + 2).is_some_and(|m| m.is_any(POSSESSION_AFTER_ARTICLE)));
            if !possessive {
                continue;
            }
        }
        if verb.0 == "depend" && !next.is_some_and(|n| n.is("on") || n.is("upon")) {
            continue;
        }
        if verb.0 == "agree" && !next.is_some_and(|n| n.is("with") || n.is("to") || n.is("that")) {
            continue;
        }
        // "is understanding" can be an adjective ("she is very understanding"): require that the
        // verb is followed by an object-like word, not end of sentence or punctuation.
        if matches!(verb.0, "understand" | "deserve" | "need") {
            match next {
                Some(n) if n.kind == TokKind::Word || n.kind == TokKind::Number => {}
                _ => continue,
            }
        }

        let first = &ctx.toks[content[i]];
        let mut replacement = conjugate(verb, person, negated);
        if let Some(subj) = subject {
            replacement = format!("{} {}", match_case(subj, &first.text), replacement);
        } else {
            replacement = match_case(&replacement, &first.text);
        }
        let (start, end) = span_of(ctx, content, i, j);
        let shown = ctx.text(start, end);
        out.push(Hit {
            rule: &STATIVE,
            start,
            end,
            message: format!(
                "\u{201c}{}\u{201d} describes a state, so the simple form reads more naturally than \u{201c}{}\u{201d}.",
                verb.0, shown
            ),
            replacements: vec![replacement],
        });
    }
}

const SUGGEST_VERBS: &[&str] = &[
    "suggest", "suggests", "suggested", "suggesting", "recommend", "recommends", "recommended",
    "recommending",
];

fn subject_form(obj: &str) -> Option<&'static str> {
    Some(match obj {
        "me" => "I",
        "him" => "he",
        "her" => "she",
        "us" => "we",
        "them" => "they",
        "you" => "you",
        _ => return None,
    })
}

/// A best-effort -ing form for a base verb.
pub(crate) fn ing_form(base: &str) -> String {
    let irregular = [
        ("be", "being"), ("see", "seeing"), ("die", "dying"), ("lie", "lying"), ("tie", "tying"),
        ("run", "running"), ("get", "getting"), ("put", "putting"), ("sit", "sitting"),
        ("stop", "stopping"), ("plan", "planning"), ("begin", "beginning"), ("swim", "swimming"),
        ("shop", "shopping"), ("set", "setting"), ("cut", "cutting"), ("let", "letting"),
        ("hit", "hitting"), ("win", "winning"), ("travel", "travelling"), ("admit", "admitting"),
        ("submit", "submitting"), ("commit", "committing"), ("refer", "referring"),
        ("prefer", "preferring"), ("transfer", "transferring"),
    ];
    if let Some((_, ing)) = irregular.iter().find(|(b, _)| *b == base) {
        return ing.to_string();
    }
    if base.ends_with("ee") || base.ends_with("ye") || base.ends_with("oe") {
        return format!("{base}ing");
    }
    if let Some(stem) = base.strip_suffix("ie") {
        return format!("{stem}ying");
    }
    if base.ends_with('e') && base.len() > 2 {
        return format!("{}ing", &base[..base.len() - 1]);
    }
    format!("{base}ing")
}

fn suggest_inf(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for i in 0..content.len() {
        let t = &ctx.toks[content[i]];
        if !t.is_any(SUGGEST_VERBS) {
            continue;
        }
        let Some(obj) = tok_at(ctx, content, i + 1) else { continue };
        let Some(subj) = subject_form(&obj.lower) else { continue };
        if !tok_at(ctx, content, i + 2).is_some_and(|x| x.is("to")) {
            continue;
        }
        let Some(v) = tok_at(ctx, content, i + 3) else { continue };
        if v.kind != TokKind::Word || !ctx.is_verb(&v.lower) {
            continue;
        }
        let (start, end) = span_of(ctx, content, i, i + 3);
        let verb_word = &t.text;
        let first = format!("{verb_word} that {subj} {}", v.lower);
        let second = format!("{verb_word} {}", ing_form(&v.lower));
        out.push(Hit {
            rule: &SUGGEST_INF,
            start,
            end,
            message: format!(
                "\u{201c}{}\u{201d} isn't followed by a person and \u{201c}to\u{201d}.",
                t.lower.trim_end_matches("ing").trim_end_matches("ed").trim_end_matches('s')
            ),
            replacements: vec![first, second],
        });
    }
}

fn explain_me(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for (a, b) in find_seq(ctx, content, &["explain|explains|explained|explaining", "me|us"]) {
        // "explain us" at the end of a sentence would be odd anyway; still a clear error.
        let (start, end) = span_of(ctx, content, a, b);
        let verb = &ctx.toks[content[a]].text;
        let obj = &ctx.toks[content[b]].lower;
        out.push(Hit {
            rule: &EXPLAIN_ME,
            start,
            end,
            message: "Use \u{201c}explain to\u{201d} before the person you're explaining to.".into(),
            replacements: vec![format!("{verb} to {obj}")],
        });
    }
}

struct ExtraPrep {
    pattern: &'static [&'static str],
    /// Index within the pattern of the word to remove.
    drop: usize,
    /// Optional constraint on the token after the match.
    next: Option<fn(&crate::text::Tok) -> bool>,
}

fn is_place(t: &crate::text::Tok) -> bool {
    (t.kind == TokKind::Word && t.is_capitalized())
        || t.is_any(&["home", "office", "station", "airport", "school", "college", "hospital", "destination", "there", "here"])
}

const EXTRA_PREPS: &[ExtraPrep] = &[
    ExtraPrep { pattern: &["cope|copes|coped|coping", "up", "with"], drop: 1, next: None },
    ExtraPrep { pattern: &["emphasize|emphasizes|emphasized|emphasizing|emphasise|emphasises|emphasised|emphasising", "on|upon"], drop: 1, next: None },
    ExtraPrep { pattern: &["mention|mentions|mentioned|mentioning", "about"], drop: 1, next: None },
    ExtraPrep { pattern: &["requested|requesting", "for"], drop: 1, next: None },
    ExtraPrep { pattern: &["reach|reached|reaches|reaching", "to"], drop: 1, next: Some(is_place) },
    ExtraPrep { pattern: &["investigate|investigates|investigated|investigating", "about|into"], drop: 1, next: None },
    ExtraPrep { pattern: &["discuss|discusses|discussed|discussing", "on|upon|over"], drop: 1, next: None },
    ExtraPrep { pattern: &["attend|attends|attended|attending", "to"], drop: 1, next: Some(|t| t.is_any(&["the", "a", "an", "class", "classes", "college", "school", "meeting", "meetings", "office", "lectures"])) },
];

fn extra_prep(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for rule in EXTRA_PREPS {
        for (a, b) in find_seq(ctx, content, rule.pattern) {
            if let Some(check) = rule.next {
                match tok_at(ctx, content, b + 1) {
                    Some(n) if check(n) => {}
                    _ => continue,
                }
            }
            // "attend to the patient" means "take care of": only flag "attend to" + institution/event words.
            if rule.pattern[0].starts_with("attend")
                && tok_at(ctx, content, b + 1).is_some_and(|n| n.is_any(&["the", "a", "an"]))
                && !tok_at(ctx, content, b + 2).is_some_and(|n| {
                    n.is_any(&["meeting", "class", "lecture", "conference", "wedding", "event", "session", "seminar", "workshop", "interview", "college", "school"])
                })
            {
                continue;
            }
            // "investigate into" is accepted in British usage; keep it only for "about".
            if rule.pattern[0].starts_with("investigate") && ctx.toks[content[b]].lower == "into" {
                continue;
            }
            let (start, end) = span_of(ctx, content, a, b);
            let kept: Vec<String> = (a..=b)
                .filter(|k| *k != a + rule.drop)
                .map(|k| ctx.toks[content[k]].text.clone())
                .collect();
            let dropped = &ctx.toks[content[a + rule.drop]].lower;
            out.push(Hit {
                rule: &EXTRA_PREP,
                start,
                end,
                message: format!(
                    "\u{201c}{}\u{201d} doesn't need \u{201c}{}\u{201d} here.",
                    ctx.toks[content[a]].lower, dropped
                ),
                replacements: vec![kept.join(" ")],
            });
        }
    }
}

fn myself_intro(ctx: &Ctx, content: &[usize], out: &mut Vec<Hit>) {
    for i in 0..content.len() {
        let t = &ctx.toks[content[i]];
        if !t.is("myself") || !is_sentence_initial(ctx, content, i) {
            continue;
        }
        let Some(n) = tok_at(ctx, content, i + 1) else { continue };
        // "Myself, I think…" is fine; we need a name directly after.
        if n.kind != TokKind::Word || !n.is_capitalized() || n.lower == "i" {
            continue;
        }
        out.push(Hit {
            rule: &MYSELF_INTRO,
            start: t.start,
            end: t.end,
            message: "Introduce yourself with \u{201c}I am\u{201d} or \u{201c}My name is\u{201d}.".into(),
            replacements: vec![match_case("I am", &t.text), "My name is".into()],
        });
    }
}

#[cfg(test)]
mod tests {
    use super::ing_form;

    #[test]
    fn ing_forms() {
        assert_eq!(ing_form("apply"), "applying");
        assert_eq!(ing_form("make"), "making");
        assert_eq!(ing_form("see"), "seeing");
        assert_eq!(ing_form("run"), "running");
        assert_eq!(ing_form("die"), "dying");
    }
}
