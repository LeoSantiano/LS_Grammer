//! Number, agreement, verb form and question order.
//!
//! These are the everyday slips of people who learned English as an additional language that the
//! base rules miss. English is ambiguous enough that each rule insists on the surrounding words that
//! make the mistake certain (a determiner before, an object after, a question mark at the end), and
//! stays quiet otherwise. `tests/corpus.rs` holds both the mistakes and the look-alikes.

use super::{find_seq, is_sentence_initial, learner::ing_form, span_of, tok_at, Ctx, Hit, RuleInfo};
use crate::text::{match_case, Tok, TokKind};
use crate::types::{Category, Strictness};

macro_rules! rule {
    ($name:ident, $id:literal, $kind:literal, $title:literal, $explanation:literal) => {
        pub static $name: RuleInfo = RuleInfo {
            id: $id,
            category: Category::Correctness,
            kind: $kind,
            title: $title,
            explanation: $explanation,
            min_strictness: Strictness::Relaxed,
        };
    };
}

rule!(UNCOUNTABLE, "writiq.Uncountable", "grammar", "Uncountable noun",
    "Words such as information, advice, furniture, equipment, luggage and news name a mass, not separate things. \
They have no plural, don't follow \"a\" or \"an\", and take a singular verb: \"the information is\", \"some advice\", \
\"a piece of furniture\".");
rule!(NOUN_NUMBER, "writiq.NounNumber", "agreement", "Singular or plural",
    "\"Each\" and \"every\" go with a singular noun (each student). \"One of my\" goes with a plural noun (one of my \
friends). \"This\" goes with one thing, \"these\" and \"those\" with more than one.");
rule!(AGREEMENT, "writiq.SubjectVerb", "agreement", "Subject and verb",
    "The verb matches its subject: \"the boys are\", \"the results were\", \"my brother works\", \"there are many people\".");
rule!(VERB_FORM, "writiq.VerbForm", "grammar", "Verb form",
    "After can, could, will, would, should and must, use the plain verb without \"to\" or \"-s\": \"she must go\", \"he can \
speak\". After \"to\", use the plain verb as well: \"I used to go\". \"Seen\" and \"done\" need \"have\" or \"has\"; on \
their own, use \"saw\" and \"did\".");
rule!(VERB_PATTERN, "writiq.VerbPattern", "grammar", "Verb pattern",
    "Some verbs fix the form of what follows: \"look forward to meeting\", \"suggested going\", \"made me wait\", \"said \
that\" but \"told me that\".");
rule!(THAN_TO, "writiq.ThanTo", "usage", "Than or to",
    "\"Senior\", \"junior\", \"superior\", \"inferior\" and \"prefer\" are followed by \"to\", not \"than\": \"senior to me\", \
\"I prefer tea to coffee\".");
rule!(EXTRA_WORD, "writiq.ExtraWord", "usage", "Extra word",
    "\"Home\" needs no \"to\" after a verb of movement: \"I am going home\". A sentence that starts with \"although\" or \
\"though\" doesn't need \"but\" as well. We travel \"on foot\", not \"by walk\".");
rule!(PRONOUN, "writiq.PronounForm", "grammar", "Pronoun",
    "As the subject, use \"I\" and put yourself last: \"My friend and I went\". After a preposition, use \"me\": \"between \
you and me\".");
rule!(QUESTION, "writiq.QuestionOrder", "word-order", "Question",
    "In a direct question the verb comes before the subject: \"What are you doing?\". In an indirect question it comes \
after: \"Can you tell me where the station is?\". A direct question ends with a question mark.");
rule!(CONFUSED, "writiq.ConfusedWord", "word-choice", "Similar words",
    "These words sound alike but mean different things: your / you're, whose / who's, effect / affect, accept / except, \
lets / let's.");
rule!(CAPITAL_DAY, "writiq.DayOrMonth", "capitalization", "Capital letter",
    "Days of the week and months start with a capital letter in English.");

pub static RULES: &[&RuleInfo] = &[
    &UNCOUNTABLE, &NOUN_NUMBER, &AGREEMENT, &VERB_FORM, &VERB_PATTERN, &THAN_TO, &EXTRA_WORD, &PRONOUN, &QUESTION,
    &CONFUSED, &CAPITAL_DAY,
];

/// One sentence: the tokens that matter, plus where hits go.
struct S<'a, 'b> {
    ctx: &'a Ctx<'a>,
    content: &'a [usize],
    out: &'b mut Vec<Hit>,
}

