# Root causes: "the extension doesn't load" and "the Windows app does nothing" (0.1.0 → 0.2.0)

Investigated on 12 December 2026 against the shipped 0.1.0 packages, in Chrome 158, Edge 159 and
Windows 11 Notepad. Each cause below was reproduced before it was fixed.

## Browser extension

| # | Symptom | Cause | Fix (0.2.0) |
| --- | --- | --- | --- |
| 1 | *Load unpacked* fails: "Manifest file is missing or unreadable" | The download nests the extension one folder deep; the outer folder (with the .crx, .zip and installers) has no manifest | Release notes say which folder to pick; the release zip has `manifest.json` at its root |
| 2 | Nothing happens in tabs that were open before install or reload | Manifest content scripts only reach pages loaded afterwards | `background.ts` injects the content script into open http(s) tabs, all frames, on `onInstalled` |
| 3 | Search boxes, subjects, titles, comment boxes never checked | `isEditable()` rejected every `<input>` | Text and search inputs are checked with a single-line mirror; email, password, URL, phone, one-time-code, payment and `autocomplete`-private fields are still never read |
| 4 | Editors inside iframes never checked | `all_frames: false` | `all_frames`, `match_about_blank`, `match_origin_as_fallback` |
| 5 | First check after the browser starts silently lost | The 9.7 MB WebAssembly engine compiles on worker wake-up; errors were swallowed | Engine warms at worker start; the content script retries with backoff and shows a busy state; real errors are logged |
| 6 | Popup's site switch always disabled | No tab URL without host access | Host access (needed for #2 anyway) |
| 7 | After *Reload*, stale overlays and dead connections | The old content script stayed in the page | New copy signals a takeover; the old one removes itself |
| 8 | No predictive text | Not built | Word completion at the caret (`predict.ts`): your words, your field, a common-word list, filtered by the engine's dictionary; Tab accepts, Esc dismisses; can be turned off |

There is no desktop ↔ extension link, and none is needed: the extension carries its own engine.

**Known interaction:** Edge's own *text prediction* (Settings → Languages → "Use text prediction")
can also offer a grey completion and take the Tab key. In 1 of 3 Edge runs the end-to-end test saw
Edge's completion win. Writiq's prediction can be turned off in its popup if both are wanted.

## Windows app

| # | Symptom | Cause | Fix (0.2.0) |
| --- | --- | --- | --- |
| 1 | Ctrl+Alt+W says "No text was selected"; Insert leaves the text unchanged | Windows swallows the W, so the app in front sees a lone Alt press and release and activates its menu bar (Notepad shows key tips). Writiq's synthetic Ctrl+C and Ctrl+V then go to the menu | `win.rs::mask_menu_activation` taps the unassigned VK 0xE8 while Alt or Win is still down, the documented way to cancel menu activation, before copying and before pasting. The CI test now releases Alt last, the sequence that triggers it |
| 2 | Shortcut dead after a restart | Autostart plugin present but never enabled | Enabled once on first run (marker file in the config dir); Settings shows the real state and can turn it off |
| 3 | No underlines or predictions inside other Windows apps | Not a bug: the desktop app has no inline layer. Its model is select → Ctrl+Alt+W → fix → Insert | Unchanged in 0.2. A UI Automation inline layer is recorded as a future option in [Decisions](DECISIONS.md) |

The engine inside the Windows app was confirmed working throughout (same 7 issues as the
extension on the test sentence).

## How it was verified

The browser test rig ([tools/browser-rig](../tools/browser-rig)) uses Chrome DevTools Protocol `Extensions.loadUnpacked`, the code path of the
*Load unpacked* button. Branded Chrome ignores `--load-extension`. It types
`i has went to teh store and recieve two apple ,it dont work.` into each field and counts the
underlines drawn.

| Field | 0.1.0, fresh tab | 0.1.0, already-open tab | 0.2.0 (Chrome and Edge, both cases) |
| --- | --- | --- | --- |
| textarea | 0 | 0 | 7 |
| input text / search | 0 | 0 | 7 |
| input email / password | 0 | 0 | 0 (skipped, as intended) |
| contenteditable | 7 | 0 | 7 |
| iframe contenteditable | 0 | 0 | 7 |
| shadow-DOM textarea | 7 | 0 | 7 |

Also checked: applying a fix, Esc closing the card, a prediction accepted with Tab and one
dismissed with Esc. In CI, `apps/extension/tests/extension.spec.ts` covers the same field types in
Chromium, and `scripts/windows-smoke.ps1` installs the Windows app and fixes text in Notepad with
the shortcut.
