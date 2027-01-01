# Status

## Current: 0.2.5 in development (1 January 2027)

**What is released.** Windows 0.2.1 and Android 0.2.4 are public on GitHub. Nothing from 0.2.5 is.

**Two lines of work were joined.** `chore/local-release-signing` held Live Suggestions and background
model downloads, but had split off before Android 0.2.1 to 0.2.4 were published. It is now merged
with `v0.2.4`. Kept from 0.2.4: the verified in-app updater, and no Accessibility service in the
public APK. Kept from this branch: models download only when asked, in a foreground service.

| Change in 0.2.5 | Evidence | Still open |
| --- | --- | --- |
| Grammar rules for number, agreement, verb form, questions and confused words; harmful first fixes removed | Engine: 28 unit and 12 integration tests; audit in [Quality](QUALITY.md). Studio 7 of 7 and extension 6 of 6 in Chromium 1248 on Windows | Articles, prepositions and tense, where learners' remaining mistakes are |
| Spelling corrections ranked by how natural the slip is and how common the word is ("comming" → "coming", "intrested" → "interested") | On 747 learner sentences not used for tuning: helpful first fixes 431 → 502, harmful 36 → 15 ([Quality](QUALITY.md)) | |
| Live Suggestions: re-read, read-back, formatting and selection kept, off per app | Unit tests only | **Never run on a device in this form** |
| Only the approved Android key can sign | Gradle accepts the approved certificate and stops on a mismatch; release, Preview and Play package certificates checked with `apksigner` and `keytool` | CI needs the key in its secrets |
| Public APK without Accessibility; Preview and Play with it | Manifests of the built packages | Google Play review |

**CI on 1 January 2027.** Run 53130329958 (commit `91d0f7a`) passed in full: engine, browser tests,
Kotlin tests, native library, the Windows installers, and the app fixing text in Notepad on a
Windows runner. Run 53132642424 repeats it for `186779e`, with the new spelling ranking; its engine,
browser and Android jobs passed. No APK was made and the emulator test was skipped in either
run, because the signing key is not in the repository secrets. The CI step that builds a signed
Preview was added afterwards and has not run.

**The Android packages built locally on this date contain the older 0.2.x engine.** There is no
Android NDK on that machine, so they prove packaging and signing only. Do not distribute them: build
from CI's `android-native-libraries` artifact or with the NDK first.

**Needs the product owner:** the four Android signing secrets in GitHub (see
[Releasing](RELEASING.md)), and a phone connected for the Live Suggestions checks in
[the handoff](OPUS_HANDOFF.md), section 5.

Everything below is the record for 0.2.0 and the 0.2.2 Preview, kept as history.

## Version 0.2.0

Where Writiq stood at version 0.2.0 (redesign branch `claude/writiq-redesign`): what exists, what has been verified and how, and what is
still open. Terms used below:

- **Built:** the code exists and compiles into the product.
- **Tested:** automated tests exercise it on every push (see [Quality](QUALITY.md)).
- **Seen working:** it was run as a person would use it, on the platform it targets, and the
  result was observed.
- **Released:** published for the public. Nothing is released yet.

## Readiness in one paragraph

All four surfaces (Windows, Android, browser extension, web) are built by CI from this
repository on every push and exercised there: the engine and web surfaces by automated tests,
the Windows app by installing it on a Windows runner and fixing text in Notepad with the
shortcut, and the Android app on an emulator. The
writing engine is the most mature part. The apps are complete enough for a private beta with
real writers. They are not ready for a public store release: the Windows installer is unsigned,
Android release signing needs the owner's key, and local AI has not yet been run with a real
model, because model files could not be downloaded into the development environment.

## Surfaces

| | Built | Tested | Seen working | Released |
| --- | --- | --- | --- | --- |
| Writing engine (all surfaces) | Yes | Yes: unit tests, regression corpus, false-alarm audit | Yes, in every surface below | Not applicable |
| Writiq Studio (web) | Yes | Yes: 6 end-to-end tests in Chromium | Yes, in Chromium on Linux, desktop and phone sizes | No |
| Windows app: writing app, tray, settings | Yes | Installer built and installed in CI on Windows | The app starts and opens on a Windows runner; settings and tray only by code review | No |
| Windows app: fix-anywhere shortcut | Yes | Yes: install, shortcut, fixes and paste-back into Notepad on a Windows runner | Yes, on a Windows runner (see below) | No |
| Browser extension (Chrome, Edge) | Yes | Yes: end-to-end tests with the extension loaded in Chromium (text areas, inputs, rich text, iframes, shadow DOM, predictions, private fields) | Yes, in Chrome 158 and Edge 159 on Windows 11, loaded through *Load unpacked*, in fresh and already-open tabs | No |
| Android app, Fix with Writiq, spell checker | Yes | Yes: APK built and exercised on an Android 14 emulator in CI | Yes, on the emulator; not yet on a physical phone | No |
| Writiq keyboard (Android) | Yes | Yes: unit tests for ranking and autocorrect; typed with on an Android 14 emulator in CI | Yes, on the emulator; not yet on a physical phone | No |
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
the selection, pasting back, restoring the clipboard, reading the active app's name) are
exercised on Windows by CI; see *Windows on a real runner*.

**Browser extension.** Three Playwright tests load the built extension into Chromium: mistakes in
a text area are underlined and fixed in place; rich-text editors work; password fields and fields
with spell checking off are never read.

**Android.** The JNI bridge was exercised from a Java VM on Linux: engine start 0.58 s, sample
check 27 ms, offsets correct after emoji, errors surfaced as exceptions. The full app is compiled
and packaged by CI for arm64-v8a, armeabi-v7a (no local AI) and x86_64, then used on an Android 14
emulator; see *Android on an emulator*. It has not been tried on a physical phone, so speed on
real phone processors is not yet known.

