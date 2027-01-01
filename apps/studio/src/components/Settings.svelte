<script lang="ts">
  import { VARIETIES, type Category, type RuleDescription } from '@writiq/engine-wasm';
  import { settings, saveSettings, resetAll, applyTheme } from '../lib/settings.svelte';
  import { isTauri, tauriInvoke } from '../lib/platform';
  import type { AiStatus } from '../lib/ai';
  import { windowsReleasePage, type UpdateStatus } from '../lib/updates';
  import ModelManager from './ModelManager.svelte';
  import Icon from './Icon.svelte';

  let { open = $bindable(), aiStatus = $bindable(), rules, onaichange, version, updateStatus, oncheckupdate }:
    { open: boolean; aiStatus: AiStatus | null; rules: RuleDescription[]; onaichange: () => void; version: string;
      updateStatus: UpdateStatus; oncheckupdate: () => void } = $props();

  let dialog: HTMLDialogElement;
  let newWord = $state('');
  $effect(() => {
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  });

  const categories: { id: Category; label: string; desc: string }[] = [
    { id: 'correctness', label: 'Correctness', desc: 'Spelling, grammar and punctuation' },
    { id: 'clarity', label: 'Clarity', desc: 'Wordy phrases, redundancy, long sentences' },
    { id: 'style', label: 'Style', desc: 'Matters of taste (Thorough mode only)' },
    { id: 'audience', label: 'Audience', desc: 'Regional expressions, for a global audience' },
  ];

  function save() { saveSettings(); applyTheme(); }
  function toggleCategory(c: Category, on: boolean) {
    const s = new Set(settings.engine.disabledCategories);
    on ? s.delete(c) : s.add(c);
    settings.engine.disabledCategories = [...s];
    save();
  }
  function addWord() {
    const w = newWord.trim();
    if (w && !settings.engine.personalWords.includes(w)) settings.engine.personalWords = [...settings.engine.personalWords, w].sort();
    newWord = '';
    save();
  }
  function removeWord(w: string) { settings.engine.personalWords = settings.engine.personalWords.filter((x) => x !== w); save(); }
  function enableRule(id: string) { settings.engine.disabledRules = settings.engine.disabledRules.filter((x) => x !== id); save(); }
  const ruleTitle = (id: string) => rules.find((r) => r.id === id)?.title ?? id;

  let desktopError = $state('');
  // Show whether Writiq really starts with Windows (it turns this on at first run).
  $effect(() => {
    if (open && isTauri) tauriInvoke<boolean>('launch_at_login').then((on) => { settings.launchAtLogin = on; }).catch(() => {});
  });
  async function setLaunch(on: boolean) {
    desktopError = '';
    try {
      if (isTauri) await tauriInvoke('set_launch_at_login', { enabled: on });
      settings.launchAtLogin = on; save();
    } catch (e) {
      desktopError = `Couldn't change starting with Windows: ${e}`;
    }
  }
  async function setHotkey(h: string) {
    desktopError = '';
    try {
      if (isTauri) await tauriInvoke('set_hotkey', { shortcut: h });
      settings.hotkey = h; save();
    } catch (e) {
      desktopError = String(e);
    }
  }
  function exportData() {
    const blob = new Blob([JSON.stringify({ settings, drafts: JSON.parse(localStorage.getItem('writiq.drafts.v1') ?? '[]') }, null, 2)], { type: 'application/json' });
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = 'writiq-data.json'; a.click();
  }
</script>