impl<'a> S<'a, '_> {
    fn t(&self, i: usize) -> Option<&'a Tok> {
        tok_at(self.ctx, self.content, i)
    }
    fn is(&self, i: usize, words: &[&str]) -> bool {
        self.t(i).is_some_and(|t| t.is_any(words))
    }
    fn punct(&self, i: usize, marks: &str) -> bool {
        self.t(i).is_some_and(|t| t.kind == TokKind::Punct && marks.contains(t.text.as_str()))
    }
    /// The phrase ends here: nothing follows, or punctuation does.
    fn ends(&self, i: usize) -> bool {
        self.t(i).is_none_or(|t| t.kind == TokKind::Punct && !matches!(t.text.as_str(), "'" | "’" | "-" | "\"" | "“"))
    }
    /// Start of the sentence, or of a clause after a comma or a joining word. "And" and "or" are left
    /// out because they also join nouns ("the cake and the chips").
    fn clause_start(&self, i: usize) -> bool {
        is_sentence_initial(self.ctx, self.content, i)
            || self.is(i - 1, &["but", "because", "that", "if", "since", "although", "though", "while", "so"])
    }
    fn hit(&mut self, rule: &'static RuleInfo, a: usize, b: usize, message: impl Into<String>, fixes: &[String]) {
        let (start, end) = span_of(self.ctx, self.content, a, b);
        self.out.push(Hit { rule, start, end, message: message.into(), replacements: fixes.to_vec() });
    }
    /// Replace one word, keeping its capitalisation.
    fn swap(&mut self, rule: &'static RuleInfo, i: usize, to: &str, message: impl Into<String>) {
        let fix = match_case(to, &self.t(i).expect("swap needs a token").text);
        self.hit(rule, i, i, message, &[fix]);
    }
    fn plural_only(&self, t: &Tok) -> bool {
        t.kind == TokKind::Word && !t.is_capitalized() && !t.lower.contains(['\'', '-'])
            && !LOOKS_PLURAL.contains(&t.lower.as_str())
            && self.ctx.dict.get_word_metadata_str(&t.lower).is_some_and(|m| m.is_plural_noun_only())
    }
    fn singular_only(&self, t: &Tok) -> bool {
        t.kind == TokKind::Word && !t.is_capitalized() && !t.lower.contains(['\'', '-']) && !INVARIANT_OR_GROUP.contains(&t.lower.as_str())
            && self.ctx.dict.get_word_metadata_str(&t.lower)
                .is_some_and(|m| m.is_singular_noun() && !m.is_plural_noun() && m.is_countable_noun())
    }
    fn noun(&self, t: &Tok) -> bool {
        t.kind == TokKind::Word && self.ctx.is_noun(&t.lower)
    }
    fn lemma(&self, t: &Tok) -> bool {
        t.kind == TokKind::Word && self.ctx.dict.get_word_metadata_str(&t.lower).is_some_and(|m| m.is_verb_lemma())
    }
    fn singular_of(&self, plural: &str) -> Option<String> {
        if let Some((_, one)) = IRREGULAR_PLURALS.iter().find(|(many, _)| *many == plural) {
            return Some(one.to_string());
        }
        let mut guesses = Vec::new();
        if let Some(stem) = plural.strip_suffix("ies") {
            guesses.push(format!("{stem}y"));
        }
        if let Some(stem) = plural.strip_suffix('s') {
            guesses.push(stem.to_string());
        }
        if let Some(stem) = plural.strip_suffix("es") {
            guesses.push(stem.to_string());
        }
        guesses.into_iter().find(|g| self.ctx.dict.get_word_metadata_str(g).is_some_and(|m| m.is_singular_noun()))
    }
    fn plural_of(&self, one: &str) -> Option<String> {
        if let Some((many, _)) = IRREGULAR_PLURALS.iter().find(|(_, o)| *o == one) {
            return Some(many.to_string());
        }
        let many = plural_form(one);
        self.ctx.is_noun(&many).then_some(many)
    }
}

const IRREGULAR_PLURALS: &[(&str, &str)] = &[
    ("children", "child"), ("men", "man"), ("women", "woman"), ("people", "person"), ("feet", "foot"),
    ("teeth", "tooth"), ("wives", "wife"), ("lives", "life"), ("knives", "knife"), ("leaves", "leaf"),
];

