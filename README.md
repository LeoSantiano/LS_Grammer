# Writiq

**Better writing. Without limits.** Write smarter. Stay free.

Writiq is a free writing assistant that works on your own device. It checks spelling, grammar,
punctuation and clarity as you write, respects the English you actually use (Indian, British,
American, Canadian, Australian), and can rewrite, shorten, translate or change the tone of your
text with a small AI model that also runs on your device. There is no account, no subscription,
no API key and no cloud service: your writing never leaves your computer or phone.

Writiq is the successor to LS Grammar. This repository (`LS_Grammer`, spelling intentional) holds
the whole product.

## What you get

| Surface | What it does | Where it runs |
| --- | --- | --- |
| **Writiq for Windows** | The writing app, a tray icon, and **Ctrl+Alt+W** to fix text in any app: Writiq copies the selection, shows suggestions in a small panel, and pastes the corrected text back. Optional local AI. | Windows 10 and 11, x64 |
| **Writiq for Android** | The writing app; **Fix with Writiq** in the text-selection menu of every app; share text to Writiq; an Android spell checker. Optional local AI. | Android 8.0 and later; local AI on 64-bit phones |
| **Browser extension** | Underlines mistakes in text boxes and editable areas on web pages, with one-tap fixes. | Chrome and Edge 116 and later |
| **Writiq Studio on the web** | The writing app in a browser tab, checking fully offline once loaded. Rewriting with AI needs the Windows or Android app. | Any modern browser |

All four use the same engine, so a sentence gets the same advice everywhere.

### Advice that respects your English

- **Four kinds of advice, four colours:** correctness (vermilion), clarity (teal), style (plum)
  and audience (marigold). You choose how much you see: mistakes only, mistakes and clarity, or
  everything.
- **Your variety is never a mistake.** With Indian English selected, "prepone" and "do the
  needful" are accepted. Turn on *Writing for readers worldwide* and Writiq will instead point
  out expressions that readers elsewhere may not know, and suggest an alternative.
- **Mixed-language writing is left alone.** Romanised Hindi such as "Kal milte hain" is not
  marked as misspelled English. Names after sign-offs are not treated as typos.
- **Learner-aware rules** catch the mistakes common among people writing in a second language:
  "I am knowing", "suggested me to apply", "you're quick reply".

### AI that cannot quietly change your facts

Rewrites run on a small open model (Qwen3.5, 0.8B to 4B parameters) on your own processor.
Every rewrite is compared with your original before you accept it. If a number, date, name, link,
e-mail address or quotation is dropped or invented, or a "not" disappears, Writiq tells you
before you apply it. You always see a word-by-word comparison and choose whether to apply it.

## Get Writiq

The Windows and Android apps can check for new stable builds in [GitHub Releases](https://github.com/LeoSantiano/LS_Grammer/releases).

Builds are produced by continuous integration on every push. Open the latest successful run of
the **CI** workflow under the repository's *Actions* tab and download:

- `writiq-windows-x64`: the Windows installer (`.exe`, per-user, no administrator rights) and an MSI.
- `writiq-android`: the APK.
- `writiq-extension`: the extension package. The download is a zip that contains
  `writiq-extension-<version>.zip`: unzip that inner file too, then in `chrome://extensions` or
  `edge://extensions` turn on Developer mode, choose *Load unpacked* and pick the folder that
  contains `manifest.json`. Picking the folder above it gives "Manifest file is missing or
  unreadable".
- `writiq-web`: the web app, a static site you can host anywhere.

These are **test builds**. The Windows installer is not yet code-signed, so SmartScreen will warn
before it runs. The APK is signed with a temporary test key unless the release key is configured
(see [Releasing](docs/RELEASING.md)). Store listings have not been published. See
[Status](docs/STATUS.md) for exactly what has and has not been verified.

## Build from source

You need Rust (stable), Node.js 22 and pnpm 10.

```sh
pnpm install
pnpm wasm                                # build the engine for the browser
pnpm --filter @writiq/studio dev          # Writiq Studio at http://localhost:5173
cargo test --release -p writiq-engine    # engine tests, including the quality corpus
cargo run --release -p writiq-cli -- check letter.txt
```

- **Windows app:** `cd apps/desktop && pnpm tauri build` (on Windows, with the WebView2 runtime).
- **Browser extension:** `pnpm --filter @writiq/extension build` produces `dist/` and the zip.
- **Android:** build the native library with
  `cargo ndk -t arm64-v8a -t x86_64 -P 26 -o apps/android/app/src/main/jniLibs build --release -p writiq-android`,
  then `cd apps/android && ./gradlew assembleRelease`. The CI workflow shows the exact steps.

## How it is built

```
crates/writiq-engine    The writing engine: Harper's grammar core plus Writiq's own rules,
                        variety and audience handling, the fact lock, prompts and insights.
crates/writiq-ai        Local AI: model catalogue, verified downloads, llama.cpp runtime.
crates/writiq-wasm      The engine for browsers (WebAssembly).
crates/writiq-android   The engine and local AI for Android (JNI).
crates/writiq-cli       A command-line checker, benchmark and false-alarm audit.
apps/studio             The writing app UI (Svelte, CodeMirror), used on the web and on Windows.
apps/desktop            The Windows app (Tauri): tray, global shortcut, paste-back, local AI.
apps/extension          The Chrome and Edge extension.
apps/android            The Android app (Kotlin, Jetpack Compose).
models/catalog.json     The local AI models Writiq offers, with their sources and licences.
```

The reasoning behind these choices is in [Decisions](docs/DECISIONS.md). How quality is measured
is in [Quality](docs/QUALITY.md).

## Privacy

Writing checks and rewrites run offline. On compatible Android phones, Writiq downloads the default
Advanced AI model on first launch. You can turn Advanced AI off in Settings. Writiq verifies
the published fingerprints of models it downloads from Hugging Face. The Windows and Android apps can also check
GitHub for updates. There is no analytics, telemetry, account or advertising. Details: [Privacy](PRIVACY.md).

## Licence

Writiq is open source under the [Apache License 2.0](LICENSE). It builds on the work of others,
credited in [Third-party notices](THIRD_PARTY_NOTICES.md).
