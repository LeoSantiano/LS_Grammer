# Third-party notices

Writiq is licensed under the Apache License 2.0 (see [LICENSE](LICENSE)). It includes or uses the
following work by others. Each licence below permits commercial use and redistribution; their
notices are reproduced or referenced as the licences require. Full machine-readable lists are in
[`third_party/rust-crates.tsv`](third_party/rust-crates.tsv) and
[`third_party/npm-packages.tsv`](third_party/npm-packages.tsv).

## Major components

| Component | Used for | Licence | Copyright |
| --- | --- | --- | --- |
| [Harper](https://github.com/automattic/harper) (`harper-core`, `harper-brill`, `harper-pos-utils` 3.2.0), including its bundled dictionary | Grammar and spelling core | Apache-2.0 | Automattic and the Harper contributors |
| [SCOWL](http://wordlist.aspell.net/) word levels 10, 20 and 35, taken from [`wordlist-english`](https://github.com/jacksonrayhamilton/wordlist-english) 1.2.1 | How common a word is, for ranking spelling corrections | SCOWL licence (permissive); full text in [`third_party/SCOWL-COPYRIGHT.txt`](third_party/SCOWL-COPYRIGHT.txt) | Kevin Atkinson and others; packaging MIT, Jackson Ray Hamilton |
| [llama.cpp and ggml](https://github.com/ggml-org/llama.cpp), built through [`llama-cpp-2`](https://github.com/utilityai/llama-cpp-rs) 0.1.161 | Running local AI models | MIT (llama.cpp); MIT or Apache-2.0 (bindings) | The ggml authors; the llama-cpp-rs contributors |
| [Tauri](https://tauri.app) 2 and its plugins | The Windows app | Apache-2.0 or MIT | The Tauri Programme within The Commons Conservancy |
| [Svelte](https://svelte.dev) 5 | Writing app interface | MIT | Svelte contributors |
| [CodeMirror](https://codemirror.net) 6 and Lezer | Text editing | MIT | Marijn Haverbeke and others |
| [Literata](https://github.com/googlefonts/literata) | Text typeface | SIL Open Font License 1.1 | The Literata Project Authors |
| [Atkinson Hyperlegible Next](https://www.brailleinstitute.org/freefont/) | Interface typeface | SIL Open Font License 1.1 | Braille Institute of America |
| [Fontsource](https://fontsource.org) packages | Font packaging | MIT (packaging), OFL-1.1 (fonts) | Fontsource contributors |
| [AndroidX, Jetpack Compose](https://developer.android.com/jetpack), Kotlin standard library, kotlinx.coroutines | The Android app | Apache-2.0 | The Android Open Source Project; JetBrains |
| [`jni`](https://github.com/jni-rs/jni-rs) | Android bridge | MIT or Apache-2.0 | The jni-rs contributors |
| [rustls](https://github.com/rustls/rustls), [reqwest](https://github.com/seanmonstar/reqwest), [tokio](https://tokio.rs) | Verified model downloads | Apache-2.0, ISC or MIT | Their respective authors |
| [webpki-roots](https://github.com/rustls/webpki-roots) | Trusted certificate list for downloads | CDLA-Permissive-2.0 (Mozilla CA data) | Mozilla and contributors |

## Licences found across all Rust dependencies

About 800 crates are compiled into one or more Writiq builds. Their licences are MIT, Apache-2.0,
BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, BSL-1.0, CC0-1.0, Unlicense, MPL-2.0 and
CDLA-Permissive-2.0, mostly offered as a choice between MIT and Apache-2.0. The MPL-2.0 crates
(`cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext`, `colored`) are used
unmodified from crates.io, where their source is available, as MPL-2.0 requires. No dependency
is under the GPL or another licence that would restrict distributing Writiq.

## AI models (downloaded on request, not bundled)

| Model | Source | Licence |
| --- | --- | --- |
| Qwen3.5 0.8B, 2B, 4B (Q4_K_M GGUF) | Model by the Qwen team, Alibaba Cloud; GGUF files from [Unsloth](https://huggingface.co/unsloth) on Hugging Face | Apache-2.0 |

Writiq shows each model's licence before download. The catalogue is in
[`models/catalog.json`](models/catalog.json).

## Reproducing the lists

```sh
cargo metadata --format-version 1 --locked   # Rust crates and licences
pnpm -r licenses list --prod                  # npm packages and licences
```