/// Plural in form, but used with a singular verb or as a unit.
const LOOKS_PLURAL: &[&str] = &[
    "news", "series", "species", "means", "headquarters", "politics", "economics", "physics", "mathematics", "maths",
    "statistics", "ethics", "athletics", "gymnastics", "linguistics", "electronics", "logistics", "analytics", "genetics",
    "mechanics", "dynamics", "robotics", "acoustics", "optics", "graphics", "tactics", "basics", "specifics", "semantics",
    "aerobics", "classics", "metrics", "savings", "works", "gallows", "barracks", "crossroads", "innings", "billiards",
    "darts", "measles", "diabetes", "data", "media", "agenda", "sports", "dollars", "rupees", "pounds", "euros", "years",
    "months", "weeks", "days", "hours", "minutes", "miles", "kilometres", "kilometers", "metres", "meters", "odds",
    "others", "times", "thanks", "contents", "plus", "lots", "kudos", "sales", "goods", "people",
];

/// Singular in form, but fine with a plural sense ("one of our staff").
const INVARIANT_OR_GROUP: &[&str] = &[
    "staff", "team", "family", "crew", "police", "sheep", "fish", "deer", "aircraft", "offspring", "people", "kind",
    "sort", "type", "data", "media", "group", "own", "favourite", "favorite", "best", "few", "many",
];

const BE_PAST_PRESENT: &[&str] = &["is", "was", "are", "were"];
const SUBJECTS: &[&str] = &["i", "he", "she", "they", "we", "you", "it"];
const OBJECTS: &[&str] = &["me", "him", "her", "us", "them", "you"];

fn plural_form(one: &str) -> String {
    let before_y = one.chars().rev().nth(1);
    if one.ends_with('y') && !before_y.is_some_and(|c| "aeiou".contains(c)) {
        format!("{}ies", &one[..one.len() - 1])
    } else if ["s", "x", "z", "ch", "sh"].iter().any(|e| one.ends_with(e)) {
        format!("{one}es")
    } else {
        format!("{one}s")
    }
}

/// Third-person singular of a plain verb.
fn third_person(base: &str) -> String {
    match base {
        "have" => "has".into(),
        "do" | "go" => format!("{base}es"),
        "don't" => "doesn't".into(),
        _ => plural_form(base),
    }
}

fn plain_form_of_past(past: &str) -> Option<&'static str> {
    Some(match past {
        "went" => "go",
        "came" => "come",
        "ate" => "eat",
        "gave" => "give",
        "took" => "take",
        "wrote" => "write",
        "knew" => "know",
        "bought" => "buy",
        "brought" => "bring",
        "told" => "tell",
        "did" => "do",
        "became" => "become",
        "began" => "begin",
        "forgot" => "forget",
        "chose" => "choose",
        _ => return None,
    })
}

pub fn run(ctx: &Ctx, out: &mut Vec<Hit>) {
    for sentence in ctx.sentences {
        let content = ctx.content(sentence);
        let mut s = S { ctx, content: &content, out };
        uncountable(&mut s);
        noun_number(&mut s);
        subject_verb(&mut s);
        there_be(&mut s);
        verb_form(&mut s);
        verb_pattern(&mut s);
        small_words(&mut s);
        pronouns(&mut s);
        questions(&mut s);
        confused_words(&mut s);
        days_and_months(&mut s);
    }
}

const UNCOUNTABLE_PLURALS: &[(&str, &str)] = &[
    ("informations", "information"), ("advices", "advice"), ("furnitures", "furniture"), ("equipments", "equipment"),
    ("luggages", "luggage"), ("baggages", "baggage"), ("softwares", "software"), ("hardwares", "hardware"),
    ("homeworks", "homework"), ("feedbacks", "feedback"), ("sceneries", "scenery"), ("knowledges", "knowledge"),
];
const UNCOUNTABLE_NOUNS: &[&str] = &[
    "information", "advice", "furniture", "equipment", "luggage", "baggage", "software", "homework", "feedback", "news",
];

