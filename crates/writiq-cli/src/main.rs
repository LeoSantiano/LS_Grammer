//! `writiq` — command-line access to the Writiq engine.
//!
//! ```text
//! writiq check [--variety en-IN] [--audience global] [--strictness thorough] [--json] <file|->
//! writiq insights <file|->
//! writiq rules
//! ```

use std::io::Read;
use writiq_engine::{insights, Audience, Config, Engine, Strictness, Variety};

fn read_input(path: Option<&String>) -> String {
    match path.map(String::as_str) {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).expect("read stdin");
            s
        }
        Some(p) => std::fs::read_to_string(p).unwrap_or_else(|e| {
            eprintln!("writiq: cannot read {p}: {e}");
            std::process::exit(2)
        }),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        eprintln!("usage: writiq <check|insights|rules> [options] [file]");
        std::process::exit(2);
    };
    let mut cfg = Config::default();
    let mut json = false;
    let mut file: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--variety" => {
                i += 1;
                cfg.variety = Variety::from_code(&args[i]).expect("unknown variety");
            }
            "--audience" => {
                i += 1;
                cfg.audience = if args[i] == "global" { Audience::Global } else { Audience::Local };
            }
            "--strictness" => {
                i += 1;
                cfg.strictness = match args[i].as_str() {
                    "relaxed" => Strictness::Relaxed,
                    "thorough" => Strictness::Thorough,
                    _ => Strictness::Balanced,
                };
            }
            "--markdown" => cfg.markup = writiq_engine::Markup::Markdown,
            "--json" => json = true,
            other => file = Some(other.to_string()),
        }
        i += 1;
    }
    match cmd.as_str() {
        "check" => {
            let text = read_input(file.as_ref());
            let mut engine = Engine::new(cfg);
            let result = engine.check(&text);
            if json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
                return;
            }
            let utf16: Vec<u16> = text.encode_utf16().collect();
            for issue in &result.issues {
                let line = String::from_utf16_lossy(&utf16[..issue.start]).matches('\n').count() + 1;
                let reps = if issue.replacements.is_empty() {
                    String::new()
                } else {
                    format!(" → {}", issue.replacements.iter().map(|r| format!("\u{201c}{r}\u{201d}")).collect::<Vec<_>>().join(", "))
                };
                println!(
                    "{line}: [{:?}/{}] \u{201c}{}\u{201d}{reps}\n    {} ({})",
                    issue.category, issue.title, issue.original, issue.message, issue.rule
                );
            }
            eprintln!("{} issue(s) in {} µs", result.issues.len(), result.elapsed_micros);
            if !result.issues.is_empty() {
                std::process::exit(1);
            }
        }
        "insights" => {
            let text = read_input(file.as_ref());
            println!("{}", serde_json::to_string_pretty(&insights::analyze(&text)).unwrap());
        }
        "bench" => {
            let text = read_input(file.as_ref());
            let t0 = std::time::Instant::now();
            let mut engine = Engine::new(cfg);
            let init = t0.elapsed();
            let mut times = Vec::new();
            for _ in 0..10 {
                let t = std::time::Instant::now();
                let r = engine.check(&text);
                times.push((t.elapsed(), r.issues.len()));
            }
            // edit one char each time to defeat caches
            let mut edited = Vec::new();
            for k in 0..10 {
                let t = std::time::Instant::now();
                let r = engine.check(&format!("{text} extra{k}"));
                edited.push((t.elapsed(), r.issues.len()));
            }
            println!("words: {}", text.split_whitespace().count());
            println!("engine init: {init:?}");
            println!("first check: {:?} ({} issues)", times[0].0, times[0].1);
            println!("warm checks: {:?}", times[1..].iter().map(|t| t.0).collect::<Vec<_>>());
            println!("edited checks: {:?}", edited.iter().map(|t| t.0).collect::<Vec<_>>());
        }
        "audit" => {
            // Run over a corpus of well-edited text and report which rules fire (false-positive audit).
            let files: Vec<&String> = args[1..].iter().filter(|a| !a.starts_with("--")).collect();
            let mut per_rule: std::collections::BTreeMap<String, Vec<String>> = Default::default();
            let mut total_words = 0usize;
            let mut total = 0usize;
            for f in files {
                let mut text = std::fs::read_to_string(f).expect("read");
                let limit: usize = std::env::var("WRITIQ_AUDIT_WORDS").ok().and_then(|v| v.parse().ok()).unwrap_or(6000);
                let words: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
                if words.len() > limit {
                    text = words[..limit].concat();
                }
                let mut c = cfg.clone();
                if f.ends_with(".md") {
                    c.markup = writiq_engine::Markup::Markdown;
                }
                let mut engine = Engine::new(c);
                let r = engine.check(&text);
                total_words += text.split_whitespace().count();
                total += r.issues.len();
                let u16s: Vec<u16> = text.encode_utf16().collect();
                for i in &r.issues {
                    let a = i.start.saturating_sub(40);
                    let b = (i.end + 40).min(u16s.len());
                    let ctx = String::from_utf16_lossy(&u16s[a..b]).replace('\n', " ");
                    per_rule.entry(i.rule.clone()).or_default().push(format!("{} → {:?} | …{}…", i.original, i.replacements.first(), ctx));
                }
            }
            println!("words {total_words}, issues {total}, per 1000 words {:.2}", total as f64 * 1000.0 / total_words.max(1) as f64);
            let mut rows: Vec<_> = per_rule.into_iter().collect();
            rows.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
            for (rule, samples) in rows {
                println!("\n{rule}: {}", samples.len());
                for s in samples.iter().take(std::env::var("WRITIQ_AUDIT_SAMPLES").ok().and_then(|v| v.parse().ok()).unwrap_or(4)) {
                    println!("    {s}");
                }
            }
        }
        "rules" => {
            let engine = Engine::new(cfg);
            for r in engine.rules() {
                println!("{}\t{:?}\t{}\t{}", r.id, r.category, if r.enabled_by_default { "on" } else { "off" }, r.title);
            }
        }
        _ => {
            eprintln!("unknown command {cmd}");
            std::process::exit(2);
        }
    }
}