<dialog bind:this={dialog} onclose={() => (open = false)} aria-labelledby="settings-title">
  <header>
    <h2 id="settings-title">Settings</h2>
    <button class="close" onclick={() => (open = false)} aria-label="Close settings"><Icon name="x" /></button>
  </header>
  <div class="scroll">
    <section>
      <h3>Your English</h3>
      <div class="cards">
        {#each VARIETIES as v (v.code)}
          <label class="card" class:on={settings.engine.variety === v.code}>
            <input type="radio" name="variety" value={v.code} bind:group={settings.engine.variety} onchange={save} />
            <b>{v.label}</b><span>{v.region}</span>
          </label>
        {/each}
      </div>
    </section>

    <section>
      <h3>Who reads your writing?</h3>
      <div class="cards two">
        <label class="card" class:on={settings.engine.audience === 'local'}>
          <input type="radio" name="aud" value="local" bind:group={settings.engine.audience} onchange={save} />
          <b>People who share my English</b><span>Expressions from your own English are never flagged.</span>
        </label>
        <label class="card" class:on={settings.engine.audience === 'global'}>
          <input type="radio" name="aud" value="global" bind:group={settings.engine.audience} onchange={save} />
          <b>Readers around the world</b><span>Writiq notes expressions that may not travel, with alternatives.</span>
        </label>
      </div>
    </section>

    <section>
      <h3>How much advice</h3>
      <div class="cards three">
        {#each [['relaxed', 'Relaxed', 'Only mistakes'], ['balanced', 'Balanced', 'Mistakes and clarity'], ['thorough', 'Thorough', 'Everything, including style']] as [id, label, desc] (id)}
          <label class="card" class:on={settings.engine.strictness === id}>
            <input type="radio" name="strict" value={id} bind:group={settings.engine.strictness} onchange={save} />
            <b>{label}</b><span>{desc}</span>
          </label>
        {/each}
      </div>
      <div class="toggles">
        {#each categories as c (c.id)}
          <label class="toggle cat-{c.id}">
            <input type="checkbox" checked={!settings.engine.disabledCategories.includes(c.id)} onchange={(e) => toggleCategory(c.id, e.currentTarget.checked)} />
            <span class="sw" aria-hidden="true"></span>
            <span><b>{c.label}</b> <span class="muted">{c.desc}</span></span>
          </label>
        {/each}
        <label class="toggle">
          <input type="checkbox" bind:checked={settings.engine.respectOtherLanguages} onchange={save} />
          <span class="sw" aria-hidden="true"></span>
          <span><b>Leave other languages alone</b> <span class="muted">Don't flag sentences in Hindi, Hinglish, Spanish and so on</span></span>
        </label>
      </div>
    </section>

    <section>
      <h3>My words</h3>
      <p class="muted">Names, terms and words from other languages that Writiq should accept.</p>
      <form class="add" onsubmit={(e) => { e.preventDefault(); addWord(); }}>
        <input bind:value={newWord} placeholder="Add a word" aria-label="Add a word" />
        <button class="btn btn-outline" type="submit"><Icon name="plus" size={16} /> Add</button>
      </form>
      {#if settings.engine.personalWords.length}
        <ul class="words">
          {#each settings.engine.personalWords as w (w)}
            <li>{w}<button onclick={() => removeWord(w)} aria-label="Remove {w}"><Icon name="x" size={14} /></button></li>
          {/each}
        </ul>
      {/if}
      {#if settings.engine.disabledRules.length}
        <h4>Checks you turned off</h4>
        <ul class="words">
          {#each settings.engine.disabledRules as r (r)}
            <li>{ruleTitle(r)}<button onclick={() => enableRule(r)} aria-label="Turn {ruleTitle(r)} back on"><Icon name="undo" size={14} /></button></li>
          {/each}
        </ul>
      {/if}
    </section>

    <section>
      <h3>Local AI</h3>
      <ModelManager bind:status={aiStatus} onchange={onaichange} />
    </section>

    <section>
      <h3>Appearance</h3>
      <div class="grid">
        <label>Theme
          <select bind:value={settings.theme} onchange={save}>
            <option value="system">Match my system</option><option value="light">Light</option><option value="dark">Dark</option>
          </select>
        </label>
        <label>Writing font
          <select bind:value={settings.editorFont} onchange={save}>
            <option value="serif">Literata (serif)</option><option value="sans">Atkinson Hyperlegible (sans)</option>
          </select>
        </label>
        <label>Text size
          <input type="range" min="15" max="26" bind:value={settings.textSize} oninput={save} />
        </label>
      </div>
    </section>

    {#if isTauri}
      <section>
        <h3>Writing in other apps</h3>
        <p class="muted">Select text in any app and press the shortcut. Writiq opens beside it; choose Replace to put the corrected text back.</p>
        <div class="grid">
          <label>Shortcut
            <select value={settings.hotkey} onchange={(e) => setHotkey(e.currentTarget.value)}>
              {#each ['Ctrl+Alt+W', 'Ctrl+Shift+Y', 'Ctrl+Alt+G', 'Alt+Shift+W'] as h (h)}<option value={h}>{h}</option>{/each}
            </select>
          </label>
          <label class="toggle">
            <input type="checkbox" checked={settings.launchAtLogin} onchange={(e) => setLaunch(e.currentTarget.checked)} />
            <span class="sw" aria-hidden="true"></span><span><b>Start with Windows</b></span>
          </label>
        </div>
        {#if desktopError}<p class="error" role="alert">{desktopError}</p>{/if}
      </section>
      <section>
        <h3>Updates</h3>
        <label class="toggle">
          <input type="checkbox" checked={settings.automaticUpdateChecks} onchange={(event) => {
            settings.automaticUpdateChecks = event.currentTarget.checked;
            saveSettings();
            if (settings.automaticUpdateChecks) oncheckupdate();
          }} />
          <span class="sw" aria-hidden="true"></span><span><b>Check GitHub for updates at startup</b></span>
        </label>
        <div class="row">
          <button class="btn btn-outline" onclick={oncheckupdate} disabled={updateStatus === 'checking'}>
            {updateStatus === 'checking' ? 'Checking…' : 'Check for updates'}
          </button>
          {#if typeof updateStatus === 'object'}
            <a class="btn btn-outline" href={windowsReleasePage(updateStatus.version)}>Download Writiq {updateStatus.version}</a>
          {/if}
        </div>
        {#if updateStatus === 'current'}
          <p class="muted" role="status">No newer Windows release is available.</p>
        {:else if updateStatus === 'failed'}
          <p class="error" role="status">Couldn’t check for updates. Try again when you’re online.</p>
        {/if}
      </section>
    {/if}

    <section>
      <h3>Privacy</h3>
      <p class="muted">
        Writiq checks your writing on this device. It has no account, no analytics and no tracking, and it never
        uploads your text. {isTauri ? 'Writiq connects to GitHub for update checks and downloads local AI models when you ask.' : 'Writiq downloads local AI models when you ask.'}
        Your drafts and settings are stored on this device only.
      </p>
      <div class="row">
        <button class="btn btn-outline" onclick={exportData}><Icon name="save" size={16} /> Export my data</button>
        <button class="btn btn-quiet danger" onclick={() => { if (confirm('Delete all drafts and settings on this device?')) resetAll(); }}><Icon name="trash" size={16} /> Delete all my data</button>
      </div>
    </section>
    <p class="about">Writiq {version}. Free and open source under the Apache 2.0 licence.</p>
  </div>
</dialog>

<style>
  dialog {
    width: min(760px, 94vw); max-height: 88vh; padding: 0; border: 0; border-radius: var(--r-lg);
    background: var(--sheet); color: var(--ink); box-shadow: var(--shadow-pop);
  }
  dialog::backdrop { background: rgba(20, 22, 45, 0.45); backdrop-filter: blur(2px); }
  header { display: flex; justify-content: space-between; align-items: center; padding: 1rem 1.4rem 0.6rem; border-bottom: 1px solid var(--rule); }
  h2 { margin: 0; font-size: 1.25rem; }
  .close { color: var(--ink-3); padding: 0.3rem; border-radius: 6px; }
  .scroll { overflow: auto; max-height: calc(88vh - 60px); padding: 0.4rem 1.4rem 1.4rem; }
  section { padding: 1rem 0; border-bottom: 1px solid var(--rule); }
  h3 { margin: 0 0 0.6rem; font-size: 1.02rem; }
  h4 { margin: 1rem 0 0.4rem; font-size: 0.95rem; }
  .muted { color: var(--ink-2); margin: 0 0 0.7rem; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 0.5rem; }
  .cards.two { grid-template-columns: 1fr 1fr; }
  .cards.three { grid-template-columns: repeat(3, 1fr); }
  .card { display: flex; flex-direction: column; gap: 0.15rem; padding: 0.7rem 0.8rem; border-radius: var(--r-md); box-shadow: inset 0 0 0 1.5px var(--rule); cursor: pointer; }
  .card.on { box-shadow: inset 0 0 0 2px var(--indigo); background: var(--indigo-wash); }
  .card input { position: absolute; opacity: 0; pointer-events: none; }
  .card:has(input:focus-visible) { outline: 2.5px solid var(--marigold); outline-offset: 2px; }
  .card span { color: var(--ink-2); font-size: 0.88rem; }
  .toggles { display: grid; gap: 0.5rem; margin-top: 0.9rem; }
  .toggle { display: flex; align-items: center; gap: 0.6rem; cursor: pointer; }
  .toggle input { position: absolute; opacity: 0; }
  .sw { width: 34px; height: 20px; border-radius: 99px; background: var(--rule); position: relative; flex: none; transition: background 120ms; }
  .sw::after { content: ''; position: absolute; top: 3px; left: 3px; width: 14px; height: 14px; border-radius: 50%; background: #fff; transition: transform 120ms; }
  .toggle input:checked + .sw { background: var(--cat, var(--indigo)); }
  .toggle input:checked + .sw::after { transform: translateX(14px); }
  .toggle input:focus-visible + .sw { outline: 2.5px solid var(--marigold); outline-offset: 2px; }
  .add { display: flex; gap: 0.5rem; }
  .add input, select { padding: 0.45rem 0.65rem; border-radius: 8px; border: 1.5px solid var(--rule); background: var(--sheet); }
  .add input { flex: 1; }
  .words { list-style: none; padding: 0; margin: 0.6rem 0 0; display: flex; flex-wrap: wrap; gap: 0.35rem; }
  .words li { display: inline-flex; align-items: center; gap: 0.3rem; padding: 0.2rem 0.3rem 0.2rem 0.65rem; border-radius: 99px; background: var(--indigo-wash); }
  .words button { color: var(--ink-3); display: inline-flex; padding: 0.15rem; border-radius: 50%; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0.8rem; align-items: end; }
  .grid label:not(.toggle) { display: flex; flex-direction: column; gap: 0.3rem; color: var(--ink-2); font-size: 0.9rem; }
  .row { display: flex; gap: 0.5rem; flex-wrap: wrap; }
  .danger { color: var(--c-correctness); }
  .about { color: var(--ink-3); font-size: 0.85rem; margin: 1rem 0 0; }
  @media (max-width: 600px) { .cards.two, .cards.three { grid-template-columns: 1fr; } }
  .error { color: var(--c-correctness); font-weight: 600; margin: 0.5rem 0 0; }
</style>
