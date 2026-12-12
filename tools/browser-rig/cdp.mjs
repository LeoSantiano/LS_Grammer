// CDP over --remote-debugging-pipe so Extensions.loadUnpacked (== the "Load unpacked" button) is available.
import { spawn } from 'node:child_process';
import { mkdtempSync } from 'node:fs';
import os from 'node:os'; import path from 'node:path';
export async function launch(exe, extDir) {
  const prof = mkdtempSync(path.join(os.tmpdir(), 'wq-prof-'));
  const args = ['--remote-debugging-pipe', '--enable-unsafe-extension-debugging', `--user-data-dir=${prof}`, '--no-first-run', '--no-default-browser-check', '--disable-sync', '--disable-features=msEdgeSyncConsent,EdgeSignIn', '--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows', 'about:blank'];
  const proc = spawn(exe, args, { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
  const out = proc.stdio[3], inp = proc.stdio[4];
  let id = 0, buf = ''; const pending = new Map(); const handlers = [];
  inp.on('data', d => { buf += d.toString('utf8'); let i; while ((i = buf.indexOf('\0')) >= 0) { const m = JSON.parse(buf.slice(0, i)); buf = buf.slice(i + 1);
    if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } else handlers.forEach(h => h(m)); } });
  const send = (method, params = {}, sessionId) => new Promise(r => { const i = ++id; pending.set(i, r); out.write(JSON.stringify({ id: i, method, params, sessionId }) + '\0'); });
  const ver = (await send('Browser.getVersion')).result;
  let extId = null, loadError = null;
  if (extDir) { const r = await send('Extensions.loadUnpacked', { path: extDir }); extId = r.result?.id ?? null; loadError = r.error?.message ?? null; }
  return { proc, ver: { Browser: ver.product }, send, extId, loadError, on: h => handlers.push(h), close: () => { try { send('Browser.close'); } catch {} setTimeout(() => proc.kill(), 500); } };
}
