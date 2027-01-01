# Decisions

Why Writiq is built the way it is. Each entry says what was chosen, what it was weighed against,
and what it costs. Newer decisions can replace older ones; when that happens, edit the entry and
say why.

## The product

**A writing companion that is local first, not a cloud service with an offline mode.** Every
check runs on the writer's device. This is the product's reason to exist (free, unlimited,
private) and also its main engineering constraint: everything has to be fast and small enough for
an ordinary laptop or a mid-range phone.

**Advice is sorted, coloured and tiered, and the writer decides how much to see.** Four
categories (correctness, clarity, style, audience) and three levels (mistakes only, mistakes and
clarity, everything). Competitors tend to show everything at once and lose trust through false
alarms. Writiq's default is "mistakes and clarity", and the engine is tuned to stay quiet when
unsure (see [Quality](QUALITY.md)).

**English varieties are first-class, and regional English is not an error.** The writer picks
their English (US, UK, Canada, Australia, India). Expressions native to that variety are never
flagged. A separate "readers worldwide" switch turns regional expressions into *audience* notes
for writers addressing an international readership. This replaces the usual approach of
treating everything outside American English as a mistake.

**Mixed-language writing is respected.** Romanised Hindi and similar words are not reported as
English misspellings, and names after sign-offs are not treated as typos. People who move between
languages in one message are the norm in many places Writiq is meant for.

**AI is optional, local and checked.** Rewriting, tone, translation and summaries use a small
open model running on the device. The engine compares every AI output with the original (the
"fact lock") and points out dropped or invented numbers, dates, names, links, e-mail addresses,
quotations and negations before the writer accepts it. Small models make these mistakes; the
product must not hide them.

## The engine

**One engine in Rust, compiled for every surface.** Native for Windows, WebAssembly for the
browser and the extension, a JNI library for Android. One engine means the same advice
everywhere and one place to fix mistakes.

**Harper as the grammar core, with Writiq's own rules on top.** Considered:

| Option | Why not (or why) |
| --- | --- |
| LanguageTool | Excellent rule coverage, but Java, LGPL, hundreds of megabytes with its n-gram data, and designed around a server. Not viable inside a browser extension or a phone app. |
| Vale | A prose linter for documentation style guides, not a grammar checker. |
| A neural grammar model only | Strong on fluent rewrites, but slow on CPUs, unpredictable, and hard to explain. Kept for rewriting, not for underlines. |
| **Harper** (chosen) | Rust, Apache-2.0, checks a page in milliseconds, compiles to WebAssembly, small dictionary. Its gaps (fewer rules, American defaults) are filled by Writiq's layers. |

Writiq's layers on Harper (in `crates/writiq-engine/src/rules`): number, agreement, verb form and
question order (`grammar.rs`), learner patterns common in
second-language English (stative progressives, "suggest someone to", "your/you're"), wordy
phrases, regional expressions with their home varieties, sentence-length and passive-voice
clarity, and the filters for names and other languages. Harper is pinned to an exact version so
upgrades are deliberate and re-measured.

**UTF-16 offsets at every boundary.** Browsers, Android and Windows all index text in UTF-16. The
engine converts once, so an emoji early in a message never shifts an underline.

**Paragraph caching.** Only edited paragraphs are re-checked, so typing in a long document stays
in the low milliseconds.

**The first spelling suggestion is ranked by Writiq, not by edit distance alone.** *Fix all*, the
Android spell checker and the keyboard all use the first suggestion, and Harper's order put
"cumming" before "coming". `spelling.rs` weighs how natural the slip is against how common the word
is, and never offers swear words. Frequency counts would rank better than SCOWL's three levels, but
the good lists carry share-alike or unclear terms; SCOWL may be shipped freely. Cost: 0.4 MB of
word list in every build (about 0.1 MB compressed).

## Local AI

**llama.cpp with Qwen3.5 models in GGUF Q4_K_M.** llama.cpp is MIT-licensed, runs well on CPUs,
and builds for Windows and Android. Qwen3.5 0.8B, 2B and 4B are Apache-2.0 and follow short
instructions well in non-thinking mode. The 2B model is recommended where memory allows;
the 0.8B model suits 4 GB phones. Gemma was left out because its chat format and file names
could not be verified from this environment, and an unverified model is worse than no model.

**Nothing is bundled; models download on request and are verified.** (Android 0.2.2 to 0.2.4 started
a 1.2 GB download on first launch; 0.2.5 goes back to asking.) Bundling a model would make
every installer a gigabyte or more for a feature some people will never use. Downloads come from
a pinned revision on Hugging Face, resume after interruption, and are checked against the SHA-256
that Hugging Face publishes for that file before Writiq will load them.

**Processor baselines.** Windows builds of llama.cpp use AVX2 (most PCs since 2015); Android Arm
builds use the dot-product extension (most phones since 2019), which makes quantised models
several times faster. Devices without these keep full checking and are told plainly that local
AI is unavailable, instead of running a model too slowly to be useful.

## Surfaces

**Windows: Tauri 2 with the shared web UI.** Electron bundles a whole Chromium, adding tens of
megabytes to every install; a native WinUI app would not share its interface with the web app.
Tauri uses the WebView2 runtime built into Windows 11 and current Windows 10 (the installer fetches
it from Microsoft if it is missing), installs per user without administrator rights, and keeps
the engine native.

