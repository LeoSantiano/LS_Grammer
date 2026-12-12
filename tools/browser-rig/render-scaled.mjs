// Proportional downscale of an approved PNG (no cropping, no distortion), transparent background.
//   node render-scaled.mjs <browser.exe> <in.png> <out.png> <width>
import { launch } from './cdp.mjs';
import { readFile, writeFile } from 'node:fs/promises';
const [exe, input, out, width] = process.argv.slice(2);
const buf = await readFile(input);
const w0 = buf.readUInt32BE(16), h0 = buf.readUInt32BE(20);
const w = Number(width), h = Math.round(h0 * w / w0);
const html = `<html><body style="margin:0;background:transparent"><img src="data:image/png;base64,${buf.toString('base64')}" style="display:block;width:${w}px;height:${h}px"></body></html>`;
const b = await launch(exe, null);
const { result: { targetId } } = await b.send('Target.createTarget', { url: 'about:blank' });
const { result: { sessionId } } = await b.send('Target.attachToTarget', { targetId, flatten: true });
const S = (m, p) => b.send(m, p, sessionId);
await S('Page.enable');
await S('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
await S('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } });
const tree = await S('Page.getFrameTree');
await S('Page.setDocumentContent', { frameId: tree.result.frameTree.frame.id, html });
await new Promise(r => setTimeout(r, 600));
const { result } = await S('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width: w, height: h, scale: 1 } });
await writeFile(out, Buffer.from(result.data, 'base64'));
console.log('wrote', out, `${w}x${h}`); b.close(); setTimeout(() => process.exit(0), 600);