fn uncountable(s: &mut S) {
    for i in 0..s.content.len() {
        let t = s.t(i).unwrap();
        if let Some((_, one)) = UNCOUNTABLE_PLURALS.iter().find(|(many, _)| t.lower == *many) {
            let message = format!("\u{201c}{}\u{201d} has no plural form.", match_case(one, &t.text));
            if i > 0 && s.is(i - 1, &["many", "several", "few"]) {
                let quantity = if s.is(i - 1, &["many"]) { "a lot of" } else { "some" };
                let fix = match_case(&format!("{quantity} {one}"), &s.t(i - 1).unwrap().text);
                s.hit(&UNCOUNTABLE, i - 1, i, message, &[fix]);
            } else {
                s.swap(&UNCOUNTABLE, i, one, message);
            }
            continue;
        }
        if !t.is_any(UNCOUNTABLE_NOUNS) || i == 0 {
            continue;
        }
        // "An advice for you", but not "an advice column" or "a software engineer".
        let phrase_ends = s.ends(i + 1)
            || s.is(i + 1, &["for", "from", "about", "on", "to", "that", "and", "in", "with", "regarding", "which", "because"]);
        if s.is(i - 1, &["a", "an"]) && phrase_ends {
            let article = &s.t(i - 1).unwrap().text;
            let some = match_case(&format!("some {}", t.lower), article);
            let piece = match_case(&format!("a piece of {}", t.lower), article);
            s.hit(&UNCOUNTABLE, i - 1, i, format!("\u{201c}{}\u{201d} can't follow \u{201c}a\u{201d} or \u{201c}an\u{201d}.", t.lower), &[some, piece]);
        }
        if s.is(i - 1, &["the", "this", "my", "your", "our", "his", "her", "their"]) && s.clause_start(i - 1) {
            let fix = match s.t(i + 1).map(|v| v.lower.as_str()) {
                Some("are") => "is",
                Some("were") => "was",
                Some("have") => "has",
                _ => continue,
            };
            s.swap(&UNCOUNTABLE, i + 1, fix, format!("\u{201c}{}\u{201d} takes a singular verb.", t.lower));
        }
    }
}

fn noun_number(s: &mut S) {
    for i in 0..s.content.len() {
        let (Some(t), Some(noun)) = (s.t(i), s.t(i + 1)) else { continue };
        let next_is_noun = s.t(i + 2).is_some_and(|n| s.noun(n) && !s.ctx.is_verb(&n.lower));
        if t.is_any(&["each", "every"]) && s.plural_only(noun) && !next_is_noun {
            // "Each retains its licence": the word is a verb here.
            let verb = t.is("each") && s.ctx.dict.get_word_metadata_str(&noun.lower).is_some_and(|m| m.is_verb_third_person_singular_present_form());
            if let Some(one) = s.singular_of(&noun.lower).filter(|_| !verb) {
                s.swap(&NOUN_NUMBER, i + 1, &one, format!("Use a singular noun after \u{201c}{}\u{201d}.", t.lower));
            }
        }
        // "One of my friend is"
        if t.is("one") && s.is(i + 1, &["of"]) && s.is(i + 2, &["my", "our", "your", "his", "her", "their"]) {
            if let Some(n) = s.t(i + 3).filter(|n| s.singular_only(n)) {
                if s.ends(i + 4) || s.is(i + 4, &["is", "was", "has", "who", "from", "in", "at", "told", "said", "called", "came"]) {
                    if let Some(many) = s.plural_of(&n.lower) {
                        s.swap(&NOUN_NUMBER, i + 3, &many, "Use a plural noun after \u{201c}one of\u{201d}.");
                    }
                }
            }
        }
        // "These book is" and "This books are": only when the verb confirms which number was meant.
        if t.is_any(&["these", "those"]) && s.singular_only(noun) && s.is(i + 2, &["is", "was", "has"]) {
            let one = if t.is("these") { "this" } else { "that" };
            let mut fixes = vec![match_case(&format!("{one} {}", noun.text), &t.text)];
            fixes.extend(s.plural_of(&noun.lower).map(|many| format!("{} {many}", t.text)));
            s.hit(&NOUN_NUMBER, i, i + 1, format!("\u{201c}{}\u{201d} goes with more than one thing.", t.text), &fixes);
        }
        if t.is("this") && s.plural_only(noun) && s.is(i + 2, &["are", "were", "have"]) {
            let fix = match_case(&format!("these {}", noun.text), &t.text);
            s.hit(&NOUN_NUMBER, i, i + 1, "\u{201c}This\u{201d} goes with one thing.", &[fix]);
        }
    }
}

/// People and organisations that are clearly one: "my brother work in a bank".
const ONE_PERSON: &[&str] = &[
    "brother", "sister", "mother", "father", "mom", "mum", "dad", "son", "daughter", "wife", "husband", "friend", "boss",
    "manager", "teacher", "uncle", "aunt", "cousin", "neighbour", "neighbor", "colleague", "company", "doctor",
];
/// Verbs that can't be read as a noun after the person ("my friend circle", "my company car").
const CLEAR_VERBS: &[&str] = &["go", "live", "want", "need", "know", "think", "say", "have", "do", "come", "speak", "don't", "believe"];

