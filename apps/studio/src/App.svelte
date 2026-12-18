<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { EditorView } from '@codemirror/view';
  import { version as studioVersion } from '../package.json';
  import {
    VARIETIES, type Issue, type Insights, type RuleDescription, type Task, type Variety,
  } from '@writiq/engine-wasm';
  import { getEngine } from './lib/engine';
  import { settings, saveSettings, applyTheme } from './lib/settings.svelte';
  import { drafts, currentDraft, ensureDraft, updateDraft, newDraft, draftTitle } from './lib/drafts.svelte';
  import { createEditor, showIssues, issueField, setEditorText } from './lib/editor';
  import { ai, type AiStatus } from './lib/ai';
  import { runTask, type RewriteResult } from './lib/rewrite';
  import { copyText, saveTextFile, isTauri, tauriInvoke } from './lib/platform';
  import { checkWindowsUpdate, windowsReleasePage, type UpdateStatus } from './lib/updates';
  import { SAMPLE } from './lib/sample';
  import Logo from './components/Logo.svelte';
  import Icon from './components/Icon.svelte';
  import Margin from './components/Margin.svelte';
  import NoteCard from './components/NoteCard.svelte';
  import RewriteDock from './components/RewriteDock.svelte';
  import ReviewPanel from './components/ReviewPanel.svelte';
  import InsightsPanel from './components/InsightsPanel.svelte';
  import Settings from './components/Settings.svelte';
  import Onboarding from './components/Onboarding.svelte';
  import Drafts from './components/Drafts.svelte';

  const engine = getEngine($state.snapshot(settings.engine));

  let onboarded = $state(settings.onboarded);
  let editorHost: HTMLElement | undefined = $state();
  let view: EditorView | null = $state(null);
  let text = $state('');
  let issues = $state<Issue[]>([]);
  let activeId = $state<string | null>(null);
  let varietyHint = $state<Variety | null>(null);
  let hintDismissed = $state(false);
  let foreignCount = $state(0);
  let lastCheckMs = $state<number | null>(null);
  let engineReady = $state(false);
  const appVersion = isTauri
    ? import('@tauri-apps/api/app').then(({ getVersion }) => getVersion()).catch(() => studioVersion)
    : Promise.resolve(studioVersion);
  let version = $state(studioVersion);
  let updateStatus = $state<UpdateStatus>('idle');
  let dismissedUpdate = $state<string | null>(null);
  let layoutTick = $state(0);
  let selection = $state({ from: 0, to: 0 });
  let rules = $state<RuleDescription[]>([]);

  let panel = $state<'notes' | 'insights' | 'review'>('notes');
  let insights = $state<Insights | null>(null);
  let settingsOpen = $state(false);
  let draftsOpen = $state(false);
  let toast = $state<string | null>(null);

  let aiStatus = $state<AiStatus | null>(null);
  const aiModel = $derived(aiStatus?.models.find((m) => m.id === aiStatus?.active && m.installed) ?? null);
  const aiReady = $derived(!!aiStatus?.supported && !!aiModel);

  let rw = $state<{
    task: Task; range: { from: number; to: number }; running: boolean; partial: string;
    progress: { done: number; total: number }; result: RewriteResult | null; error: string | null;
  } | null>(null);

  const counts = $derived.by(() => {
    const c = { correctness: 0, clarity: 0, style: 0, audience: 0 };
    for (const i of issues) c[i.category]++;
    return c;
  });
  const activeIssue = $derived(issues.find((i) => i.id === activeId) ?? null);
  const title = $derived.by(() => { const d = currentDraft(); return d ? draftTitle(d) : 'Untitled draft'; });
  const scope = $derived(selection.to > selection.from ? 'selection' : 'draft');

  // ---- checking ---------------------------------------------------------------------------
  let checkTimer: ReturnType<typeof setTimeout> | undefined;
  let checkSeq = 0;
  function scheduleCheck(delay = 220) {
    clearTimeout(checkTimer);
    checkTimer = setTimeout(runCheck, delay);
  }
  async function runCheck() {
    const seq = ++checkSeq;
    const snapshot = text;
    const t0 = performance.now();
    const result = await engine.check(snapshot);
    if (seq !== checkSeq || snapshot !== text) return;
    lastCheckMs = Math.max(1, Math.round(performance.now() - t0));
    const ignored = new Set(settings.ignored);
    issues = result.issues
      .filter((i) => !ignored.has(i.id))
      .map((i, k) => ({ ...i, fp: i.id, id: `${i.id}-${i.start}-${k}` }) as Issue & { fp: string });
    if (activeId && !issues.some((i) => i.id === activeId)) activeId = null;
    varietyHint = result.varietyHint ?? null;
    foreignCount = result.foreignSpans.length;
    if (view) showIssues(view, issues, activeId);
    layoutTick++;
    if (panel === 'insights') refreshInsights();
  }
  async function refreshInsights() {
    insights = await engine.insights(text);
  }

  function liveIssue(id: string): Issue | null {
    if (!view) return null;
    return view.state.field(issueField).issues.find((i) => i.id === id) ?? null;
  }

  // ---- editor ------------------------------------------------------------------------------
  function mountEditor(initial: string) {
    if (!editorHost) return;
    view?.destroy();
    text = initial;
    view = createEditor(editorHost, initial, {
      onChange: (t) => {
        text = t;
        updateDraft(drafts.currentId!, t);
        scheduleCheck();
        layoutTick++;
      },
      onIssueClick: (id) => focusIssue(id, false),
      onSelection: (from, to) => (selection = { from, to }),
    });
    scheduleCheck(0);
  }

  function openDraft(id: string) {
    drafts.currentId = id;
    draftsOpen = false;
    const d = ensureDraft();
    issues = [];
    activeId = null;
    hintDismissed = false;
    if (view) {
      setEditorText(view, d.text);
      view.focus();
    }
  }

  // ---- suggestion actions ------------------------------------------------------------------
  function focusIssue(id: string, scroll = true) {
    activeId = id;
    panel = rw ? panel : 'notes';
    if (view) {
      showIssues(view, view.state.field(issueField).issues, activeId);
      const live = liveIssue(id);
      if (scroll && live) {
        view.dispatch({ selection: { anchor: live.start, head: live.end }, scrollIntoView: true });
      }
    }
    layoutTick++;
  }

  function applyFix(issue: Issue, replacement: string) {
    if (!view) return;
    const live = liveIssue(issue.id) ?? issue;
    const current = view.state.sliceDoc(live.start, live.end);
    if (current !== issue.original) return; // text changed underneath; wait for the next check
    view.dispatch({ changes: { from: live.start, to: live.end, insert: replacement }, userEvent: 'input.writiq' });
    issues = issues.filter((i) => i.id !== issue.id);
    const next = issues.find((i) => i.start >= live.start);
    activeId = next?.id ?? null;
    view.focus();
  }

  function fixAll() {
    if (!view) return;
    const live = view.state.field(issueField).issues.filter(
      (i) => i.category === 'correctness' && i.replacements.length > 0 && view!.state.sliceDoc(i.start, i.end) === i.original,
    );
    if (!live.length) return;
    view.dispatch({
      changes: live.map((i) => ({ from: i.start, to: i.end, insert: i.replacements[0] })),
      userEvent: 'input.writiq',
    });
    view.focus();
    showToast(`Fixed ${live.length} ${live.length === 1 ? 'mistake' : 'mistakes'}. Press Ctrl+Z to undo.`);
  }

  function ignore(issue: Issue) {
    const fp = (issue as Issue & { fp?: string }).fp ?? issue.id;
    settings.ignored = [...settings.ignored, fp];
    saveSettings();
    issues = issues.filter((i) => (i as Issue & { fp?: string }).fp !== fp);
    if (view) showIssues(view, issues, null);
    activeId = null;
  }

  async function updateEngineConfig() {
    saveSettings();
    await engine.setConfig($state.snapshot(settings.engine));
    scheduleCheck(0);
  }

  function addWord(issue: Issue) {
    settings.engine.personalWords = [...new Set([...settings.engine.personalWords, issue.original])].sort();
    activeId = null;
    updateEngineConfig();
    showToast(`Added “${issue.original}” to your words.`);
  }

  function disableRule(issue: Issue) {
    settings.engine.disabledRules = [...new Set([...settings.engine.disabledRules, issue.rule])];
    activeId = null;
    updateEngineConfig();
    showToast(`Turned off “${issue.title}”. You can turn it back on in Settings.`);
  }

  function switchVariety(v: Variety) {
    settings.engine.variety = v;
    hintDismissed = true;
    updateEngineConfig();
  }

  // ---- rewriting ---------------------------------------------------------------------------
  async function runRewrite(task: Task) {
    if (!view || !aiModel) return;
    const sel = view.state.selection.main;
    const range = sel.to > sel.from ? { from: sel.from, to: sel.to } : { from: 0, to: view.state.doc.length };
    const original = view.state.sliceDoc(range.from, range.to);
    if (!original.trim()) {
      showToast('Write or select some text first.');
      return;
    }
    rw = { task, range, running: true, partial: '', progress: { done: 0, total: 1 }, result: null, error: null };
    panel = 'review';
    try {
      const result = await runTask(task, original, settings.engine.variety, aiModel, (partial, done, total) => {
        if (rw) rw = { ...rw, partial, progress: { done, total } };
      });
      if (rw) rw = { ...rw, running: false, result };
    } catch (e) {
      if (rw) rw = { ...rw, running: false, error: String((e as Error).message ?? e) };
    }
  }

  function applyRewrite(output: string) {
    if (!view || !rw?.result) return;
    const { from, to } = rw.range;
    const original = rw.result.original;
    let start = from;
    if (view.state.sliceDoc(from, to) !== original) {
      const idx = view.state.doc.toString().indexOf(original);
      if (idx < 0) {
        rw = { ...rw, error: 'Your text changed while Writiq was rewriting it. Copy the result instead, or try again.' };
        return;
      }
      start = idx;
    }
    view.dispatch({ changes: { from: start, to: start + original.length, insert: output }, userEvent: 'input.writiq' });
    closeRewrite();
    view.focus();
    showToast('Applied. Press Ctrl+Z to undo.');
  }

  function insertBelow(output: string) {
    if (!view || !rw) return;
    const at = rw.range.to;
    view.dispatch({ changes: { from: at, insert: `\n\n${output}` }, userEvent: 'input.writiq' });
    closeRewrite();
  }

  function closeRewrite() {
    if (rw?.running) ai.stop();
    rw = null;
    panel = 'notes';
    layoutTick++;
  }

  async function refreshAi() {
    aiStatus = await ai.status();
    if (aiStatus.supported && settings.aiModel && aiStatus.active !== settings.aiModel) {
      const m = aiStatus.models.find((x) => x.id === settings.aiModel && x.installed);
      if (m) {
        await ai.activate(m.id);
        aiStatus = await ai.status();
      }
    }
  }

  // ---- misc --------------------------------------------------------------------------------
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  function showToast(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 3600);
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'F8' && issues.length) {
      e.preventDefault();
      const sorted = [...issues].sort((a, b) => a.start - b.start);
      const idx = sorted.findIndex((i) => i.id === activeId);
      const next = e.shiftKey ? sorted[(idx - 1 + sorted.length) % sorted.length] : sorted[(idx + 1) % sorted.length];
      focusIssue(next.id);
    } else if (e.key === 'Enter' && e.altKey && activeIssue?.replacements.length) {
      e.preventDefault();
      applyFix(activeIssue, activeIssue.replacements[0]);
    } else if (e.key === 'Escape' && activeId) {
      activeId = null;
      if (view) showIssues(view, view.state.field(issueField).issues, null);
    }
  }

  async function start(sample: boolean) {
    onboarded = true;
    await engine.setConfig($state.snapshot(settings.engine));
    if (sample) newDraft(SAMPLE);
    await tick();
    mountEditor(ensureDraft().text);
  }

  async function checkForUpdate() {
    if (!isTauri || updateStatus === 'checking') return;
    updateStatus = 'checking';
    try {
      const newer = await checkWindowsUpdate(await appVersion);
      updateStatus = newer ? { version: newer } : 'current';
    } catch {
      updateStatus = 'failed';
    }
  }

  onMount(() => {
    applyTheme();
    matchMedia('(prefers-color-scheme: dark)').addEventListener('change', applyTheme);
    appVersion.then((v) => { version = v; });
    if (isTauri && settings.automaticUpdateChecks) void checkForUpdate();
    engine.version.then(() => { engineReady = true; });
    engine.rules().then((r) => (rules = r));
    refreshAi();
    // The desktop app registers its default shortcut; switch to the writer's choice if different.
    if (isTauri && settings.hotkey !== 'Ctrl+Alt+W') {
      tauriInvoke('set_hotkey', { shortcut: settings.hotkey }).catch(() => {});
    }
    if (onboarded) mountEditor(ensureDraft().text);
    document.fonts?.ready.then(() => layoutTick++);
  });

  $effect(() => {
    if (!editorHost) return;
    const ro = new ResizeObserver(() => layoutTick++);
    ro.observe(editorHost);
    return () => ro.disconnect();
  });

  $effect(() => {
    if (panel === 'insights') refreshInsights();
  });
