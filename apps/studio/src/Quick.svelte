<script lang="ts">
  // The fix-anywhere panel. On Windows it opens over any app when the writer presses the
  // Writiq shortcut: the selected text arrives here, gets checked, and goes back into the app
  // with one keystroke. In a browser it works as a paste-in checker.
  import { onMount } from 'svelte';
  import type { EditorView } from '@codemirror/view';
  import type { Issue, Task } from '@writiq/engine-wasm';
  import { getEngine } from './lib/engine';
  import { settings, saveSettings, applyTheme } from './lib/settings.svelte';
  import { createEditor, showIssues, issueField, setEditorText } from './lib/editor';
  import { ai, type AiStatus } from './lib/ai';
  import { runTask, type RewriteResult } from './lib/rewrite';
  import { isTauri, tauriInvoke, tauriListen, copyText } from './lib/platform';
  import Logo from './components/Logo.svelte';
  import Icon from './components/Icon.svelte';
  import NoteCard from './components/NoteCard.svelte';
  import ReviewPanel from './components/ReviewPanel.svelte';
  import Menu from './components/Menu.svelte';

  type Incoming = { text: string; app: string | null; captured: boolean; pasteBack: boolean };

  const engine = getEngine($state.snapshot(settings.engine));
  let host: HTMLElement | undefined = $state();
  let view: EditorView | null = null;
  let text = $state('');
  let source = $state<Incoming | null>(null);
  let issues = $state<Issue[]>([]);
  let activeId = $state<string | null>(null);
  let checked = $state(false);
  let aiStatus = $state<AiStatus | null>(null);
  let toast = $state<string | null>(null);
  const aiModel = $derived(aiStatus?.models.find((m) => m.id === aiStatus?.active && m.installed) ?? null);
  let rw = $state<{ task: Task; running: boolean; partial: string; progress: { done: number; total: number }; result: RewriteResult | null; error: string | null } | null>(null);

  const correctness = $derived(issues.filter((i) => i.category === 'correctness' && i.replacements.length).length);
  const ordered = $derived([...issues].sort((a, b) => a.start - b.start));

  let timer: ReturnType<typeof setTimeout> | undefined;
  let seq = 0;
  function schedule(delay = 180) {
    clearTimeout(timer);
    timer = setTimeout(check, delay);
  }
  async function check() {
    const mine = ++seq;
    const snapshot = text;
    const r = await engine.check(snapshot);
    if (mine !== seq || snapshot !== text) return;
    const ignored = new Set(settings.ignored);
    issues = r.issues.filter((i) => !ignored.has(i.id)).map((i, k) => ({ ...i, fp: i.id, id: `${i.id}-${i.start}-${k}` }));
    if (activeId && !issues.some((i) => i.id === activeId)) activeId = null;
    if (!activeId && issues.length) activeId = ordered[0]?.id ?? null;
    if (view) showIssues(view, issues, activeId);
    checked = true;
  }

  function live(id: string) {
    return view?.state.field(issueField).issues.find((i) => i.id === id) ?? null;
  }

  function focusIssue(id: string) {
    activeId = id;
    if (!view) return;
    showIssues(view, view.state.field(issueField).issues, id);
    const l = live(id);
    if (l) view.dispatch({ selection: { anchor: l.start, head: l.end }, scrollIntoView: true });
  }

  function applyFix(issue: Issue, replacement: string) {
    if (!view) return;
    const l = live(issue.id) ?? issue;
    if (view.state.sliceDoc(l.start, l.end) !== issue.original) return;
    view.dispatch({ changes: { from: l.start, to: l.end, insert: replacement }, userEvent: 'input.writiq' });
    issues = issues.filter((i) => i.id !== issue.id);
    activeId = ordered.find((i) => i.start >= l.start)?.id ?? ordered[0]?.id ?? null;
  }

  function fixAll() {
    if (!view) return;
    const fixes = view.state.field(issueField).issues.filter(
      (i) => i.category === 'correctness' && i.replacements.length && view!.state.sliceDoc(i.start, i.end) === i.original,
    );
    if (!fixes.length) return;
    view.dispatch({ changes: fixes.map((i) => ({ from: i.start, to: i.end, insert: i.replacements[0] })), userEvent: 'input.writiq' });
    view.focus();
    flash(`Fixed ${fixes.length}. Ctrl+Z undoes it.`);
  }

  function ignore(issue: Issue) {
    const fp = (issue as Issue & { fp?: string }).fp ?? issue.id;
    settings.ignored = [...settings.ignored, fp];
    saveSettings();
    issues = issues.filter((i) => (i as Issue & { fp?: string }).fp !== fp);
    activeId = ordered[0]?.id ?? null;
    if (view) showIssues(view, issues, activeId);
  }
  async function addWord(issue: Issue) {
    settings.engine.personalWords = [...new Set([...settings.engine.personalWords, issue.original])].sort();
    saveSettings();
    await engine.setConfig($state.snapshot(settings.engine));
    schedule(0);
  }
  async function disableRule(issue: Issue) {
    settings.engine.disabledRules = [...new Set([...settings.engine.disabledRules, issue.rule])];
    saveSettings();
    await engine.setConfig($state.snapshot(settings.engine));
    schedule(0);
  }

  async function rewrite(task: Task) {
    if (!aiModel || !text.trim()) return;
    rw = { task, running: true, partial: '', progress: { done: 0, total: 1 }, result: null, error: null };
    try {
      const result = await runTask(task, text, settings.engine.variety, aiModel, (partial, done, total) => {
        if (rw) rw = { ...rw, partial, progress: { done, total } };
      });
      if (rw) rw = { ...rw, running: false, result };
    } catch (e) {
      if (rw) rw = { ...rw, running: false, error: String((e as Error).message ?? e) };
    }
  }
  function acceptRewrite(output: string) {
    if (!view || !rw?.result) return;
    if (rw.result.replaces) {
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: output }, userEvent: 'input.writiq' });
    } else {
      view.dispatch({ changes: { from: view.state.doc.length, insert: `\n\n${output}` }, userEvent: 'input.writiq' });
    }
    rw = null;
  }
  function closeRewrite() {
    if (rw?.running) ai.stop();
    rw = null;
  }

  async function commit() {
    const out = view?.state.doc.toString() ?? text;
    if (isTauri) {
      await tauriInvoke('quick_commit', { text: out });
    } else {
      await copyText(out);
      flash('Copied. Paste it where you were writing.');
    }
  }
  async function copyOut() {
    await copyText(view?.state.doc.toString() ?? text);
    flash('Copied.');
  }
  async function cancel() {
    if (isTauri) await tauriInvoke('quick_close');
  }

  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  function flash(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 2800);
  }

  function receive(incoming: Incoming) {
    source = incoming;
    rw = null;
    issues = [];
    activeId = null;
    checked = false;
    text = incoming.text;
    if (view) {
      setEditorText(view, incoming.text);
      view.dispatch({ selection: { anchor: incoming.text.length } });
      requestAnimationFrame(() => view?.focus());
    }
    schedule(0);
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      if (rw?.result && !rw.running) return;
      commit();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      if (rw) closeRewrite();
      else cancel();
    } else if (e.key === 'F8' && ordered.length) {
      e.preventDefault();
      const idx = ordered.findIndex((i) => i.id === activeId);
      const next = e.shiftKey ? ordered[(idx - 1 + ordered.length) % ordered.length] : ordered[(idx + 1) % ordered.length];
      focusIssue(next.id);
    } else if (e.key === 'Enter' && e.altKey) {
      const a = issues.find((i) => i.id === activeId);
      if (a?.replacements.length) {
        e.preventDefault();
        applyFix(a, a.replacements[0]);
      }
    }
  }

  onMount(() => {
    applyTheme();
    engine.setConfig($state.snapshot(settings.engine));
    view = createEditor(host!, '', {
      placeholder: isTauri
        ? 'Select text in any app and press your Writiq shortcut, or type here…'
        : 'Paste text to check it…',
      onChange: (t) => { text = t; schedule(); },
      onIssueClick: (id) => focusIssue(id),
      onSelection: () => {},
    });
    view.focus();
    ai.status().then((s) => (aiStatus = s));
    const unlisten: Array<() => void> = [];
    if (isTauri) {
      tauriListen<Incoming>('quick://text', receive).then((u) => unlisten.push(u));
      tauriInvoke<Incoming | null>('quick_pending').then((p) => p && receive(p));
      // Settings may have changed in the main window since this panel was created.
      const onFocus = () => {
        view?.focus();
        engine.setConfig($state.snapshot(settings.engine));
        ai.status().then((s) => (aiStatus = s));
      };
      window.addEventListener('focus', onFocus);
      unlisten.push(() => window.removeEventListener('focus', onFocus));
    }
    return () => unlisten.forEach((u) => u());
  });