fn subject_verb(s: &mut S) {
    for i in 0..s.content.len() {
        if !s.is(i, &["the", "my", "our", "your", "his", "her", "their", "these", "those"]) || !s.clause_start(i) {
            continue;
        }
        let (Some(noun), Some(verb)) = (s.t(i + 1), s.t(i + 2)) else { continue };
        // A question or a "what …" clause in front changes what the verb belongs to.
        if s.is(0, &["what", "how", "who", "which", "whatever"]) {
            continue;
        }
        if s.plural_only(noun) {
            let fix = match verb.lower.as_str() {
                "is" => "are",
                "was" => "were",
                "has" => "have",
                "doesn't" => "don't",
                "isn't" => "aren't",
                "wasn't" => "weren't",
                _ => continue,
            };
            s.swap(&AGREEMENT, i + 2, fix, format!("\u{201c}{}\u{201d} is plural, so use \u{201c}{fix}\u{201d}.", noun.lower));
        } else if is_sentence_initial(s.ctx, s.content, i)
            && s.is(i, &["my", "our", "your", "his", "her", "their"])
            && noun.is_any(ONE_PERSON)
            && (verb.is_any(CLEAR_VERBS) || (verb.is("work") && s.is(i + 3, &["in", "at", "for", "as", "with", "from", "hard"])))
        {
            let fix = third_person(&verb.lower);
            s.swap(&AGREEMENT, i + 2, &fix, format!("\u{201c}{}\u{201d} is one person or thing, so use \u{201c}{fix}\u{201d}.", noun.lower));
        }
    }
}

fn there_be(s: &mut S) {
    for i in 0..s.content.len() {
        if !s.is(i, &["there"]) {
            continue;
        }
        let Some(verb) = s.t(i + 1).filter(|v| v.is_any(BE_PAST_PRESENT)) else { continue };
        let singular = verb.is_any(&["is", "was"]);
        if singular && s.is(i + 2, &["many", "several"]) && s.t(i + 3).is_some_and(|n| s.noun(n)) {
            let fix = if verb.is("is") { "are" } else { "were" };
            s.swap(&AGREEMENT, i + 1, fix, "More than one thing follows, so use the plural verb.");
        }
        if !singular && s.is(i + 2, &["a", "an"]) && s.t(i + 3).is_some_and(|n| s.singular_only(n) && !n.is_any(QUANTITIES))
            && (s.ends(i + 4) || s.is(i + 4, &["in", "with", "on", "at", "for"]))
        {
            // "There are a cat and two dogs" and "a cat, a dog" are lists.
            if s.punct(i + 4, ",") {
                continue;
            }
            let fix = if verb.is("are") { "is" } else { "was" };
            s.swap(&AGREEMENT, i + 1, fix, "One thing follows, so use the singular verb.");
        }
    }
}

const QUANTITIES: &[&str] = &[
    "lot", "number", "couple", "variety", "range", "handful", "dozen", "hundred", "thousand", "million", "billion", "bunch",
    "series", "host", "ton", "majority", "minority", "pair", "set", "total", "score", "load",
];

fn verb_form(s: &mut S) {
    for i in 0..s.content.len() {
        let t = s.t(i).unwrap();
        // "She must to go". A pronoun in front rules out "a must to see" and "the will to live".
        let modal = t.is_any(&["can", "could", "will", "would", "shall", "should", "must"]);
        if modal && i > 0 && s.is(i - 1, SUBJECTS) {
            if let (true, Some(v)) = (s.is(i + 1, &["to"]), s.t(i + 2)) {
                if s.lemma(v) {
                    let fix = format!("{} {}", t.text, v.text);
                    s.hit(&VERB_FORM, i, i + 2, format!("\u{201c}{}\u{201d} is followed by the verb without \u{201c}to\u{201d}.", t.lower), &[fix]);
                }
            } else if let Some(v) = s.t(i + 1).filter(|v| v.kind == TokKind::Word) {
                let message = format!("Use the plain verb after \u{201c}{}\u{201d}.", t.lower);
                if let Some(plain) = plain_form_of_past(&v.lower) {
                    s.swap(&VERB_FORM, i + 1, plain, message);
                } else if let Some(plain) = plain_of_third_person(s, v) {
                    s.swap(&VERB_FORM, i + 1, &plain, message);
                }
            }
        }
        // "I used to went". "Said" and "saw" are left out: both follow "to" correctly ("to said party").
        if t.is("to") {
            if let Some(plain) = s.t(i + 1).and_then(|v| plain_form_of_past(&v.lower)) {
                s.swap(&VERB_FORM, i + 1, plain, "Use the plain verb after \u{201c}to\u{201d}.");
            }
        }
        // "I seen him": nothing before the pronoun may supply "have" ("never have I seen").
        if t.is_any(SUBJECTS) && (s.clause_start(i) || s.is(i - 1, &["and"])) {
            let fix = match s.t(i + 1).map(|v| v.lower.as_str()) {
                Some("seen") => "saw",
                Some("done") => "did",
                _ => continue,
            };
            s.swap(&VERB_FORM, i + 1, fix, format!("Use \u{201c}{fix}\u{201d}, or add \u{201c}have\u{201d} or \u{201c}has\u{201d} before it."));
        }
    }
}