</script>

<svelte:window onkeydown={onKey} />

{#if !onboarded}
  <Onboarding ondone={start} />
{:else}
  <div class="app">
    <header class="bar">
      <button class="icon-btn" onclick={() => (draftsOpen = true)} aria-label="Drafts" title="Drafts"><Icon name="drafts" /></button>
      <Logo size={26} />
      <span class="doc-title" title="Current draft">{title}</span>
      <span class="spacer"></span>
      <span class="private" title="Writiq checks your writing on this device. Nothing is uploaded.">
        <Icon name="shield" size={16} /> On this device
      </span>
      <label class="variety">
        <span class="visually-hidden">Your English</span>
        <select bind:value={settings.engine.variety} onchange={updateEngineConfig}>
          {#each VARIETIES as v (v.code)}<option value={v.code}>{v.label}</option>{/each}
        </select>
      </label>
      <div class="seg" role="group" aria-label="Audience">
        <button class:on={settings.engine.audience === 'local'} aria-pressed={settings.engine.audience === 'local'}
          onclick={() => { settings.engine.audience = 'local'; updateEngineConfig(); }} title="Readers who share your English">Local</button>
        <button class:on={settings.engine.audience === 'global'} aria-pressed={settings.engine.audience === 'global'}
          onclick={() => { settings.engine.audience = 'global'; updateEngineConfig(); }} title="Readers around the world"><Icon name="globe" size={15} /> Global</button>
      </div>
      <button class="icon-btn" class:on={panel === 'insights'} onclick={() => (panel = panel === 'insights' ? 'notes' : 'insights')} aria-label="Insights" title="Insights"><Icon name="chart" /></button>
      <button class="icon-btn" onclick={() => (settingsOpen = true)} aria-label="Settings" title="Settings"><Icon name="settings" /></button>
    </header>

    {#if settings.automaticUpdateChecks && typeof updateStatus === 'object' && dismissedUpdate !== updateStatus.version}
      {@const offeredVersion = updateStatus.version}
      <div class="banner" role="status">
        Writiq {offeredVersion} is available.
        <a class="link" href={windowsReleasePage(offeredVersion)}>View update</a>
        <button class="link quiet" onclick={() => (dismissedUpdate = offeredVersion)}>Dismiss</button>
      </div>
    {/if}

    {#if varietyHint && !hintDismissed}
      <div class="banner" role="status">
        This draft uses {VARIETIES.find((v) => v.code === varietyHint)?.label.replace(' English', '')} spelling.
        <button class="link" onclick={() => switchVariety(varietyHint!)}>Switch to {VARIETIES.find((v) => v.code === varietyHint)?.label}</button>
        <button class="link quiet" onclick={() => (hintDismissed = true)}>Keep {VARIETIES.find((v) => v.code === settings.engine.variety)?.label}</button>
      </div>
    {/if}

    <div class="desk">
      <div class="page">
        <main class="sheet" aria-label="Draft">
          <div class="editor" bind:this={editorHost}></div>
          <footer class="status">
            <span>{text.trim() ? text.trim().split(/\s+/).length.toLocaleString() : 0} words</span>
            {#if !engineReady}
              <span>Preparing Writiq…</span>
            {:else if issues.length === 0 && text.trim()}
              <span class="good"><Icon name="check" size={14} /> No suggestions</span>
            {:else}
              <span class="tally">
                {#each (['correctness', 'clarity', 'style', 'audience'] as const) as c (c)}
                  {#if counts[c]}<span class="cat-{c}"><i></i>{counts[c]} {c}</span>{/if}
                {/each}
              </span>
            {/if}
            {#if foreignCount}<span title="Sentences in other languages are left as they are">{foreignCount} in another language</span>{/if}
            {#if lastCheckMs !== null}<span class="quiet">Checked locally in {lastCheckMs} ms</span>{/if}
          </footer>
        </main>

        <div class="side">
          {#if panel === 'review' && rw}
            <div class="sticky">
              <ReviewPanel task={rw.task} running={rw.running} partial={rw.partial} progress={rw.progress}
                result={rw.result} error={rw.error} modelName={aiModel?.name ?? 'Local model'}
                onapply={applyRewrite} oncopy={(t) => { copyText(t); showToast('Copied.'); }}
                onretry={() => rw && runRewrite(rw.task)} ondiscard={closeRewrite} onstop={() => ai.stop()} oninsert={insertBelow} />
            </div>
          {:else if panel === 'insights'}
            <div class="sticky"><InsightsPanel {insights} /></div>
          {:else}
            <Margin {view} {issues} {activeId} {layoutTick}
              onapply={applyFix} onignore={ignore} onaddword={addWord} ondisablerule={disableRule}
              onfocus={(i) => focusIssue(i.id)} />
          {/if}
        </div>
      </div>
    </div>

    {#if activeIssue && panel === 'notes'}
      <div class="sheet-note">
        <NoteCard issue={activeIssue} active onapply={applyFix} onignore={ignore} onaddword={addWord} ondisablerule={disableRule} onfocus={() => {}} />
      </div>
    {/if}

    <div class="dock-wrap">
      <RewriteDock {scope} {aiReady} aiReason={aiStatus?.reason ?? ''} busy={!!rw?.running}
        correctnessCount={counts.correctness}
        onrun={runRewrite} onfixall={fixAll} onsetupai={() => (settingsOpen = true)} />
      {#if !isTauri}
        <button class="icon-btn export" title="Download this draft as a text file" aria-label="Download draft"
          onclick={() => saveTextFile(`${title.replace(/[^\w\s-]/g, '').trim() || 'draft'}.txt`, text)}>
          <Icon name="save" />
        </button>
      {/if}
    </div>

    {#if toast}<div class="toast" role="status">{toast}</div>{/if}
  </div>

  <Drafts bind:open={draftsOpen} onselect={openDraft} />
  <Settings bind:open={settingsOpen} bind:aiStatus {rules} onaichange={refreshAi} {version}
    {updateStatus} oncheckupdate={checkForUpdate} />
{/if}

<style>
  .app { min-height: 100vh; display: flex; flex-direction: column; }
  .bar {
    position: sticky; top: 0; z-index: 20;
    display: flex; align-items: center; gap: 0.6rem;
    padding: 0.55rem 1rem;
    background: color-mix(in srgb, var(--desk) 88%, transparent);
    backdrop-filter: blur(8px);
  }
  .doc-title { color: var(--ink-2); max-width: 30ch; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; padding-left: 0.6rem; border-left: 1px solid var(--rule); }
  .spacer { flex: 1; }
  .private { display: inline-flex; align-items: center; gap: 0.35rem; color: var(--ok); font-weight: 600; font-size: 0.88rem; padding: 0.3rem 0.65rem; border-radius: 99px; background: color-mix(in srgb, var(--ok) 10%, transparent); }
  .variety select { padding: 0.4rem 0.6rem; border-radius: 99px; border: 1.5px solid var(--rule); background: var(--sheet); font-weight: 600; }
  .seg { display: inline-flex; padding: 3px; border-radius: 99px; background: var(--sheet); box-shadow: inset 0 0 0 1.5px var(--rule); }
  .seg button { display: inline-flex; align-items: center; gap: 0.3rem; padding: 0.3rem 0.7rem; border-radius: 99px; font-weight: 600; color: var(--ink-3); }
  .seg button.on { background: var(--indigo); color: #fff; }
  :global([data-theme='dark']) .seg button.on { color: var(--on-brand); }
  .icon-btn { display: inline-flex; padding: 0.45rem; border-radius: 10px; color: var(--ink-2); }
  .icon-btn:hover, .icon-btn.on { background: var(--indigo-wash); color: var(--indigo); }

  .banner { margin: 0 auto; width: min(1180px, 96vw); padding: 0.55rem 1rem; border-radius: var(--r-md); background: var(--marigold-wash); color: var(--ink); display: flex; gap: 0.8rem; align-items: center; flex-wrap: wrap; }
  .link { color: var(--indigo); font-weight: 700; text-decoration: underline; text-underline-offset: 3px; }
  .link.quiet { color: var(--ink-3); font-weight: 600; }

  .desk { flex: 1; padding: 1.2rem 1rem 7rem; }
  .page {
    position: relative;
    margin: 0 auto;
    width: min(1180px, 100%);
    display: grid;
    grid-template-columns: minmax(0, 1fr) 330px;
    gap: 1.4rem;
    align-items: start;
  }
  .sheet {
    background: var(--sheet);
    border-radius: 4px;
    box-shadow: var(--shadow-sheet);
    min-height: calc(100vh - 170px);
    display: flex; flex-direction: column;
  }
  .editor { flex: 1; padding: 3.2rem clamp(1.2rem, 6vw, 4.5rem) 2rem; }
  .side { position: relative; min-height: 100%; }
  .sticky { position: sticky; top: 4.2rem; max-height: calc(100vh - 4.2rem - 5.5rem); overflow-y: auto; border-radius: var(--r-lg); }

  .status {
    display: flex; flex-wrap: wrap; gap: 0.5rem 1.2rem; align-items: center;
    padding: 0.7rem clamp(1.2rem, 6vw, 4.5rem) 1rem;
    color: var(--ink-3); font-size: 0.85rem; border-top: 1px solid var(--rule);
  }
  .status .good { color: var(--ok); display: inline-flex; gap: 0.3rem; align-items: center; }
  .tally { display: inline-flex; gap: 0.9rem; }
  .tally span { display: inline-flex; align-items: center; gap: 0.35rem; }
  .tally i { width: 8px; height: 8px; border-radius: 50%; background: var(--cat); }
  .status .quiet { margin-left: auto; }

  .dock-wrap { position: fixed; z-index: 30; left: 0; right: 0; bottom: 1.1rem; display: flex; justify-content: center; gap: 0.5rem; align-items: center; padding: 0 2vw; pointer-events: none; }
  .dock-wrap > :global(*) { pointer-events: auto; }
  .export { background: var(--sheet); box-shadow: var(--shadow-pop); border-radius: 999px; padding: 0.6rem; }
  .toast { position: fixed; z-index: 60; left: 50%; bottom: 5.4rem; transform: translateX(-50%); width: max-content; max-width: 90vw; background: var(--ink); color: var(--sheet); padding: 0.6rem 1rem; border-radius: 99px; font-weight: 600; box-shadow: var(--shadow-pop); }

  .sheet-note { display: none; }

  /* The writer's text. */
  .editor :global(.cm-editor) { font-family: var(--font-text); font-size: var(--text-size); line-height: var(--text-leading); color: var(--ink); background: transparent; }
  .editor :global(.cm-editor.cm-focused) { outline: none; }
  .editor :global(.cm-scroller) { font-family: inherit; line-height: inherit; }
  .editor :global(.cm-content) { max-width: var(--measure); margin: 0 auto; padding: 0; caret-color: var(--indigo); }
  .editor :global(.cm-line) { padding: 0; }
  .editor :global(.cm-placeholder) { color: var(--ink-3); font-style: italic; }
  .editor :global(.cm-selectionBackground), .editor :global(.cm-editor.cm-focused .cm-selectionBackground) { background: color-mix(in srgb, var(--indigo) 20%, transparent) !important; }
  .editor :global(.cm-cursor) { border-left: 2px solid var(--indigo); }
  .editor :global(.wq-issue) {
    text-decoration: underline;
    text-decoration-color: var(--cat);
    text-decoration-thickness: 2px;
    text-underline-offset: 4px;
    cursor: pointer;
    border-radius: 2px;
  }
  .editor :global(.wq-issue.cat-style) { text-decoration-style: dotted; text-decoration-thickness: 2.5px; }
  .editor :global(.wq-issue.cat-audience) { text-decoration-style: dashed; }
  .editor :global(.wq-issue.wq-sentence) { text-decoration: none; background: linear-gradient(transparent 92%, color-mix(in srgb, var(--cat) 35%, transparent) 92%); }
  .editor :global(.wq-issue.is-active) { background: var(--cat-wash); box-shadow: 0 0 0 2px var(--cat-wash); }

  @media (max-width: 1080px) {
    .page { grid-template-columns: 1fr; }
    .side :global(.margin) { display: none; }
    .sticky { position: static; }
    .sheet-note { display: block; position: fixed; z-index: 35; left: 50%; transform: translateX(-50%); bottom: 5.2rem; width: min(520px, 94vw); }
    .doc-title, .private { display: none; }
  }
  @media (max-width: 720px) {
    .bar { gap: 0.3rem; padding: 0.5rem; }
    .variety, .seg { display: none; }
    .desk { padding: 0 0 7rem; }
    .sheet { border-radius: 0; min-height: calc(100vh - 7rem); }
    .editor { padding: 1.4rem 1.2rem 1.2rem; }
    .status { padding: 0.6rem 1.2rem 0.8rem; }
    .status .quiet { display: none; }
    .dock-wrap { bottom: 0; padding: 0; justify-content: stretch; }
    .dock-wrap :global(.dock) { flex: 1; flex-wrap: nowrap; overflow-x: auto; border-radius: 0; scrollbar-width: none; padding: 0.45rem 0.5rem calc(0.45rem + env(safe-area-inset-bottom)); }
    .dock-wrap :global(.dock > *) { flex-shrink: 0; }
    .export { display: none; }
    .sheet-note { bottom: 4.2rem; }
    .toast { bottom: 4.4rem; }
  }
</style>
