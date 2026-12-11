//! Regression corpus: real-world mistakes Writiq must catch (with the right fix), and correct
//! sentences it must leave alone. Each case documents a decision about precision vs. recall.

use writiq_engine::{Audience, Config, Engine, Strictness, Variety};

fn engine(variety: Variety, audience: Audience) -> Engine {
    Engine::new(Config { variety, audience, strictness: Strictness::Balanced, ..Config::default() })
}

/// (text, flagged text, a replacement that must be offered)
const MUST_CATCH: &[(&str, &str, &str)] = &[
    // Spelling and typos
    ("I recieved your message.", "recieved", "received"),
    ("This is definately the best option.", "definately", "definitely"),
    ("Teh report is ready.", "Teh", "The"),
    ("We need to make a seperate plan.", "seperate", "separate"),
    // Confusables
    ("Their going to be late.", "Their", "They're"),
    ("Thank you for you're quick reply.", "you're", "your"),
    ("I could of done better.", "could of", "could have"),
    ("It was to late to call.", "to", "too"),
    ("Its a nice day.", "Its", "It's"),
    ("The data shows that their is a trend.", "their", "there"),
    // Articles
    ("This is a example.", "a", "an"),
    ("She is an university student.", "an", "a"),
    // Verb forms and agreement
    ("He buyed a new phone.", "buyed", "bought"),
    ("She didnt came yesterday.", "came", "come"),
    ("I am looking forward to hear from you.", "hear", "hearing"),
    // Learner-English constructions (Writiq rules)
    ("He is knowing the answer.", "is knowing", "knows"),
    ("I am having two brothers.", "am having", "have"),
    ("I am having 5 years of experience in Java.", "am having", "have"),
    ("They were not understanding the problem.", "were not understanding", "did not understand"),
    ("She suggested me to apply for the job.", "suggested me to apply", "suggested that I apply"),
    ("Can you explain me the process?", "explain me", "explain to me"),
    ("We must cope up with the pressure.", "cope up with", "cope with"),
    ("We reached to Mumbai at night.", "reached to", "reached"),
    ("He mentioned about the delay.", "mentioned about", "mentioned"),
    ("Let us discuss about the plan.", "discuss about", "discuss"),
    ("Myself Priya from Pune.", "Myself", "I am"),
    ("Me and him went to the market.", "Me and him", "He and I"),
    ("Despite of the rain, we went out.", "Despite of", "Despite"),
    // Wordiness and redundancy (Balanced)
    ("Due to the fact that it rained, we stayed in.", "Due to the fact that", "Because"),
    ("We returned back home.", "returned back", "returned"),
    ("We will meet in the near future.", "in the near future", "soon"),
];

/// Correct or legitimately varied sentences that must produce no advice at all.
const MUST_ACCEPT: &[(&str, Variety)] = &[
    ("Priya and Venkataraman will join the call on Monday.", Variety::American),
    ("Oluwaseun sent the report to Nguyen yesterday.", Variety::American),
    ("She is having lunch with her team.", Variety::American),
    ("He is having a meeting with the client.", Variety::American),
    ("Her colleagues are very understanding.", Variety::British),
    ("The colour of the theatre was lovely.", Variety::British),
    ("We need 2 lakh rupees for the project.", Variety::Indian),
    ("Please do the needful.", Variety::Indian),
    ("The meeting was preponed to Monday.", Variety::Indian),
    ("Kal milte hain, bahut kaam hai.", Variety::American),
    ("It can take a while to finish.", Variety::American),
    ("The data type of a variable is fixed.", Variety::American),
    ("Explain your reasoning to me.", Variety::American),
    ("We reached the airport at noon.", Variety::American),
    ("They discussed the budget in detail.", Variety::American),
    ("The kubelet restarts failed containers, and the kubelet reports status. Each kubelet runs on a node.", Variety::American),
    ("The NASA team uses JavaScript and parseInt in the WebView.", Variety::American),
    ("I suggested that she apply for the role.", Variety::American),
    ("He advised me to apply early.", Variety::American),
    ("Depending on the weather, we may go out.", Variety::American),
    ("Kal milte hain, if that works for you.", Variety::American),
    ("Thank you, you're very kind. I know you're busy, so take your time.", Variety::American),
    ("Thank you for your help.\n\nWarm regards,\nRohan", Variety::American),
    ("See you soon.\nThanks,\nAnanya Krishnamurthy", Variety::American),
];