fn plain_of_third_person(s: &S, v: &Tok) -> Option<String> {
    if v.is_any(&["always", "sometimes", "perhaps", "besides", "is", "was"]) {
        return None;
    }
    let m = s.ctx.dict.get_word_metadata_str(&v.lower)?;
    if !m.is_verb_third_person_singular_present_form() || m.is_adverb() {
        return None;
    }
    if v.is("has") {
        return Some("have".into());
    }
    let mut guesses = vec![v.lower.strip_suffix('s')?.to_string()];
    guesses.extend(v.lower.strip_suffix("es").map(str::to_string));
    guesses.extend(v.lower.strip_suffix("ies").map(|x| format!("{x}y")));
    guesses.into_iter().find(|g| s.ctx.dict.get_word_metadata_str(g).is_some_and(|m| m.is_verb_lemma()))
}

const SUGGESTED_ACTIONS: &[&str] = &[
    "go", "leave", "meet", "visit", "take", "do", "make", "try", "use", "start", "wait", "have", "buy", "add", "keep",
    "move", "postpone", "hire", "include", "remove", "read", "change", "call", "ask",
];

fn verb_pattern(s: &mut S) {
    for i in 0..s.content.len() {
        let t = s.t(i).unwrap();
        // "look forward to meet you"
        if t.is("forward") && i > 0 && s.is(i - 1, &["look", "looking", "looks", "looked"]) && s.is(i + 1, &["to"]) {
            if let Some(v) = s.t(i + 2).filter(|v| s.lemma(v)) {
                if s.is(i + 3, &["you", "him", "her", "them", "it", "your", "our", "my", "his", "their", "the", "this"]) {
                    let ing = ing_form(&v.lower);
                    s.swap(&VERB_PATTERN, i + 2, &ing, format!("\u{201c}Look forward to\u{201d} is followed by \u{201c}{ing}\u{201d}."));
                }
            }
        }
        // "He suggested to go there"
        if t.is_any(&["suggest", "suggests", "suggested"]) && s.is(i + 1, &["to"]) && s.is(i + 2, SUGGESTED_ACTIONS)
            // "It is suggested to use" is a passive, and fine.
            && !(i > 0 && s.is(i - 1, &["is", "was", "are", "were", "be", "been", "being", "as"]))
        {
            let ing = ing_form(&s.t(i + 2).unwrap().lower);
            s.hit(&VERB_PATTERN, i + 1, i + 2, format!("\u{201c}Suggest\u{201d} is followed by \u{201c}{ing}\u{201d}."), &[ing]);
        }
        // "He made me to wait", but not "she made them to order".
        if t.is_any(&["made", "make", "makes"]) && s.is(i + 1, OBJECTS) && s.is(i + 2, &["to"]) && !s.is(i + 3, &["order", "measure"]) {
            if let Some(v) = s.t(i + 3).filter(|v| s.lemma(v)) {
                let fix = format!("{} {}", s.t(i + 1).unwrap().text, v.text);
                s.hit(&VERB_PATTERN, i + 1, i + 3, "\u{201c}Make someone\u{201d} is followed by the verb without \u{201c}to\u{201d}.", &[fix]);
            }
        }
        if i == 0 || !s.is(i - 1, SUBJECTS) || !s.clause_start(i - 1) {
            continue;
        }
        // "He told that he will come"
        if t.is("told") && s.is(i + 1, &["that"]) && s.t(i + 2).is_some_and(|n| n.is_any(SUBJECTS) || n.is_any(&["the", "my", "his", "her", "their", "our"])) {
            s.swap(&VERB_PATTERN, i, "said", "\u{201c}Tell\u{201d} needs a listener: \u{201c}told me that\u{201d}. Without one, use \u{201c}said that\u{201d}.");
        }
        // "He said me that he is busy"
        if t.is("said") && s.is(i + 1, OBJECTS) && s.is(i + 2, &["that", "to", "about"]) {
            s.swap(&VERB_PATTERN, i, "told", "Use \u{201c}told\u{201d} when the listener follows directly.");
        }
    }
}