</script>

<svelte:window onkeydown={onKey} />

<div class="quick">
  <header data-tauri-drag-region>
    <Logo size={22} wordmark={false} />
    <span class="where" data-tauri-drag-region>
      {#if source?.app}From {source.app}{:else}Quick fix{/if}
    </span>
    <span class="private" title="Checked on this device. Nothing is uploaded."><Icon name="shield" size={14} /> On this device</span>
    {#if isTauri}
      <button class="icon" onclick={cancel} aria-label="Close" title="Close (Esc)"><Icon name="x" size={18} /></button>
    {/if}
  </header>

  {#if source?.pasteBack && !source.captured}
    <p class="hint">No text was selected, so Writiq will insert what you write here at your cursor.</p>
  {/if}

  <div class="editor" bind:this={host}></div>

  <section class="notes" aria-label="Suggestions">
    {#if rw}
      <ReviewPanel task={rw.task} running={rw.running} partial={rw.partial} progress={rw.progress}
        result={rw.result} error={rw.error} modelName={aiModel?.name ?? 'Local model'}
        onapply={acceptRewrite} oncopy={(t) => { copyText(t); flash('Copied.'); }}
        onretry={() => rw && rewrite(rw.task)} ondiscard={closeRewrite} onstop={() => ai.stop()} oninsert={acceptRewrite} />
    {:else if !text.trim()}
      <p class="empty">Suggestions appear here.</p>
    {:else if checked && ordered.length === 0}
      <p class="empty good"><Icon name="check" size={16} /> Looks good. Press Ctrl+Enter to put it back.</p>
    {:else}
      {#each ordered as issue (issue.id)}
        <NoteCard {issue} active={issue.id === activeId} compact
          onapply={applyFix} onignore={ignore} onaddword={addWord} ondisablerule={disableRule}
          onfocus={(i) => focusIssue(i.id)} />
      {/each}
    {/if}
  </section>

  <footer>
    <button class="btn btn-outline" onclick={fixAll} disabled={!correctness || !!rw}>
      <Icon name="check" size={16} /> Fix {correctness || ''}
    </button>
    {#if aiModel}
      <Menu up disabled={!!rw?.running || !text.trim()}>
        {#snippet label()}<Icon name="sparkle" size={16} /> Rewrite <Icon name="chevron" size={14} />{/snippet}
        {#snippet children(close)}
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'improve' }); }}>Improve</button>
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'fix' }); }}>Deep grammar fix</button>
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'shorten' }); }}>Shorten</button>
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'tone', tone: 'professional' }); }}>Professional</button>
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'tone', tone: 'friendly' }); }}>Friendly</button>
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'tone', tone: 'polite' }); }}>Polite</button>
          <button role="menuitem" onclick={() => { close(); rewrite({ type: 'toEnglish' }); }}>Into English</button>
        {/snippet}
      </Menu>
    {/if}
    <span class="spacer"></span>
    {#if isTauri && source?.pasteBack}
      <button class="btn btn-ghost" onclick={copyOut} title="Copy the text">Copy</button>
      <button class="btn btn-primary" onclick={commit} title="Put the text back into the app (Ctrl+Enter)">
        {source?.captured === false ? 'Insert' : 'Replace'} <kbd>Ctrl+Enter</kbd>
      </button>
    {:else}
      <button class="btn btn-primary" onclick={commit} title="Ctrl+Enter">Copy text <kbd>Ctrl+Enter</kbd></button>
    {/if}
  </footer>

  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
</div>

<style>
  :global(html.quick), :global(html.quick body) { height: 100%; overflow: hidden; background: var(--sheet); }
  .quick { height: 100vh; display: flex; flex-direction: column; }
  header { display: flex; align-items: center; gap: 0.55rem; padding: 0.55rem 0.7rem 0.45rem 0.9rem; border-bottom: 1px solid var(--rule); user-select: none; }
  .where { flex: 1; font-weight: 700; color: var(--ink); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .private { display: inline-flex; gap: 0.3rem; align-items: center; color: var(--ok); font-size: 0.8rem; font-weight: 600; }
  .icon { display: inline-flex; padding: 0.3rem; border-radius: 8px; color: var(--ink-3); }
  .icon:hover { background: var(--indigo-wash); color: var(--ink); }
  .hint { margin: 0; padding: 0.45rem 0.9rem; background: var(--marigold-wash); font-size: 0.85rem; }
  .editor { flex: 0 1 auto; min-height: 5.5rem; max-height: 45%; overflow: auto; padding: 0.8rem 1rem; border-bottom: 1px solid var(--rule); }
  .notes { flex: 1; min-height: 0; overflow: auto; padding: 0.6rem 0.7rem; display: flex; flex-direction: column; gap: 0.45rem; background: var(--desk); }
  .notes > :global(*) { flex-shrink: 0; }
  .empty { margin: auto; color: var(--ink-3); display: inline-flex; gap: 0.35rem; align-items: center; }
  .empty.good { color: var(--ok); font-weight: 600; }
  footer { display: flex; align-items: center; gap: 0.4rem; padding: 0.55rem 0.7rem; border-top: 1px solid var(--rule); }
  .spacer { flex: 1; }
  kbd { font: inherit; font-size: 0.75rem; opacity: 0.75; margin-left: 0.35rem; }
  .toast { position: fixed; left: 50%; bottom: 4rem; transform: translateX(-50%); background: var(--ink); color: var(--sheet); padding: 0.45rem 0.85rem; border-radius: 99px; font-weight: 600; font-size: 0.9rem; }

  .editor :global(.cm-editor) { font-family: var(--font-text); font-size: 17px; line-height: 1.6; color: var(--ink); }
  .editor :global(.cm-editor.cm-focused) { outline: none; }
  .editor :global(.cm-scroller) { font-family: inherit; line-height: inherit; }
  .editor :global(.cm-content) { padding: 0; caret-color: var(--indigo); }
  .editor :global(.cm-placeholder) { color: var(--ink-3); font-style: italic; }
  .editor :global(.wq-issue) { text-decoration: underline; text-decoration-color: var(--cat); text-decoration-thickness: 2px; text-underline-offset: 4px; cursor: pointer; }
  .editor :global(.wq-issue.cat-style) { text-decoration-style: dotted; }
  .editor :global(.wq-issue.cat-audience) { text-decoration-style: dashed; }
  .editor :global(.wq-issue.wq-sentence) { text-decoration: none; background: linear-gradient(transparent 92%, color-mix(in srgb, var(--cat) 35%, transparent) 92%); }
  .editor :global(.wq-issue.is-active) { background: var(--cat-wash); }
</style>