**Fix anywhere on Windows with a shortcut, not a system-wide overlay.** Ctrl+Alt+W copies the
selection with synthetic input, shows a panel near the cursor, and pastes the corrected text
back, restoring the clipboard afterwards. It works in nearly every app, including ones that
expose no accessibility tree. Considered and rejected for now: UI Automation overlays (unreliable
across apps, heavy, and fragile with custom editors). Known limits: apps running as administrator
cannot receive input from a normal-privilege app (Windows UIPI), and some terminals and editors
handle copy differently. Because the shortcut swallows its letter, the app in front sees a lone
Alt press and opens its menu bar, which then eats the synthetic copy and paste; Writiq taps an
unassigned "menu mask" key (VK 0xE8) while Alt is held to prevent that. Writiq registers itself to
start with Windows on first run, since the shortcut only works while it runs.

**Android: a Writiq keyboard, alongside "Fix with Writiq", the spell checker and the share
target.** *Revised in 0.2 at the product owner's request (0.1 chose no keyboard).* Writers asked
for predictions and corrections as they type, which only a keyboard can offer in every app. The
original objections still shape the design: the keyboard is optional and the other three
surfaces keep working with any keyboard; it has no network access of its own; in password,
email, web-address and PIN fields it shows plain keys only (no suggestions, checking, learning or
clipboard chip); fields that ask for no personalised learning (incognito tabs) are never learned
from; learned words stay in private app storage and can be cleared. It is built from plain
Android views rather than Compose, because an input method has no activity lifecycle and every
key needs to be a real, labelled view for TalkBack. `PROCESS_TEXT` remains the way to fix
selected text with any keyboard.

**Live Suggestions: an optional Accessibility service, in the Play and Preview builds only.**
*Revised in 0.2.5; earlier versions rejected it outright.* It shows corrections over whatever keyboard
the writer already uses. Version 0.2.4 removed it from the public APK because Play Protect blocked
web installs that declared one, so the code lives in `src/live` and the public APK never contains it.
It reads only the focused field, after consent, and can be turned off per app. Accessibility can only
replace a field's whole text as plain text, so Writiq re-reads the field just before the change,
reads it back afterwards, and for formatted text selects the words for *Fix with Writiq* instead of
erasing the formatting. Google Play reviews this use of the permission and may refuse it.

**Browser extension: WebAssembly engine in the service worker, drawing in a closed-off layer.**
Underlines are drawn in a shadow-DOM overlay positioned over the field; the page's own DOM is
not modified until the writer applies a fix, which goes through the browser's own editing
command so the page's undo history and frameworks stay consistent. Text areas, editable regions
and, since 0.2, single-line text and search inputs are checked (subject lines, comments and
chat boxes are mostly single-line, and skipping them made the extension look broken). Email,
password, number, phone, address and payment fields, read-only fields, fields with spell checking
turned off, code editors, and anything marked `data-writiq="false"` are never read. The script
runs in every frame (including `srcdoc` and `about:blank` editors) and is added to tabs that were
already open when the extension is installed or updated. Word predictions appear as grey text at
the caret (Tab accepts) and never suggest a word the dictionary doesn't know. Chrome and Edge are
supported;
Firefox needs a separate build and testing pass (see [Status](STATUS.md)).

**The writing app UI: Svelte 5 and CodeMirror 6.** CodeMirror provides accessible, fast text
editing with decorations for underlines and the margin notes. Svelte keeps the UI small. The same
build runs in the browser and inside the Windows app.

**Android UI: Kotlin and Jetpack Compose.** Native text editing and accessibility, with the engine
through JNI. Sharing the web UI through a WebView was rejected because text editing, selection
handles and the keyboard behave noticeably worse there.

## Identity and design

*Replaced in 0.2 by the approved Writiq brand.* The logo, wordmark and colours are supplied by
the product owner and used exactly as delivered (packages/design/brand, stored byte-for-byte):
Primary Green #0F6B4B, Accent Green #22C06B, Dark Graphite #1F2933. Everything else is derived in
one token file (packages/design/tokens.mjs) that generates CSS for the web, desktop and
extension and Compose colours for Android, and fails the build if a text colour drops below WCAG
contrast. Direction, "intelligent minimalism": graphite and white chrome, brand green only for
what Writiq offers, four advice colours (red correctness, blue clarity, violet style, amber
audience) for what is in the writer's text, each with a distinct underline pattern so colour is
never the only cue. The dark theme is designed rather than inverted: surfaces lighten as they
come forward and the brand switches to the accent green. Literata for the writer's text and
Atkinson Hyperlegible Next for the interface are kept. Research and rationale:
[design/RESEARCH.md](design/RESEARCH.md) and [design/DESIGN.md](design/DESIGN.md).

## Deliberately not built (yet)

- **Plagiarism checking** needs a web-scale index and sends text to a server, which conflicts with
  the privacy commitment.
- **"AI detection"** is unreliable and harms non-native writers in particular.
- **Google Docs** draws text on a canvas, so the extension cannot underline it; a Docs add-on
  would run on Google's servers.
- **Microsoft Word add-in, macOS, Linux and iOS apps, Firefox, voice input, citations, keyboard
  languages other than English, swipe typing and next-word prediction** are sensible next steps but were not started, so that the surfaces
  that exist could be finished properly.