fn small_words(s: &mut S) {
    for i in 1..s.content.len() {
        if s.is(i, &["than"]) {
            let rank = s.is(i - 1, &["senior", "junior", "superior", "inferior"]) && !(i > 1 && s.is(i - 2, &["more", "less"]));
            let preference = i > 1
                && s.is(i - 2, &["prefer", "prefers", "preferred"])
                && s.t(i - 1).is_some_and(|n| s.noun(n) && !n.is_any(&["more", "less", "other", "rather", "better"]));
            if rank || preference {
                s.swap(&THAN_TO, i, "to", format!("Use \u{201c}to\u{201d} after \u{201c}{}\u{201d}.", if rank { &s.t(i - 1).unwrap().lower } else { "prefer" }));
            }
        }
        if s.is(i, &["to"])
            && s.is(i + 1, &["home"])
            && s.is(i - 1, &["go", "goes", "going", "went", "gone", "come", "comes", "coming", "came", "return", "returned", "returning"])
            && (s.ends(i + 2) || s.is(i + 2, &["now", "at", "after", "before", "by", "early", "late", "and", "today", "tomorrow", "tonight", "from", "because", "soon"]))
        {
            let home = s.t(i + 1).unwrap().text.clone();
            s.hit(&EXTRA_WORD, i, i + 1, "\u{201c}Home\u{201d} doesn't need \u{201c}to\u{201d} here.", &[home]);
        }
        if s.is(i, &["by"]) && s.is(i + 1, &["walk"]) && (s.ends(i + 2) || s.is(i + 2, &["to", "from", "and", "because"])) {
            s.hit(&EXTRA_WORD, i, i + 1, "The expression is \u{201c}on foot\u{201d}.", &["on foot".to_string()]);
        }
    }
    // "Although it was raining, but we went out": the first comma must be the one before "but".
    if s.is(0, &["although", "though"]) {
        if let Some(c) = (1..s.content.len()).find(|&i| s.punct(i, ",")) {
            if s.is(c + 1, &["but"]) {
                let first = &s.t(0).unwrap().text;
                s.hit(&EXTRA_WORD, c, c + 1, format!("\u{201c}{first}\u{201d} already shows the contrast, so \u{201c}but\u{201d} isn't needed."), &[",".to_string()]);
            }
        }
    }
}

fn pronouns(s: &mut S) {
    for (a, b) in find_seq(s.ctx, s.content, &["between", "you", "and", "i"]) {
        // "Between you and I think…" is not this expression.
        if s.ends(b + 1) {
            s.hit(&PRONOUN, a + 1, b, "Use \u{201c}me\u{201d} after \u{201c}between\u{201d}.", &["you and me".to_string()]);
        }
    }
    if s.is(0, &["i", "me"]) && s.is(1, &["and"]) && s.is(2, &["my"]) {
        if let (Some(noun), Some(verb)) = (s.t(3), s.t(4)) {
            if s.noun(noun) && verb.kind == TokKind::Word && s.ctx.is_verb(&verb.lower) && !s.noun(verb) {
                s.hit(&PRONOUN, 0, 3, "Put yourself last, and use \u{201c}I\u{201d} for the subject.", &[format!("My {} and I", noun.text)]);
            }
        }
    }
}

