// Screenshots of the extension's real UI (card, ghost prediction, popup) in light and dark.
//   node shots.mjs <browser.exe> <extension dir> <out dir>
import { launch } from './cdp.mjs';
import http from 'node:http'; import { writeFile, mkdir } from 'node:fs/promises'; import path from 'node:path';
const [exe, ext, outDir] = process.argv.slice(2);
await mkdir(outDir, { recursive: true });
const PAGE = `<!doctype html><html><head><meta name="color-scheme" content="light dark"><style>
body{font:17px/1.6 Georgia,serif;margin:0;padding:48px 56px;background:Canvas;color:CanvasText}
h1{font:600 22px system-ui;margin:0 0 6px} p{font:14px system-ui;opacity:.7;margin:0 0 18px}
textarea{width:640px;height:150px;font:17px/1.6 Georgia,serif;padding:14px 16px;border:1px solid #8885;border-radius:10px;background:Canvas;color:CanvasText}
</style></head><body><h1>Reply to Priya</h1><p>An ordinary web form; Writiq adds the marks and the card.</p>
<textarea id="ta"></textarea></body></html>`;
const srv = http.createServer((q, r) => { r.setHeader('content-type', 'text/html; charset=utf-8'); r.end(PAGE); }).listen(0);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const b = await launch(exe, ext);
if (!b.extId) { console.log('load failed', b.loadError); process.exit(1); }

async function page(url, w, h) {
  const { result: { targetId } } = await b.send('Target.createTarget', { url: 'about:blank' });
  const { result: { sessionId } } = await b.send('Target.attachToTarget', { targetId, flatten: true });
  const S = (m, p) => b.send(m, p, sessionId);
  await S('Page.enable'); await S('Runtime.enable'); await S('Page.bringToFront');
  await S('Emulation.setFocusEmulationEnabled', { enabled: true });
  await S('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 2, mobile: false });
  return { S, go: async (theme) => {
    await S('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: theme }] });
    await S('Page.navigate', { url }); await sleep(1500);
  }, ev: async (e) => (await S('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result?.value,
  shot: async (name) => { const { result } = await S('Page.captureScreenshot', { format: 'png' }); await writeFile(path.join(outDir, name), Buffer.from(result.data, 'base64')); console.log('saved', name); } };
}

const site = await page(`http://127.0.0.1:${srv.address().port}/`, 820, 520);
for (const theme of ['light', 'dark']) {
  await site.go(theme);
  await site.ev(`document.getElementById('ta').focus()`); await sleep(300);
  await site.S('Input.insertText', { text: 'Hi Priya, thank you for the notes. I has went through them and i think the plan looks good. Lets meet tomorow to discuss the budget.' });
  await sleep(2500);
  await site.ev(`(()=>{const R=document.querySelector('writiq-overlay').shadowRoot; R.querySelector('.badge').click();})()`);
  await sleep(700);
  await site.shot(`extension-card-${theme}.png`);
  await site.ev(`(()=>{const e=document.getElementById('ta'); document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true})); e.focus(); e.setSelectionRange(e.value.length,e.value.length);})()`);
  await site.S('Input.insertText', { text: ' Thank you for your pat' });
  await sleep(1500);
  await site.shot(`extension-predict-${theme}.png`);
}

const popup = await page(`chrome-extension://${b.extId}/popup.html`, 340, 560);
for (const theme of ['light', 'dark']) { await popup.go(theme); await sleep(800); await popup.shot(`extension-popup-${theme}.png`); }
b.close(); srv.close(); setTimeout(() => process.exit(0), 800);
