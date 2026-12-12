// End-to-end: type into each field type, count underlines/badge drawn by Writiq, then accept a suggestion and dismiss one.
import { launch } from './cdp.mjs';
import http from 'node:http'; import { readFile } from 'node:fs/promises'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const [exe, ext, mode = 'fresh'] = process.argv.slice(2);
const srv = http.createServer(async (q, r) => { r.setHeader('content-type', 'text/html; charset=utf-8'); r.end(await readFile(path.join(here, 'site', 'index.html'))); }).listen(0);
const url = `http://127.0.0.1:${srv.address().port}/`;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const b = await launch(exe, mode === 'preopened' ? null : ext);
let sessionId;
const { result: { targetId } } = await b.send('Target.createTarget', { url });
({ result: { sessionId } } = await b.send('Target.attachToTarget', { targetId, flatten: true }));
const S = (m, p) => b.send(m, p, sessionId);
await S('Runtime.enable'); await S('Page.enable'); await S('Page.bringToFront'); await S('Emulation.setFocusEmulationEnabled', { enabled: true }); await sleep(1500);
setTimeout(() => { console.log('TIMEOUT: test did not finish in 120 s'); process.exit(3); }, 120000);
if (mode === 'preopened') { const r = await b.send('Extensions.loadUnpacked', { path: ext }); b.extId = r.result?.id; await sleep(3000); }
if (!b.extId) { console.log('extension failed to load'); process.exit(1); }
const ev = async e => (await S('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result?.value;
const overlay = `(() => { let u=0,badge='',ghost='',card=''; for (const d of [document, document.getElementById('fr').contentDocument]) { const o=d.querySelector('writiq-overlay'); if(!o?.shadowRoot) continue; const R=o.shadowRoot; u+=R.querySelectorAll('.u').length; const bd=R.querySelector('.badge'); if(bd) badge=bd.textContent||'clear'; const g=R.querySelector('.ghost'); if(g) ghost=g.textContent; const c=R.querySelector('.card strong'); if(c) card=c.textContent; } return {u,badge,ghost,card}; })()`;
const fields = [
  ['textarea', `document.getElementById('ta')`], ['input[text]', `document.getElementById('in')`], ['input[search]', `document.getElementById('se')`],
  ['input[email] (skip)', `document.getElementById('em')`], ['input[password] (skip)', `document.getElementById('pw')`],
  ['contenteditable', `document.getElementById('ce')`], ['iframe contenteditable', `document.getElementById('fr').contentDocument.getElementById('ce')`],
  ['shadow-DOM textarea', `document.getElementById('host').shadowRoot.getElementById('sta')`],
];
const text = 'i has went to teh store and recieve two apple ,it dont work.';
const val = sel => `(()=>{const e=${sel}; return 'value' in e && e.tagName!=='DIV' ? e.value : e.innerText})()`;
const rows = [];
for (const [name, sel] of fields) {
  await ev(`(${sel}).focus()`); await sleep(150);
  await S('Input.insertText', { text }); await sleep(1600);
  const st = await ev(overlay);
  rows.push({ field: name, underlines: st.u, badge: st.badge });
  await ev(`(${sel}).blur()`); await sleep(250);
}
console.log(`${b.ver.Browser}  mode=${mode}`); console.table(rows);
// Accept/dismiss flow on the textarea: click the badge -> card -> click first replacement.
await ev(`document.getElementById('ta').focus()`); await sleep(1200);
const before = await ev(val(`document.getElementById('ta')`));
const clicked = await ev(`(()=>{const R=document.querySelector('writiq-overlay')?.shadowRoot; const bd=R?.querySelector('.badge'); if(!bd) return 'no badge'; bd.click(); const rep=R.querySelector('.card .rep'); if(!rep) return 'no card'; const t=R.querySelector('.card strong').textContent+' -> '+rep.textContent; rep.click(); return t; })()`);
await sleep(1500);
const after = await ev(val(`document.getElementById('ta')`));
const dismiss = await ev(`(()=>{const R=document.querySelector('writiq-overlay')?.shadowRoot; R?.querySelector('.badge')?.click(); const had=!!R?.querySelector('.card'); document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true})); return had && !R.querySelector('.card') ? 'card closed by Esc' : 'n/a'; })()`);
console.log('accept:', clicked, '\n  before:', JSON.stringify(before), '\n  after: ', JSON.stringify(after), '\ndismiss:', dismiss);
if (process.env.PREDICT) {
  await ev(`(()=>{const e=document.getElementById('ta'); e.focus(); e.value=''; e.dispatchEvent(new Event('input',{bubbles:true}))})()`); await sleep(400);
  await S('Input.insertText', { text: 'Thank you for your patience. Please let me know if you have any questions. Thank you for your ' }); await sleep(300);
  await S('Input.insertText', { text: 'qu' }); await sleep(900);
  const g = await ev(overlay);
  await S('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 }); await S('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 }); await sleep(500);
  console.log('predict: ghost=', JSON.stringify(g.ghost), ' after Tab ->', JSON.stringify((await ev(val(`document.getElementById('ta')`))).slice(-30)));
  await S('Input.insertText', { text: ' Plea' }); await sleep(900); const g2 = await ev(overlay);
  await S('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 }); await sleep(300);
  console.log('predict: ghost=', JSON.stringify(g2.ghost), ' after Esc ghost=', JSON.stringify((await ev(overlay)).ghost));
}
b.close(); srv.close(); setTimeout(() => process.exit(0), 800);
