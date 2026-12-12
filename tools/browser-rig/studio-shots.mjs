// Screenshots of the built Studio (web build = the desktop app's UI): main editor with marks, a
// card, and the quick panel, in light and dark.
//   node studio-shots.mjs <browser.exe> <studio dist> <out dir>
import { launch } from './cdp.mjs';
import http from 'node:http'; import { readFile, writeFile, mkdir } from 'node:fs/promises'; import path from 'node:path';
const [exe, dist, outDir] = process.argv.slice(2);
await mkdir(outDir, { recursive: true });
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.json': 'application/json', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer(async (q, r) => {
  const p = decodeURIComponent(new URL(q.url, 'http://x').pathname);
  const f = path.join(dist, p === '/' ? 'index.html' : p);
  try { const data = await readFile(f); r.setHeader('content-type', types[path.extname(f)] ?? 'application/octet-stream'); r.end(data); } catch { r.statusCode = 404; r.end(); }
}).listen(0);
const base = `http://127.0.0.1:${srv.address().port}`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const b = await launch(exe, null);
const { result: { targetId } } = await b.send('Target.createTarget', { url: 'about:blank' });
const { result: { sessionId } } = await b.send('Target.attachToTarget', { targetId, flatten: true });
const S = (m, p) => b.send(m, p, sessionId);
await S('Page.enable'); await S('Runtime.enable'); await S('Page.bringToFront');
await S('Emulation.setFocusEmulationEnabled', { enabled: true });
const ev = async (e) => (await S('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result?.value;
const shot = async (name) => { const { result } = await S('Page.captureScreenshot', { format: 'png' }); await writeFile(path.join(outDir, name), Buffer.from(result.data, 'base64')); console.log('saved', name); };
const TEXT = 'Hi Priya,\n\nThank you for the notes. I has went through them and i think the plan looks good, but the budget section is a little bit too long and could be more shorter. Lets meet tomorow to discuss the the next steps.\n\nBest,\nSam';

for (const theme of ['light', 'dark']) {
  await S('Emulation.setDeviceMetricsOverride', { width: 1280, height: 820, deviceScaleFactor: 1, mobile: false });
  await S('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: theme }] });
  await S('Page.navigate', { url: `${base}/` }); await sleep(1500);
  // Skip onboarding with defaults, set the theme, and load sample text through the editor.
  await ev(`(()=>{const s=JSON.parse(localStorage.getItem('writiq.settings.v1')||'{}'); localStorage.setItem('writiq.settings.v1', JSON.stringify({...s, onboarded:true, theme:'${theme}'})); })()`);
  await S('Page.reload'); await sleep(2500);
  await shot(`studio-onboarding-or-home-${theme}.png`);
  const hasEditor = await ev(`!!document.querySelector('.cm-content')`);
  if (hasEditor) {
    await ev(`document.querySelector('.cm-content').focus()`);
    await S('Input.insertText', { text: TEXT }); await sleep(3500);
    await shot(`studio-editor-${theme}.png`);
  }
  await S('Emulation.setDeviceMetricsOverride', { width: 520, height: 560, deviceScaleFactor: 1, mobile: false });
  await S('Page.navigate', { url: `${base}/quick.html` }); await sleep(2000);
  await shot(`studio-quick-${theme}.png`);
}
b.close(); srv.close(); setTimeout(() => process.exit(0), 800);
