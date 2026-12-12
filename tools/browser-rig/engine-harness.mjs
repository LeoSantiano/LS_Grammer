import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
// The built extension: apps/extension/dist (pnpm --filter @writiq/extension build), or WRITIQ_EXTENSION.
const root = process.env.WRITIQ_EXTENSION ?? path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'apps', 'extension', 'dist');
let store = {}; let listener;
globalThis.self = globalThis; globalThis.location = { origin: 'http://ext' };
globalThis.chrome = {
  storage: { local: { get: async k => ({ [k]: store[k] }), set: async o => Object.assign(store, o) }, onChanged: { addListener() {} } },
  runtime: { onMessage: { addListener: f => (listener = f) }, onInstalled: { addListener() {} } },
};
const realFetch = globalThis.fetch;
globalThis.fetch = async u => { const p = new URL(String(u)).pathname; const b = await readFile(path.join(root, p)); return new Response(b, { headers: { 'content-type': 'application/wasm' } }); };
await import(pathToFileURL(path.join(root, 'background.js')).href);
const send = msg => new Promise(r => listener(msg, {}, r));
export { send, store };
if (process.argv[2]) {
  const t0 = Date.now();
  console.log(JSON.stringify(await send({ type: 'status' })), 'init ms', Date.now() - t0);
  for (const text of process.argv.slice(2)) {
    const res = await send({ type: 'check', text });
    console.log('\nTEXT:', JSON.stringify(text), 'ms', res.ms);
    for (const i of res.issues ?? []) console.log(` [${i.start},${i.end}] js-slice=${JSON.stringify(text.slice(i.start, i.end))} orig=${JSON.stringify(i.original)} ${i.kind}/${i.category} -> ${JSON.stringify(i.replacements)} :: ${i.title}`);
    if (res.error) console.log('ERR', res.error);
  }
}
