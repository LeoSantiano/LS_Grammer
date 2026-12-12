import './popup.css';
import { VARIETIES } from '@writiq/engine-wasm/types';
import { loadSettings, saveSettings, type Status } from './shared';

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

async function showStatus() {
  const box = $('status');
  const text = $('status-text');
  try {
    const s = (await chrome.runtime.sendMessage({ type: 'status' })) as Status & { error?: string };
    if (s?.error) throw new Error(s.error);
    box.className = 'status ready';
    text.textContent = 'Ready · on device';
    box.title = `Writiq engine ${s.version}`;
  } catch (err) {
    box.className = 'status error';
    text.textContent = 'Engine didn’t start';
    box.title = String((err as Error)?.message ?? err);
  }
}

async function main() {
  showStatus();
  let s = await loadSettings();
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true }).catch(() => [undefined]);
  let host = '';
  try {
    const url = tab?.url ? new URL(tab.url) : null;
    host = url && /^https?:$/.test(url.protocol) ? url.hostname : '';
  } catch {
    host = '';
  }
  const siteOn = $<HTMLInputElement>('site-on');
  $('site').textContent = host || 'browser pages (not available)';
  siteOn.disabled = !host;
  $('site').classList.toggle('na', !host);
  siteOn.checked = !!host && !s.disabledSites.includes(host);
  siteOn.onchange = async () => {
    const set = new Set(s.disabledSites);
    if (siteOn.checked) set.delete(host);
    else set.add(host);
    s = await saveSettings({ disabledSites: [...set] });
  };

  const predict = $<HTMLInputElement>('predict-on');
  predict.checked = s.predict;
  predict.onchange = async () => (s = await saveSettings({ predict: predict.checked }));

  const variety = $<HTMLSelectElement>('variety');
  for (const v of VARIETIES) variety.add(new Option(v.label, v.code));
  variety.value = s.variety;
  variety.onchange = async () => (s = await saveSettings({ variety: variety.value as typeof s.variety }));

  const local = $<HTMLButtonElement>('aud-local');
  const global = $<HTMLButtonElement>('aud-global');
  const paint = () => {
    local.classList.toggle('on', s.audience === 'local');
    global.classList.toggle('on', s.audience === 'global');
    local.setAttribute('aria-pressed', String(s.audience === 'local'));
    global.setAttribute('aria-pressed', String(s.audience === 'global'));
    $('aud-hint').textContent = s.audience === 'global' ? 'Readers from anywhere: plainer wording' : 'People who share your English';
  };
  local.onclick = async () => { s = await saveSettings({ audience: 'local' }); paint(); };
  global.onclick = async () => { s = await saveSettings({ audience: 'global' }); paint(); };
  paint();

  const strict = $<HTMLSelectElement>('strictness');
  strict.value = s.strictness;
  strict.onchange = async () => (s = await saveSettings({ strictness: strict.value as typeof s.strictness }));

  const words = () => {
    $('words').textContent = s.personalWords.length
      ? `My words: ${s.personalWords.slice(0, 10).join(', ')}${s.personalWords.length > 10 ? '…' : ''}`
      : '';
  };
  words();
  $('reset').onclick = async () => {
    s = await saveSettings({ ignored: [], personalWords: [] });
    words();
  };
}

main();