fn questions(s: &mut S) {
    let n = s.content.len();
    if n < 3 {
        return;
    }
    let last = n - 1;
    let simple = !(1..last).any(|i| s.punct(i, ",;:"));
    let wh = s.is(0, &["what", "where", "why", "how", "who"]);
    // "What you are doing?"
    if wh && simple && s.punct(last, "?") && s.is(1, &["you", "he", "she", "they", "we", "it"]) {
        let be = s.is(2, BE_PAST_PRESENT);
        let helper = s.is(0, &["why"]) && s.is(2, &["did", "do", "does", "have", "has", "can", "will"]);
        // A second verb means the "what" clause is itself the subject: "What you are saying is…?"
        let later_verb = (3..last).any(|i| s.is(i, &["is", "was", "are", "were", "matters", "has", "does"]));
        if (be || helper) && !later_verb {
            let (w, subject, verb) = (s.t(0).unwrap(), s.t(1).unwrap(), s.t(2).unwrap());
            let fix = format!("{} {} {}", w.text, verb.lower, subject.text);
            s.hit(&QUESTION, 0, 2, "In a question, the verb comes before the subject.", &[fix]);
        }
    }
    // "Can you tell me where is the station?"
    for i in 1..n {
        if s.is(i, &["where", "when", "how"])
            && s.is(i - 1, &["me", "know", "us"])
            && s.is(i + 1, BE_PAST_PRESENT)
            && s.is(i + 2, &["the", "my", "your", "our", "his", "her", "their"])
            && s.t(i + 3).is_some_and(|t| s.noun(t))
            && s.punct(i + 4, ".?")
        {
            let (verb, article, noun) = (s.t(i + 1).unwrap(), s.t(i + 2).unwrap(), s.t(i + 3).unwrap());
            let fix = format!("{} {} {}", article.text, noun.text, verb.text);
            s.hit(&QUESTION, i + 1, i + 3, "Inside another sentence, the verb comes after the subject.", &[fix]);
        }
    }
    // "How are you."
    if wh && simple && n <= 12 && s.punct(last, ".")
        && s.is(1, &["are", "is", "do", "does", "did", "can", "could", "will", "would", "have", "has", "was", "were"])
        && s.is(2, &["you", "he", "she", "they", "we", "it", "i", "your", "the"])
    {
        s.hit(&QUESTION, last, last, "This is a question, so end it with a question mark.", &["?".to_string()]);
    }
}

fn confused_words(s: &mut S) {
    if s.is(0, &["your"]) && s.is(1, &["welcome"]) && (s.ends(2) || s.is(2, &["to"])) {
        s.swap(&CONFUSED, 0, "you're", "Use \u{201c}you're\u{201d}, short for \u{201c}you are\u{201d}.");
    }
    if s.is(0, &["lets"]) && s.is(1, &["go", "meet", "start", "see", "get", "talk", "discuss", "begin", "try", "make", "do", "not", "hope", "say", "take", "keep"]) {
        s.swap(&CONFUSED, 0, "let's", "Use \u{201c}let's\u{201d}, short for \u{201c}let us\u{201d}.");
    }
    for i in 0..s.content.len() {
        if s.is(i, &["who's"]) && s.t(i + 1).is_some_and(|n| s.noun(n) && !n.lower.ends_with("ing"))
            && s.is(i + 2, BE_PAST_PRESENT) && s.is(i + 3, &["this", "that", "it", "these", "those"])
        {
            s.swap(&CONFUSED, i, "whose", "\u{201c}Whose\u{201d} shows who something belongs to. \u{201c}Who's\u{201d} means \u{201c}who is\u{201d}.");
        }
        if i > 0 && s.is(i - 1, &["the", "an"]) && s.is(i, &["affect"]) && s.is(i + 1, &["of", "on"]) {
            s.swap(&CONFUSED, i, "effect", "The noun is \u{201c}effect\u{201d}. \u{201c}Affect\u{201d} is the verb.");
        }
        if i > 0 && s.is(i - 1, SUBJECTS) && s.is(i, &["excepted"]) && s.is(i + 1, &["the", "his", "her", "my", "your", "our", "their"])
            && s.is(i + 2, &["offer", "invitation", "job", "proposal", "gift", "apology", "request", "position"])
        {
            s.swap(&CONFUSED, i, "accepted", "\u{201c}Accept\u{201d} means to say yes. \u{201c}Except\u{201d} means to leave out.");
        }
    }
}

/// Only names that are never ordinary words: "march", "may", "august", "sun" and "sat" are not here.
const DAYS_AND_MONTHS: &[&str] = &[
    "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "mondays", "tuesdays", "wednesdays",
    "thursdays", "fridays", "saturdays", "sundays", "january", "february", "april", "june", "july", "september", "october",
    "november", "december",
];

fn days_and_months(s: &mut S) {
    for i in 0..s.content.len() {
        let t = s.t(i).unwrap();
        if t.text == t.lower && DAYS_AND_MONTHS.contains(&t.text.as_str()) {
            let mut letters = t.text.chars();
            let fix = letters.next().map(|c| c.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default();
            s.hit(&CAPITAL_DAY, i, i, format!("Write \u{201c}{fix}\u{201d} with a capital letter."), &[fix]);
        }
    }
}
