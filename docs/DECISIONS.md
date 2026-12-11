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

Writiq's layers on Harper (in `crates/writiq-engine/src/rules`): learner patterns common in
second-language English (stative progressives, "suggest someone to", "your/you're"), wordy
phrases, regional expressions with their home varieties, sentence-length and passive-voice
clarity, and the filters for names and other languages. Harper is pinned to an exact version so
upgrades are deliberate and re-measured.

**UTF-16 offsets at every boundary.** Browsers, Android and Windows all index text in UTF-16. The
engine converts once, so an emoji early in a message never shifts an underline.

**Paragraph caching.** Only edited paragraphs are re-checked, so typing in a long document stays
in the low milliseconds.

## Local AI

**llama.cpp with Qwen3.5 models in GGUF Q4_K_M.** llama.cpp is MIT-licensed, runs well on CPUs,
and builds for Windows and Android. Qwen3.5 0.8B, 2B and 4B are Apache-2.0 and follow short
instructions well in non-thinking mode. The 2B model is recommended where memory allows;
the 0.8B model suits 4 GB phones. Gemma was left out because its chat format and file names
could not be verified from this environment, and an unverified model is worse than no model.

**Nothing is bundled; models download on request and are verified.** Bundling a model would make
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
handle copy differently.

**Android: "Fix with Writiq" in the selection menu, a spell checker service, and a share target,
rather than a keyboard.** A replacement keyboard is a large product of its own, asks people to
give up the keyboard they rely on, and sees every keystroke, including passwords. The
`PROCESS_TEXT` action appears in the selection menu of nearly every app, returns corrected text
in place when the app allows it, and only ever sees the text the writer selected. The spell
checker service adds underlines in apps that use Android's text services. An accessibility-service
overlay was rejected: Google Play restricts that permission to accessibility tools, and it would
read everything on screen.

**Browser extension: WebAssembly engine in the service worker, drawing in a closed-off layer.**
Underlines are drawn in a shadow-DOM overlay positioned over the field; the page's own DOM is
not modified until the writer applies a fix, which goes through the browser's own editing
command so the page's undo history and frameworks stay consistent. Only multi-line fields (text
areas and editable regions) are checked. Single-line inputs, password and payment fields,
read-only fields, fields with spell checking turned off, code editors, and anything marked
`data-writiq="false"` are never read. Chrome and Edge are supported;
Firefox needs a separate build and testing pass (see [Status](STATUS.md)).

**The writing app UI: Svelte 5 and CodeMirror 6.** CodeMirror provides accessible, fast text
editing with decorations for underlines and the margin notes. Svelte keeps the UI small. The same
build runs in the browser and inside the Windows app.

**Android UI: Kotlin and Jetpack Compose.** Native text editing and accessibility, with the engine
through JNI. Sharing the web UI through a WebView was rejected because text editing, selection
handles and the keyboard behave noticeably worse there.

## Identity and design

Indigo ink (#2E3592) and marigold (#F2A32C), with the proofreader's coloured pencils for the four
kinds of advice. The mark is a W whose last stroke becomes a tick. Text is set in Literata, a
serif designed for long reading on screens; interface text in Atkinson Hyperlegible Next, designed
for low-vision readers. Suggestions appear as notes in the margin rather than pop-ups over the
text, so the writing stays readable. The Android app uses the platform serif and sans fonts to
keep the download small.

## Deliberately not built (yet)

- **Plagiarism checking** needs a web-scale index and sends text to a server, which conflicts with
  the privacy commitment.
- **"AI detection"** is unreliable and harms non-native writers in particular.
- **Google Docs** draws text on a canvas, so the extension cannot underline it; a Docs add-on
  would run on Google's servers.
- **Microsoft Word add-in, macOS, Linux and iOS apps, Firefox, voice input, citations and
  personal style learning** are sensible next steps but were not started, so that the surfaces
  that exist could be finished properly.
