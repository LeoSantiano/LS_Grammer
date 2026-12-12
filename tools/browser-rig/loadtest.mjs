import { launch } from './cdp.mjs';
const [exe, ext] = process.argv.slice(2);
const b = await launch(exe, ext);
console.log(b.ver.Browser, '->', b.extId ? `LOADED id=${b.extId}` : `FAILED: ${b.loadError}`);
if (b.extId) { await new Promise(r => setTimeout(r, 2500)); const { result } = await b.send('Target.getTargets'); console.log('  targets:', result.targetInfos.filter(t => t.url.includes(b.extId)).map(t => t.type + ' ' + t.url.split('/').pop())); }
b.close(); setTimeout(() => process.exit(0), 800);
