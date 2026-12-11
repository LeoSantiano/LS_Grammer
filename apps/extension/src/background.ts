/// <reference lib="webworker" />
// The extension's background service worker hosts Writiq's WebAssembly engine, so every tab
// shares one engine and no page ever sees it. Text arrives from the content script, is checked
// here, and the suggestions go back. Nothing is sent anywhere else: the extension's security
// policy doesn't even allow network connections.
import init, { WritiqEngine, engineVersion } from '@writiq/engine-wasm/pkg/writiq_wasm.js';
import wasmUrl from '@writiq/engine-wasm/pkg/writiq_wasm_bg.wasm?url';
import { engineConfig, loadSettings, type Request } from './shared';

const MAX_CHARS = 60_000;
let enginePromise: Promise<WritiqEngine> | null = null;

function engine(): Promise<WritiqEngine> {
  if (!enginePromise) {
    enginePromise = (async () => {
      await init({ module_or_path: new URL(wasmUrl, self.location.origin) });
      const e = new WritiqEngine(JSON.stringify(engineConfig(await loadSettings())));
      e.check('Writiq warms up its rules here.');
      return e;
    })();
    enginePromise.catch(() => (enginePromise = null));
  }
  return enginePromise;
}

chrome.storage.onChanged.addListener(async (changes, area) => {
  if (area !== 'local' || !changes.settings || !enginePromise) return;
  const e = await engine();
  e.setConfig(JSON.stringify(engineConfig(await loadSettings())));
});

async function handle(msg: Request): Promise<unknown> {
  switch (msg.type) {
    case 'check': {
      const e = await engine();
      const t0 = performance.now();
      const result = JSON.parse(e.check(msg.text.slice(0, MAX_CHARS)));
      const settings = await loadSettings();
      const ignored = new Set(settings.ignored);
      result.issues = result.issues.filter((i: { id: string }) => !ignored.has(i.id));
      result.ms = Math.round(performance.now() - t0);
      return result;
    }
    case 'status':
      await engine();
      return { version: engineVersion() };
  }
}

chrome.runtime.onMessage.addListener((msg: Request, _sender, sendResponse) => {
  handle(msg).then(sendResponse, (err) => sendResponse({ error: String(err?.message ?? err) }));
  return true; // respond asynchronously
});