## Windows on a real runner

The `windows-device` CI job installs Writiq on a GitHub-hosted Windows runner (Windows 11 desktop)
from the installer CI just built, then does what a person would do
(`scripts/windows-smoke.ps1`):

1. Silent per-user install; the app starts and its main window opens.
2. Types "Thank you for you're quick reply. I recieved the letter." into Notepad and selects it.
3. Presses Ctrl+Alt+W. The quick-fix panel opens in front, titled *From Notepad*, with both
   mistakes underlined.
4. Applies both fixes from the keyboard (F8, Alt+Enter) and presses Ctrl+Enter.
5. Reads Notepad back: "Thank you for your quick reply. I received the letter." The clipboard
   holds what it held before the shortcut was pressed.

All eight checks passed in CI runs 48772111645 and 48773792471, and again in 0.2 runs 48959064419
and 48960211011, where the test now lets go of Alt last: the order that made Windows 11 Notepad
open its menu and swallow the copy and paste in 0.1.0 (see [Root causes](ROOT-CAUSES.md)). Screenshots of the main window and
the panel over Notepad are reported with the run when it is started with *screenshots* on.

## Android on an emulator

The `android-device` CI job installs the APK on an Android 14 emulator (Pixel 6 profile, x86_64)
and walks through the app with `scripts/android-smoke.sh`:

1. First launch shows the welcome screen; choosing Indian English and *Start writing* opens the
   sample letter.
2. The letter is checked on the device: 7 suggestions (5 correctness, 1 clarity, 1 audience), with
   "do the needful" and "preponed" accepted as Indian English.
3. Tapping the summary opens the suggestion card ("Your or you're", with "your" as the fix).
4. *Fix 5* corrects all five mistakes.
5. *Fix with Writiq*, opened with the same intent the text-selection menu sends, checks "I am
   knowing the answer and I recieved the letter yesterday.", finds both mistakes, fixes them and
   offers *Replace*.
6. Writiq is listed as an Android spell checker, and nothing crashed.

All checks passed (CI run 48772111645). The screenshots from that run also showed a layout fault:
on a narrow screen the suggestion summary wrapped letter by letter and made the bottom bar too
tall. That is fixed, and the test now measures the bar so it cannot come back unnoticed; run
48773792471 passed all 12 checks with the fix.

**Writiq keyboard (0.2).** The same job turns the keyboard on with `ime enable` and `ime set`,
opens it in the letter and types by tapping its keys: "tha" brings up the prediction *thanks*,
which inserts the word when tapped; "teh" brings up the engine's correction *the*; space applies
it; Delete straight afterwards puts "teh" back. All 20 checks passed in run 48960211011. Shell
`uiautomator dump` cannot see an input method's window, so the keyboard reports its key positions
to the log when `log.tag.WritiqKeys` is set to DEBUG from adb (never the case on a normal phone;
labels and positions only).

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
- **Browser extension:** Google Docs is not supported (it draws text on a canvas). Firefox is not
  yet packaged (no Firefox was available to test a build). Edge's own text prediction can compete
  with Writiq's for the Tab key; see [Root causes](ROOT-CAUSES.md).
- **Windows app** has no inline underlines inside other apps; fix-anywhere works on a selection.
- **Writiq keyboard** is English only, with no swipe typing and no next-word prediction (it
  completes the word being typed). Tested on an emulator, not yet on a physical phone.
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
3. The Writiq keyboard on real phones: typing feel, key sizes, TalkBack, speed on low-end devices.
4. Firefox packaging, then a Microsoft Word add-in.
5. An inline layer for Windows (UI Automation) if testing shows demand beyond fix-anywhere.

## Pending: Grammarly for Android comparison

- [ ] Run Grammarly and Writiq side by side on the same physical Android phone. Record the phone,
  OS, keyboard, app versions, and Grammarly plan. Use USB or wireless ADB for Writiq diagnostics
  and test captures. Use the installed Grammarly app's observable behavior and public docs as
  the comparison baseline. Review the GitHub plugin if its repository is supplied and there is
  a specific question the benchmark cannot answer.
- [ ] Use identical synthetic text in email, messaging, browser text fields, and a rich-text
  editor. Exercise setup and permission prompts, keyboard compatibility, suggestion timing,
  apply and dismiss, caret and text preservation, field switching, app blocking, password-field
  exclusion, and airplane mode. Record supported fields, failed replacements, false positives,
  missed errors, and median and p95 time from input to a visible suggestion. Include cold starts
  and rapid edits.
- [ ] Compare spelling, grammar, clarity, Indian English, Romanized Hindi, and rewrites that must
  preserve numbers, names, and negation. Record pros and cons for each difference, identify
  reproducible Writiq failures, and propose which fixes or features to add based on the results.

The working-tree baseline includes optional Android Live Suggestions, the Writiq keyboard,
Android spell checking, and the **Fix with Writiq** selection action. Verify Live Suggestions
and local-model performance on the phone as part of this task.

### Physical-phone results

- Installed signed Writiq Preview 0.2.2 (build 4) over USB on a Samsung Galaxy S21 FE
  (SM-G990B2) running Android 16 with Samsung Keyboard. Grammarly 2.128.0 was installed.
- In Preview, selected Indian English and ran the built-in sample letter. Preview showed seven
  suggestions: five correctness, one clarity, and one audience. **Fix 5** applied all five
  corrections and preserved the sample's Indian English expressions and Romanized Hindi.
