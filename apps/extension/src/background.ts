/// <reference lib="webworker" />
// The extension's background service worker hosts Writiq's WebAssembly engine, so every tab
// shares one engine and no page ever sees it. Text arrives from the content script, is checked
// here, and the suggestions go back. Nothing is sent anywhere else: the extension's security
// policy doesn't even allow network connections.
import init, { WritiqEngine, engineVersion } from '@writiq/engine-wasm/pkg/writiq_wasm.js';
import wasmUrl from '@writiq/engine-wasm/pkg/writiq_wasm_bg.wasm?url';
import { engineConfig, loadSettings, type Request, type Status } from './shared';
import { complete } from './predict';

const MAX_CHARS = 60_000;
let enginePromise: Promise<WritiqEngine> | null = null;
let startMs = 0;

function engine(): Promise<WritiqEngine> {
  if (!enginePromise) {
    enginePromise = (async () => {
      const t0 = performance.now();
      await init({ module_or_path: new URL(wasmUrl, self.location.origin) });
      const e = new WritiqEngine(JSON.stringify(engineConfig(await loadSettings())));
      e.check('Writiq warms up its rules here.');
      startMs = Math.round(performance.now() - t0);
      return e;
    })();
    enginePromise.catch((err) => {
      console.error('[Writiq] the engine failed to start:', err);
      enginePromise = null;
    });
  }
  return enginePromise;
}

// Start compiling as soon as the worker wakes (it wakes for the first message anyway), so the
// first check of a session doesn't wait for the engine.
engine().catch(() => {});

chrome.storage.onChanged.addListener(async (changes, area) => {
  if (area !== 'local' || !changes.settings || !enginePromise) return;
  const e = await engine();
  e.setConfig(JSON.stringify(engineConfig(await loadSettings())));
});

// Declared content scripts only reach pages loaded after install. On install, update or Reload,
// add Writiq to the tabs that are already open, so nobody has to refresh every page first.
chrome.runtime.onInstalled.addListener(async () => {
  const tabs = await chrome.tabs.query({ url: ['http://*/*', 'https://*/*'] });
  await Promise.all(
    tabs.map((tab) =>
      tab.id === undefined
        ? undefined
        : chrome.scripting
            .executeScript({ target: { tabId: tab.id, allFrames: true }, files: ['content.js'] })
            .catch(() => { /* the Web Store, PDF viewer and browser pages can't be scripted */ }),
    ),
  );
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
    case 'complete': {
      const e = await engine();
      const settings = await loadSettings();
      return { word: complete(e, msg.prefix, msg.words, settings.personalWords) };
    }
    case 'status':
      await engine();
      return { version: engineVersion(), startMs } satisfies Status;
  }
}

chrome.runtime.onMessage.addListener((msg: Request, _sender, sendResponse) => {
  handle(msg).then(sendResponse, (err) => sendResponse({ error: String(err?.message ?? err) }));
  return true; // respond asynchronously
});
