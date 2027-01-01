# Quality

How Writiq's quality is defined, measured and protected. Every number here can be reproduced
with the commands shown. Nothing on this page compares Writiq with other products: no such
comparison has been run, so none is claimed.

## What "good" means for Writiq

1. **Few false alarms.** A checker that cries wolf is switched off. When a rule is unsure, it
   stays quiet. This is the first thing measured on every change.
2. **The mistakes people actually make are caught,** with a fix that is right, not just a flag.
3. **The writer's text is never damaged.** Underlines land on the right characters in every
   script; applying a fix changes exactly that span; AI rewrites are compared with the original
   before they can be applied.
4. **It keeps up with typing** on ordinary hardware.

## Regression corpus

`crates/writiq-engine/tests/corpus.rs` holds two lists that every change must pass:

- **Must catch:** 80 sentences with a real mistake and the fix Writiq must offer (for example
  "I am knowing Python" → "know", "suggested me to apply" → "suggested that I apply", "you're
  quick reply" → "your").
- **Must accept:** 24 correct sentences that a naive checker would flag: names from many
  cultures, British spellings under British English, "do the needful" and "preponed" under Indian
  English, romanised Hindi, stative verbs used correctly ("She is having lunch"), technical
  vocabulary, sign-offs followed by names.
- **Look-alikes:** 96 correct sentences that sit next to the patterns the grammar rules search for
  ("These days are long", "I suggest that my brother work in a bank", "It is suggested to use…").

Two more tests protect *Fix all*, which applies the first fix everywhere: fixing every must-catch
sentence and checking again must change nothing more, and fixes known to change the meaning
("informations" → "deformations", "delhi" → "deli") must never come first.

Current result: **80 of 80 caught, 0 of 24 and 0 of 96 flagged.** These sentences were written alongside the
rules, so they show that known cases keep working. They are not an independent measure of
real-world accuracy.

```sh
cargo test --release -p writiq-engine --test corpus -- --nocapture
```

Other engine tests cover UTF-16 offsets after emoji, Markdown code being ignored, the personal
dictionary, audience notes, the variety hint, the fact lock, word diffs and the JSON API
(28 unit tests and 12 integration tests).

## False-alarm audit

`writiq audit` checks well-edited published text and lists every suggestion by rule, so each
false alarm can be read in context and the responsible rule fixed or tightened.

The audit set is 15 public documents: chapters of *The Rust Programming Language*, MDN Web Docs
pages, Kubernetes documentation and *The Adventures of Sherlock Holmes* (Project Gutenberg),
up to 6,000 words each, checked as American English at the default level.

| | |
| --- | --- |
| Words checked | 28,223 |
| Suggestions | 195 |
| Suggestions per 1,000 words | 6.9 |

Most of the 195 are spelling notes on code identifiers and rare proper nouns in technical text,
and British spellings in the Holmes text (correct behaviour under American English). Some are
genuine. The audit is a tool for reading, not a score: a rule that produces a false alarm here
gets fixed, and the rate is tracked so that it only goes down. It went from 7.09 to 6.91 during
the latest round of rule work.

```sh
cargo run --release -p writiq-cli -- audit path/to/*.md path/to/*.txt
```

The grammar rules added in 0.2.5 had their own audit on 1 January 2027: 226,033 words of prose from
the READMEs and API documentation of this project's Rust and JavaScript dependencies. They raised 8
notes, 4 of them false alarms of two kinds ("it is suggested to use", "each retains"). After both
were fixed, 4 notes remained, all real mistakes in the published text. That text is technical;
learner text is measured below. The 15-document set above was not rerun.

## Text by real learners

Measured on 1 January 2027 with [JFLEG](https://github.com/keisks/jfleg): sentences by learners of
English, each corrected by four people. Every correctness suggestion is applied on its own; it
*helps* if the sentence ends up fewer words away from one of the four corrections, and *hurts* if
it ends up further from all of them. The ranking of spelling corrections was tuned on the 754
development sentences. The 747 test sentences were used only to measure.

| Test sentences (not tuned on) | Before | After |
| --- | --- | --- |
| First suggestions that help | 431 | 502 |
| That change nothing either way | 161 | 111 |
| That hurt | 36 | 15 |
| Word edits still needed after *Fix all* (1,676 before it) | 1,341 | 1,257 |

*Fix all* therefore closes about a quarter of the distance to a human correction; the rest is
mostly articles, prepositions, tense and wording. The corpus is licensed for non-commercial use, so it is not in this
repository and no test sentence comes from it.

```sh
python3 scripts/learner-eval.py path/to/jfleg/dev target/release/writiq rules
```

On 88,534 words of Rust package READMEs the same change lowered suggestions from 1,469 to 1,414.

## Speed

Measured with `writiq bench` on the development container (Intel Xeon at 2.3 GHz, 4 virtual
cores), release build:

| Text | Start the engine | First check | Check again, unchanged | Check after an edit |
| --- | --- | --- | --- | --- |
| A 101-word letter | 0.55–0.63 s | 55 ms | 0.04 ms | 2.3 ms |
| A 3,595-word story | 0.55 s | 1.0 s | 1.3 ms | 5.3 ms |

The engine starts once per app session. After an edit only the changed paragraph is checked
again, which is why typing stays responsive in long documents. In the browser build (WebAssembly
in Chromium) the engine started in about 0.6 s. Through the Android bridge, called from a
desktop Java VM, it started in 0.58 s and checked the letter in 27 ms. No phone measurements
exist yet.

```sh
cargo run --release -p writiq-cli -- bench letter.txt
```

## Local AI

Unit tests cover the model catalogue, the download target selection, the checksum mismatch
path, the installed-model store, and prompt rendering and output clean-up. The llama.cpp runtime
is built and linked in CI for Linux, Windows and Android.

**Not yet measured:** generation speed and output quality with real models. Model files could
not be downloaded into the development environment, so no rewrite has been run end to end with
a real model. The rewrite flow (prompt, streaming, clean-up, fact lock, diff, apply) is tested
end to end in the browser with a stand-in model.

## End-to-end tests

| Suite | What it does | Tests |
| --- | --- | --- |
| `apps/studio/tests` | Writiq Studio in Chromium: sample letter flags the right words and not names or Hindi; apply, Fix all and undo; the readers-worldwide switch under Indian English; rewrite review with the fact lock catching a dropped number; the quick-fix panel; phone-sized layout. | 6 |
| `apps/extension/tests` | The built extension loaded into Chromium: underlines and fixes in a text area; editable regions; password fields and code fields left alone. | 3 |

All run in CI on every push, with the engine tests, the Windows installer build and the Android
APK build.

## On the target platforms

Two CI jobs use the built apps the way a person would and report what happened as annotations
on the run (with screenshots when the workflow is started by hand with *screenshots* on):

- **Windows** (`scripts/windows-smoke.ps1`): installs from the CI installer, starts the app, uses
  Ctrl+Alt+W on text in Notepad, applies fixes from the keyboard, pastes back, and checks both the
  corrected text in Notepad and that the clipboard was restored.
- **Android** (`scripts/android-smoke.sh`): installs the APK on an Android 14 emulator, goes
  through the welcome screen, checks the sample letter, opens a suggestion, uses Fix all, runs
  *Fix with Writiq* on selected text, checks the bottom bar layout, and confirms the spell checker
  is registered and nothing crashed.
