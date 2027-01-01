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
    // Number, agreement and verb form (Writiq grammar rules)
    ("Please send me the informations.", "informations", "information"),
    ("He gave me many advices.", "many advices", "a lot of advice"),
    ("We bought new furnitures.", "furnitures", "furniture"),
    ("I need an advice.", "an advice", "some advice"),
    ("The news are good.", "are", "is"),
    ("Each students must register.", "students", "student"),
    ("Every employees should come.", "employees", "employee"),
    ("One of my friend is coming.", "friend", "friends"),
    ("These book is mine.", "These book", "This book"),
    ("This books are mine.", "This books", "These books"),
    ("The boys is playing.", "is", "are"),
    ("The results was good.", "was", "were"),
    ("My brother work in a bank.", "work", "works"),
    ("There is many people.", "is", "are"),
    ("There are a problem.", "are", "is"),
    ("She must to go.", "must to go", "must go"),
    ("You should to call him.", "should to call", "should call"),
    ("He can speaks English.", "speaks", "speak"),
    ("She will went home.", "went", "go"),
    ("I used to went there.", "went", "go"),
    ("I want to went home.", "went", "go"),
    ("I seen him yesterday.", "seen", "saw"),
    ("He done his work.", "done", "did"),
    ("He made me to wait.", "me to wait", "me wait"),
    ("I look forward to meet you.", "meet", "meeting"),
    ("He suggested to go there.", "to go", "going"),
    ("He told that he will come.", "told", "said"),
    ("He said me that he is busy.", "said", "told"),
    ("He is senior than me.", "than", "to"),
    ("I prefer tea than coffee.", "than", "to"),
    ("I am going to home.", "to home", "home"),
    ("I came by walk.", "by walk", "on foot"),
    ("Although it was raining, but we went out.", ", but", ","),
    ("Between you and I, it is fine.", "you and I", "you and me"),
    ("I and my friend went there.", "I and my friend", "My friend and I"),
    ("Me and my friend are coming.", "Me and my friend", "My friend and I"),
    ("He is more better than me.", "more better", "better"),
    // Questions
    ("What you are doing?", "What you are", "What are you"),
    ("Where you are going?", "Where you are", "Where are you"),
    ("Why you did not come?", "Why you did", "Why did you"),
    ("Can you tell me where is the station?", "is the station", "the station is"),
    ("How are you.", ".", "?"),
    // Confusables
    ("Your welcome.", "Your", "You're"),
    ("Who's book is this?", "Who's", "Whose"),
    ("The affect of rain is bad.", "affect", "effect"),
    ("He excepted the offer.", "excepted", "accepted"),
    ("Lets go home.", "Lets", "Let's"),
    ("I went to delhi yesterday.", "delhi", "Delhi"),
    ("See you on monday.", "monday", "Monday"),
    // Wordiness and redundancy (Balanced)
    ("Due to the fact that it rained, we stayed in.", "Due to the fact that", "Because"),
    ("We returned back home.", "returned back", "returned"),
    ("We will meet in the near future.", "in the near future", "soon"),
];

/// Fix all applies the first correction everywhere. After it, nothing should be left to correct:
/// a fix that creates a new mistake is worse than no fix.
#[test]
fn fixed_text_stays_fixed() {
    let mut e = engine(Variety::American, Audience::Local);
    let mut failures = Vec::new();
    for (text, _, _) in MUST_CATCH {
        let fix = |text: &str, e: &mut Engine| {
            let mut units: Vec<u16> = text.encode_utf16().collect();
            for i in e.check(text).issues.iter().rev().filter(|i| i.category == writiq_engine::Category::Correctness) {
                if let Some(r) = i.replacements.first() {
                    units.splice(i.start..i.end, r.encode_utf16());
                }
            }
            String::from_utf16(&units).unwrap()
        };
        let once = fix(text, &mut e);
        let twice = fix(&once, &mut e);
        if once != twice {
            failures.push(format!("{text:?} → {once:?} → {twice:?}"));
        }
    }
    assert!(failures.is_empty(), "not stable:\n{}", failures.join("\n"));
}

/// Fixes that would change the writer's meaning. They must never be offered first, because Fix all
/// applies the first one.
#[test]
fn never_leads_with_a_harmful_fix() {
    let mut e = engine(Variety::Indian, Audience::Local);
    for (text, bad) in [
        ("The informations is wrong.", "deformations"),
        ("He gave me many advices.", "adv ices"),
        ("We bought new furnitures.", "furniture's"),
        ("I live in delhi.", "deli"),
        ("Where you are going matters.", "Were"),
        ("I want be a doctor.", "won't be"),
        ("Please send it today..", "..."),
    ] {
        for i in e.check(text).issues {
            assert_ne!(i.replacements.first().map(String::as_str), Some(bad), "{text:?}");
        }
    }
}

/// Correct sentences that sit right next to the patterns the grammar rules look for.
#[test]
fn grammar_rules_leave_lookalikes_alone() {
    let mut e = engine(Variety::American, Audience::Local);
    let mut failures = Vec::new();
    for text in LOOKALIKES {
        let hits: Vec<_> = e.check(text).issues.into_iter().filter(|i| i.rule.starts_with("writiq.")).map(|i| (i.original, i.rule)).collect();
        if !hits.is_empty() {
            failures.push(format!("{text:?}: {hits:?}"));
        }
    }
    assert!(failures.is_empty(), "false alarms:\n{}", failures.join("\n"));
}

