# Status

Where Writiq stands at version 0.1.0: what exists, what has been verified and how, and what is
still open. Terms used below:

- **Built:** the code exists and compiles into the product.
- **Tested:** automated tests exercise it on every push (see [Quality](QUALITY.md)).
- **Seen working:** it was run as a person would use it, on the platform it targets, and the
  result was observed.
- **Released:** published for the public. Nothing is released yet.

## Readiness in one paragraph

All four surfaces (Windows, Android, browser extension, web) are built by CI from this
repository on every push, with the engine and the web surfaces under automated tests. The
writing engine is the most mature part. The apps are complete enough for a private beta with
real writers. They are not ready for a public store release: the Windows installer is unsigned,
Android release signing needs the owner's key, and local AI has not yet been run with a real
model, because model files could not be downloaded into the development environment.

## Surfaces

| | Built | Tested | Seen working | Released |
| --- | --- | --- | --- | --- |
| Writing engine (all surfaces) | Yes | Yes: unit tests, regression corpus, false-alarm audit | Yes, in every surface below | Not applicable |
| Writiq Studio (web) | Yes | Yes: 6 end-to-end tests in Chromium | Yes, in Chromium on Linux, desktop and phone sizes | No |
| Windows app: writing app, tray, settings | Yes | Installer built in CI on Windows | See *Windows on a real runner* below | No |
| Windows app: fix-anywhere shortcut | Yes | See below | See below | No |
| Browser extension (Chrome, Edge) | Yes | Yes: 3 end-to-end tests with the extension loaded in Chromium | Yes, in Chromium on Linux | No |
| Android app, Fix with Writiq, spell checker | Yes | APK built in CI; emulator test (see below) | See below | No |
| Local AI: catalogue, verified download, runtime | Yes (Windows, Android 64-bit) | Unit tests; llama.cpp compiled and linked for Windows, Linux and Android | **Not yet with a real model** | No |

## Verification details

**Engine.** 25 unit tests and 7 integration tests. The regression corpus catches 31 of 31 known
mistakes with the right fix and flags 0 of 24 correct sentences. The false-alarm audit over 28,223
words of published text gives 6.9 suggestions per 1,000 words. A 101-word letter is checked in
55 ms the first time and 2.3 ms after an edit on a 2.3 GHz server core. Details in
[Quality](QUALITY.md).

**Writiq Studio.** Six Playwright tests cover the suggestions on the sample letter (including that
names and romanised Hindi are not flagged), applying one fix and Fix all with undo, the
readers-worldwide switch under Indian English, the rewrite review with the fact lock catching a
dropped number (using a stand-in model), the quick-fix panel, and a phone-sized screen.

**Windows app.** The NSIS and MSI installers are built by CI on Windows Server. During
development the same app ran on Linux (WebKitGTK), where the sample letter was checked in 91 ms
and Ctrl+Alt+W opened the quick-fix panel next to the cursor. The Windows-only parts (copying
the selection, pasting back, restoring the clipboard, reading the active app's name) were
type-checked for Windows. CI now also installs the app on a Windows runner and uses the shortcut
in Notepad; see *Windows on a real runner*.

**Browser extension.** Three Playwright tests load the built extension into Chromium: mistakes in
a text area are underlined and fixed in place; rich-text editors work; password fields and fields
with spell checking off are never read.

**Android.** The JNI bridge was exercised from a Java VM on Linux: engine start 0.58 s, sample
check 27 ms, offsets correct after emoji, errors surfaced as exceptions. The full app is compiled
and packaged by CI for arm64-v8a, armeabi-v7a (no local AI) and x86_64. CI also installs the APK
on an Android 14 emulator; see *Android on an emulator*.

## Windows on a real runner

_Filled in from CI._

## Android on an emulator

_Filled in from CI._

## Known limitations

- **Local AI quality and speed are unmeasured.** The flow is complete and tested with a stand-in
  model; real-model behaviour needs a session with access to huggingface.co.
- **Windows fix-anywhere** cannot reach apps running as administrator (Windows blocks input from
  a normal app to an elevated one). Apps that copy differently (some terminals) may not hand
  over the selection.
- **Windows SmartScreen** warns about the unsigned installer.
- **Android spell checker** underlines only in apps that use Android's text services. Gboard and
  some other keyboards use their own checker; *Fix with Writiq* works everywhere text can be
  selected.
- **Browser extension** checks multi-line fields only, not single-line inputs. Google Docs is not
  supported (it draws text on a canvas). Firefox is not yet packaged.
- **Local AI needs** AVX2 on Windows and a 64-bit ARMv8.2 phone on Android. Other devices keep full
  checking.
- **Languages:** checking is English only. Rewriting can translate into other languages.
- **Accessibility** has been designed in (labels, focus order, contrast, legible fonts) but not
  audited with screen-reader users.

## What the product owner needs to provide to release

1. A Windows code-signing certificate (paid), configured as described in [Releasing](RELEASING.md).
2. An Android release key, stored as four repository secrets.
3. Store accounts if store distribution is wanted: Google Play, Chrome Web Store (both have
   one-time fees) and Microsoft Edge Add-ons (free).
4. For the next round of verification: allowing `huggingface.co` in the development environment's
   network settings would let local AI be measured with real models.

## Suggested next steps

1. Run local AI with real models on a mid-range laptop and phone; tune prompts and the default
   model from measured quality and speed.
2. A private beta with writers who use Indian English and English as a second language, feeding
   the regression corpus with real false alarms and misses.
3. Firefox packaging, then a Microsoft Word add-in.
4. Personal style memory (preferred spellings and phrasing learned on the device).
