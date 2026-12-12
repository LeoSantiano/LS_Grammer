// Composes launcher/maskable icons: the approved icon PNG, unmodified, centred on a plain canvas.
//   node render-icons.mjs <browser.exe> <icon.png> <out.png> <size> <scale 0-1> <background|transparent>
import { launch } from './cdp.mjs';
import { readFile, writeFile } from 'node:fs/promises';
const [exe, icon, out, size, scale, bg] = process.argv.slice(2);
const n = Number(size), s = Math.round(n * Number(scale));
const b64 = (await readFile(icon)).toString('base64');
const html = `<html><body style="margin:0;width:${n}px;height:${n}px;background:${bg === 'transparent' ? 'transparent' : bg};display:grid;place-items:center"><img src="data:image/png;base64,${b64}" style="width:${s}px;height:${s}px;object-fit:contain"></body></html>`;
const b = await launch(exe, null);
const { result: { targetId } } = await b.send('Target.createTarget', { url: 'about:blank' });
const { result: { sessionId } } = await b.send('Target.attachToTarget', { targetId, flatten: true });
const S = (m, p) => b.send(m, p, sessionId);
await S('Page.enable');
await S('Emulation.setDeviceMetricsOverride', { width: n, height: n, deviceScaleFactor: 1, mobile: false });
if (bg === 'transparent') await S('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } });
const { result: { frameId } } = await S('Page.getFrameTree').then(r => ({ result: { frameId: r.result.frameTree.frame.id } }));
await S('Page.setDocumentContent', { frameId, html });
await new Promise(r => setTimeout(r, 600));
const { result } = await S('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width: n, height: n, scale: 1 } });
await writeFile(out, Buffer.from(result.data, 'base64'));
console.log('wrote', out); b.close(); setTimeout(() => process.exit(0), 600);