#[test]
fn catches_real_mistakes() {
    let mut e = engine(Variety::American, Audience::Local);
    let mut failures = Vec::new();
    for (text, flagged, fix) in MUST_CATCH {
        let r = e.check(text);
        let hit = r.issues.iter().find(|i| i.original == *flagged);
        match hit {
            Some(i) if i.replacements.iter().any(|r| r == fix) => {}
            Some(i) => failures.push(format!("{text:?}: flagged {flagged:?} but offered {:?}, expected {fix:?}", i.replacements)),
            None => failures.push(format!(
                "{text:?}: expected {flagged:?} to be flagged; got {:?}",
                r.issues.iter().map(|i| (&i.original, &i.rule)).collect::<Vec<_>>()
            )),
        }
    }
    let caught = MUST_CATCH.len() - failures.len();
    eprintln!("recall on regression corpus: {caught}/{}", MUST_CATCH.len());
    assert!(failures.is_empty(), "missed:\n{}", failures.join("\n"));
}

#[test]
fn leaves_correct_text_alone() {
    let mut failures = Vec::new();
    for (text, variety) in MUST_ACCEPT {
        let mut e = engine(*variety, Audience::Local);
        let r = e.check(text);
        if !r.issues.is_empty() {
            failures.push(format!(
                "{text:?} ({variety:?}): {:?}",
                r.issues.iter().map(|i| (&i.original, &i.rule, &i.replacements)).collect::<Vec<_>>()
            ));
        }
    }
    assert!(failures.is_empty(), "false alarms:\n{}", failures.join("\n"));
}

#[test]
fn global_audience_notes_regional_usage() {
    let mut e = engine(Variety::Indian, Audience::Global);
    let r = e.check("Please do the needful and send 2 lakh rupees. The meeting was preponed.");
    let rules: Vec<&str> = r.issues.iter().map(|i| i.original.as_str()).collect();
    assert!(rules.contains(&"do the needful"), "{rules:?}");
    assert!(rules.contains(&"2 lakh"), "{rules:?}");
    assert!(rules.contains(&"preponed"), "{rules:?}");
    let lakh = r.issues.iter().find(|i| i.original == "2 lakh").unwrap();
    assert_eq!(lakh.replacements[0], "200,000");
    assert!(r.issues.iter().all(|i| i.category == writiq_engine::Category::Audience));
}

#[test]
fn offsets_are_utf16() {
    let mut e = engine(Variety::American, Audience::Local);
    let text = "😀 I recieved it.";
    let r = e.check(text);
    let i = r.issues.iter().find(|i| i.original == "recieved").expect("flagged");
    let utf16: Vec<u16> = text.encode_utf16().collect();
    assert_eq!(String::from_utf16(&utf16[i.start..i.end]).unwrap(), "recieved");
}

#[test]
fn personal_words_are_respected() {
    let mut e = Engine::new(Config { personal_words: vec!["Writiq".into(), "zorbly".into()], ..Config::default() });
    let r = e.check("I love zorbly features.");
    assert!(r.issues.is_empty(), "{:?}", r.issues);
}

#[test]
fn variety_hint_offered() {
    let mut e = engine(Variety::American, Audience::Local);
    let r = e.check("The colour of the theatre in our neighbourhood is grey. We travelled there.");
    assert_eq!(r.variety_hint, Some(Variety::British));
}

#[test]
fn markdown_code_is_ignored() {
    let mut e = Engine::new(Config { markup: writiq_engine::Markup::Markdown, ..Config::default() });
    let r = e.check("Run `recieve_msg()` now.\n\n```\nlet teh = 1;\n\nfn recieve() {}\n```\n");
    assert!(r.issues.is_empty(), "{:?}", r.issues);
}
