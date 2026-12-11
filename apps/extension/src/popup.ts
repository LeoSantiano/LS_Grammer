import './popup.css';
import { VARIETIES } from '@writiq/engine-wasm/types';
import { loadSettings, saveSettings } from './shared';

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

async function main() {
  let s = await loadSettings();
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true }).catch(() => [undefined]);
  let host = '';
  try {
    host = tab?.url ? new URL(tab.url).hostname : '';
  } catch {
    host = '';
  }
  const siteOn = $<HTMLInputElement>('site-on');
  $('site').textContent = host || 'this site';
  siteOn.disabled = !host;
  siteOn.checked = !!host && !s.disabledSites.includes(host);
  siteOn.onchange = async () => {
    const set = new Set(s.disabledSites);
    if (siteOn.checked) set.delete(host);
    else set.add(host);
    s = await saveSettings({ disabledSites: [...set] });
  };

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
  };
  local.onclick = async () => { s = await saveSettings({ audience: 'local' }); paint(); };
  global.onclick = async () => { s = await saveSettings({ audience: 'global' }); paint(); };
  paint();

  const strict = $<HTMLSelectElement>('strictness');
  strict.value = s.strictness;
  strict.onchange = async () => (s = await saveSettings({ strictness: strict.value as typeof s.strictness }));

  const words = () => {
    $('words').textContent = s.personalWords.length
      ? `My words: ${s.personalWords.slice(0, 12).join(', ')}${s.personalWords.length > 12 ? '…' : ''}`
      : '';
  };
  words();
  $('reset').onclick = async () => {
    s = await saveSettings({ ignored: [], personalWords: [] });
    words();
  };
}

main();