const LOOKALIKES: &[&str] = &[
    "Ask at an information desk.",
    "She writes an advice column.",
    "He is a software engineer with a hardware background.",
    "The pieces of information are stored here.",
    "The news is good and the series is long.",
    "The United States is large.",
    "The Simpsons is a television series.",
    "The physics is simple.",
    "The ethics is clear to me.",
    "Each of the students must register.",
    "Every two weeks we meet.",
    "Every sports event was cancelled.",
    "They know each others work.",
    "One of my family members is here.",
    "One of my favourite songs is playing.",
    "One of our staff is away.",
    "These days are long.",
    "These sheep are mine.",
    "This means we are late.",
    "This is mine.",
    "The list of names is long.",
    "The boy with the dogs is here.",
    "What the boys is to him, I do not know.",
    "I suggest that my brother work in a bank.",
    "My brother and sister work in a bank.",
    "My work is done.",
    "My company needs help.",
    "There is a lot of people outside.",
    "There are a few problems.",
    "There are a number of reasons.",
    "There are a great many reasons.",
    "This film is a must to see.",
    "He has the will to live.",
    "The might to rule is theirs.",
    "He can always help.",
    "It may sometimes rain.",
    "I have seen him, and he has done his work.",
    "Never have I seen such a thing.",
    "Had he done his work, he would have passed.",
    "Is he done with it?",
    "It was the best film I had ever seen.",
    "He was made to wait.",
    "She made them to order.",
    "I look forward to work.",
    "We look forward to support from the team.",
    "I look forward to your visit.",
    "He suggested to them a new plan.",
    "I was told that he left.",
    "We were told that the office is closed.",
    "He is more senior than me.",
    "I prefer walking rather than driving.",
    "I prefer to walk.",
    "We are going to home base.",
    "The links go to home pages.",
    "Although small, it is strong, but it is slow.",
    "Although he tried, nothing but luck helped.",
    "Just between you and me, it is fine.",
    "What you are doing is wrong.",
    "What you are saying is that we lost?",
    "Where you are going matters.",
    "When you are ready, can you call me?",
    "What if you are late?",
    "Can you tell me where the station is?",
    "I know where he is.",
    "How are you?",
    "How you do it is up to you.",
    "What a lovely day.",
    "What he said was true.",
    "Your welcome speech was good.",
    "Who's going to the market?",
    "Who's there?",
    "These changes affect the whole team.",
    "Everyone excepted from the rule may leave.",
    "This setting lets users go home.",
    "You may march in April.",
    "He said to me that he is busy.",
    "The teacher said his name.",
    "My father said them slowly.",
    "The lights are on and the doors are shut.",
    "I know that the results were good.",
    "My parents have three cars.",
    "The staff are friendly.",
    "The police are here.",
    "The stairs were steep.",
    "The data is clear.",
    "The media is biased.",
    "The headquarters is in Pune.",
    "The sales team was happy.",
    "The sports club has a pool.",
    "The goods were sent.",
    "The boys' is the red one.",
    "It is suggested to use the newer version.",
    "Each retains its original licence.",
    "There are a cat and two dogs.",
    "There are a best and a worst case.",
    "One of my own is here.",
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

/// Spelling slips and the word *Fix all* must put in their place: the likeliest word, not merely
/// the closest one ("comming" is "coming", whatever else is one letter away).
const BEST_SPELLING: &[(&str, &str, &str)] = &[
    ("She is comming home.", "comming", "coming"),
    ("I am writting a letter.", "writting", "writing"),
    ("We were studing all night.", "studing", "studying"),
    ("They are hirring new staff.", "hirring", "hiring"),
    ("I woud like some tea.", "woud", "would"),
    ("You shud call her.", "shud", "should"),
    ("I think thay are late.", "thay", "they"),
    ("The book wich you lent me is good.", "wich", "which"),
    ("I put it over ther.", "ther", "there"),
    ("Two docters came to see him.", "docters", "doctors"),
    ("We need to creat a plan.", "creat", "create"),
    ("He is intrested in music.", "intrested", "interested"),
    ("The problem does not exsit.", "exsit", "exist"),
    ("It is importand to rest.", "importand", "important"),
    ("She has allready left.", "allready", "already"),
    ("Both familes are here.", "familes", "families"),
    ("We went togather.", "togather", "together"),
    ("I saw ypu there.", "ypu", "you"),
    ("This palce is nice.", "palce", "place"),
    ("I read todays paper.", "todays", "today's"),
    ("The temparture is high.", "temparture", "temperature"),
    ("I will definately go.", "definately", "definitely"),
    ("He has a good postion.", "postion", "position"),
    ("I work with him allday.", "allday", "all day"),
    ("I dont like it.", "dont", "don't"),
    ("He wasent at home.", "wasent", "wasn't"),
    ("The yong man smiled.", "yong", "young"),
    ("I flew to delhi yesterday.", "delhi", "Delhi"),
    ("We dealed with it.", "dealed", "dealt"),
    ("Cars cause many pollutions.", "pollutions", "pollution"),
];

#[test]
fn spelling_leads_with_the_likeliest_word() {
    let mut e = engine(Variety::American, Audience::Local);
    let mut failures = Vec::new();
    for (text, flagged, best) in BEST_SPELLING {
        let r = e.check(text);
        let got = r.issues.iter().find(|i| i.original == *flagged).and_then(|i| i.replacements.first().cloned());
        if got.as_deref() != Some(*best) {
            failures.push(format!("{flagged:?}: wanted {best:?} first, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn spelling_never_suggests_a_swear_word() {
    let mut e = engine(Variety::American, Audience::Local);
    for text in ["She is comming home.", "Turn on the lihgt and shif the box.", "The fuk is here."] {
        for i in e.check(text).issues {
            assert!(i.replacements.iter().all(|r| !["cumming", "shit", "fuck"].contains(&r.to_lowercase().as_str())), "{i:?}");
        }
    }
}
