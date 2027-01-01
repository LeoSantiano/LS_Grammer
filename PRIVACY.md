# Privacy

Writiq is built so that your writing stays with you. This page describes exactly what each part
of Writiq reads, keeps and sends. If anything here stops being true, it is a bug.

## The short version

- Your text is checked on your own device. It is never sent anywhere.
- There is no account, analytics, telemetry, crash reporting or advertising.
- Writiq connects to download AI models at your request. The Windows and Android apps also
  check GitHub for updates when you open them. You can turn off automatic checks in Settings.

## What Writiq keeps on your device

| What | Where | Why |
| --- | --- | --- |
| Your settings (English variety, readers, level of advice) | App storage on your device | So Writiq remembers your choices |
| Your personal dictionary | App storage | Words you added are never marked as mistakes |
| Ignored suggestions | App storage, as a short fingerprint of the rule and the flagged words | So an ignored suggestion stays ignored |
| Your drafts (Writiq Studio and the Windows app); the current draft (Android app) | App storage (browser local storage for Studio and the Windows app) | So you don't lose your work |
| AI models you downloaded | The app's data folder | To run rewrites on your device |

Removing the app removes all of this. On Android, Writiq opts out of cloud backup, so drafts are
not copied to backup services.

## Network connections

- **Checking and rewriting:** none. Both run on your device.
- **App updates:** Writiq asks GitHub for the latest public release at startup or when you
  check manually. Android waits at least a day between successful automatic checks. The request
  includes no writing, settings or account identifiers. GitHub can see your IP address. On
  Android, choosing an update downloads the APK from GitHub, checks it, and opens the system
  installer. Windows opens the GitHub release page in your browser. The Google Play build makes no
  update checks of its own; Google Play updates it.
- **AI model downloads:** when you choose *Download* for a model, Writiq fetches that file from
  Hugging Face (huggingface.co and its download servers). As with any download, Hugging Face can
  see your IP address and which file was requested. No text, settings or identifier of yours is
  sent. Before a model is used, Writiq checks the file against the fingerprint Hugging Face
  publishes for it.
- **Windows installer:** if the Microsoft Edge WebView2 runtime is missing (it is built into
  Windows 11 and current Windows 10), the installer downloads it from Microsoft.
- **Browser extension:** the extension's security policy blocks all network connections. It has
  no server to talk to.
- **Writiq Studio on the web:** the page is loaded from wherever it is hosted. After that, nothing
  you type is sent anywhere. Fonts are bundled, not loaded from a font service.

## Per surface

**Windows.** When you press the fix-anywhere shortcut, Writiq copies your selection using the
clipboard, then puts your previous clipboard contents back. If you choose *Replace*, it pastes the
corrected text into the app you were using. Writiq does not monitor the clipboard or keystrokes
at other times.

**Android.** *Fix with Writiq* receives only the text you selected and chose to send to it. The
spell checker receives text only from apps that use Android's spell checking, and only if you
choose Writiq as your spell checker in system settings. When you choose the Writiq keyboard, it
processes typing and suggestions on your device through Android's keyboard interface.

The Google Play and Preview builds also offer optional Live Suggestions with your current keyboard.
The APK on GitHub does not include them. After you agree and turn the service on, it uses Android
Accessibility to read only the focused text field, and only while the keyboard is open. It skips
password and other protected fields and any app you turn it off in, checks the text on your device
without saving or sending it, and changes text only when you tap Apply. Turn it off for one app from
the suggestion itself, or completely in Android Accessibility settings.

**Browser extension.** The extension asks for the *storage* permission (for your settings) and
runs on web pages so it can underline text you type there. It checks only multi-line text fields
and editable regions. It never reads password fields, payment fields, fields that turned spell
checking off, code editors, or anything a site marks with `data-writiq="false"`. It loads no
remote code.

## Questions

Open an issue in the [Writiq repository](https://github.com/LeoSantiano/LS_Grammer/issues).
