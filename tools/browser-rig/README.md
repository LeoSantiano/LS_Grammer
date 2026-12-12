# Browser test rig (local, Windows)

Drives real, branded Chrome and Edge the way a person would. Branded Chrome ignores
`--load-extension`, so the rig starts the browser with `--remote-debugging-pipe` and loads the
extension through Chrome DevTools Protocol `Extensions.loadUnpacked`: the same code path as the
*Load unpacked* button. Each run uses a fresh temporary profile, like a clean restart. Nothing
here runs in CI; CI uses Playwright (`apps/extension/tests`).

Build the extension first: `pnpm --filter @writiq/extension build` (output in `apps/extension/dist`).

| Script | What it does |
| --- | --- |
| `loadtest.mjs <browser.exe> <extension dir>` | Loads the extension and reports whether it installed and its service worker started |
| `e2e.mjs <browser.exe> <extension dir> [fresh\|preopened]` | Types a sentence with 7 mistakes into 8 kinds of field (`site/index.html`) and counts the underlines; `preopened` opens the page before loading the extension. Set `PREDICT=1` to also test word predictions (Tab accepts, Esc dismisses) |
| `engine-harness.mjs "<text>" ...` | Runs the extension's WebAssembly engine in Node and prints every suggestion with offsets. Uses `apps/extension/dist`, or `WRITIQ_EXTENSION` |
| `shots.mjs <browser.exe> <extension dir> <out dir>` | Screenshots of the suggestion card, prediction and popup, light and dark |
| `studio-shots.mjs <browser.exe> <apps/studio/dist> <out dir>` | Screenshots of Writiq Studio, light and dark |
| `render-icons.mjs <browser.exe> <icon.png> <out.png> <size> <scale> [bg]` | Centres the unmodified brand icon on a square canvas (launcher and maskable icons) |
| `render-scaled.mjs <browser.exe> <in.png> <out.png> <width>` | Proportional downscale of brand artwork |

Examples:

```
node tools/browser-rig/e2e.mjs "C:\Program Files\Google\Chrome\Application\chrome.exe" apps/extension/dist preopened
node tools/browser-rig/e2e.mjs "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe" apps/extension/dist fresh
```
