<script lang="ts">
  // Shows a rewrite as individual changes the writer can keep or drop, with the fact lock's
  // warnings first.
  import { applySegments, TASK_LABELS, type Task } from '@writiq/engine-wasm';
  import type { RewriteResult } from '../lib/rewrite';
  import Icon from './Icon.svelte';

  let {
    task, running, partial, progress, result, error, modelName,
    onapply, oncopy, onretry, ondiscard, onstop, oninsert,
  }: {
    task: Task; running: boolean; partial: string; progress: { done: number; total: number };
    result: RewriteResult | null; error: string | null; modelName: string;
    onapply: (text: string) => void; oncopy: (text: string) => void; onretry: () => void;
    ondiscard: () => void; onstop: () => void; oninsert: (text: string) => void;
  } = $props();

  let accepted = $state(new Set<number>());
  let seeded: RewriteResult | null = null;
  $effect(() => {
    if (result && result !== seeded) {
      seeded = result;
      accepted = new Set(result.segments.filter((s) => s.kind === 'change').map((s) => (s as { id: number }).id));
    }
  });

  const changeCount = $derived(result ? result.segments.filter((s) => s.kind === 'change').length : 0);
  const finalText = $derived(result ? (result.replaces ? applySegments(result.segments, accepted) : result.output) : '');
  const title = $derived(task.type === 'tone' ? `Tone: ${task.tone}` : task.type === 'translate' ? `Translate to ${task.language}` : TASK_LABELS[task.type]);

  function toggle(id: number) {
    const next = new Set(accepted);
    next.has(id) ? next.delete(id) : next.add(id);
    accepted = next;
  }
  function kindLabel(k: string) {
    return ({ number: 'Number', date: 'Date', link: 'Link', email: 'E-mail', handle: 'Handle', name: 'Name', quote: 'Quotation', code: 'Code' } as Record<string, string>)[k] ?? k;
  }
</script>

<section class="review" aria-live="polite" aria-label="Review the rewrite">
  <header>
    <div>
      <h2>{title}</h2>
      <p class="sub"><Icon name="cpu" size={14} /> {modelName}, on this device</p>
    </div>
    <button class="close" onclick={ondiscard} aria-label="Close review"><Icon name="x" /></button>
  </header>

  {#if error}
    <p class="error"><Icon name="alert" size={16} /> {error}</p>
    <div class="row"><button class="btn btn-outline" onclick={onretry}>Try again</button></div>
  {:else if running}
    <div class="stream">
      <p class="status">
        Writing{progress.total > 1 ? `, part ${Math.min(progress.done + 1, progress.total)} of ${progress.total}` : ''}…
      </p>
      <div class="out">{partial}<span class="caret" aria-hidden="true"></span></div>
      <button class="btn btn-outline" onclick={onstop}><Icon name="stop" size={14} /> Stop</button>
    </div>
  {:else if result}
    {#if !result.report.ok}
      <div class="lock" role="alert">
        <p class="lock-title"><Icon name="shield" size={16} /> Check these before you accept</p>
        <ul>
          {#each result.report.missing as f, k (k)}
            <li><b>{kindLabel(f.kind)} dropped:</b> “{f.text}” is in your text but not in the rewrite.</li>
          {/each}
          {#each result.report.added as f, k (k)}
            <li><b>{kindLabel(f.kind)} added:</b> “{f.text}” wasn't in your text.</li>
          {/each}
          {#if result.report.negationChanged}
            <li><b>Meaning:</b> a “not” or “never” may have been lost.</li>
          {/if}
        </ul>
      </div>
    {/if}

    {#if result.replaces}
      {#if changeCount === 0}
        <p class="nochange"><Icon name="check" size={16} /> No changes suggested. Your text already reads well.</p>
      {:else}
        <p class="hint">{changeCount} {changeCount === 1 ? 'change' : 'changes'}. Click a change to keep or drop it.</p>
        <div class="diff">
          {#each result.segments as s, k (k)}
            {#if s.kind === 'same'}<span>{s.text}</span>{:else}
              <button class="chg" class:off={!accepted.has(s.id)} onclick={() => toggle(s.id)}
                aria-pressed={accepted.has(s.id)}
                title={accepted.has(s.id) ? 'Keep your original wording' : 'Use the suggested wording'}>
                {#if s.old}<del>{s.old}</del>{/if}{#if s.new}<ins>{s.new}</ins>{/if}
              </button>
            {/if}
          {/each}
        </div>
      {/if}
      <div class="row">
        <button class="btn btn-primary" onclick={() => onapply(finalText)} disabled={changeCount === 0}>
          <Icon name="check" size={16} /> Apply {accepted.size === changeCount ? 'all' : `${accepted.size} of ${changeCount}`}
        </button>
        <button class="btn btn-quiet" onclick={() => oncopy(finalText)}><Icon name="copy" size={16} /> Copy</button>
        <button class="btn btn-quiet" onclick={onretry}><Icon name="undo" size={16} /> Try again</button>
      </div>
    {:else}
      <div class="out final">{result.output}</div>
      <div class="row">
        <button class="btn btn-primary" onclick={() => oninsert(result.output)}>Insert below</button>
        <button class="btn btn-quiet" onclick={() => oncopy(result.output)}><Icon name="copy" size={16} /> Copy</button>
        <button class="btn btn-quiet" onclick={onretry}>Try again</button>
      </div>
    {/if}
  {/if}
</section>

<style>
  .review {
    background: var(--sheet); border-radius: var(--r-lg); box-shadow: var(--shadow-pop);
    padding: 1rem 1.1rem 1.1rem;
  }
  header { display: flex; align-items: flex-start; justify-content: space-between; gap: 1rem; margin-bottom: 0.6rem; }
  h2 { margin: 0; font-size: 1.1rem; text-transform: none; }
  .sub { margin: 0.15rem 0 0; color: var(--ink-3); font-size: 0.85rem; display: flex; align-items: center; gap: 0.3rem; }
  .close { color: var(--ink-3); padding: 0.25rem; border-radius: 6px; }
  .close:hover { background: var(--indigo-wash); color: var(--ink); }
  .status { margin: 0 0 0.4rem; color: var(--ink-2); }
  .out {
    font-family: var(--font-text); font-size: 1rem; line-height: 1.6; white-space: pre-wrap;
    max-height: 46vh; overflow: auto; margin-bottom: 0.8rem; color: var(--ink);
  }
  .caret { display: inline-block; width: 0.5em; height: 1em; background: var(--marigold); vertical-align: -0.12em; margin-left: 1px; animation: blink 1s steps(2) infinite; }
  @keyframes blink { 50% { opacity: 0; } }
  .lock { background: var(--marigold-wash); border-radius: var(--r-md); padding: 0.6rem 0.8rem; margin-bottom: 0.8rem; }
  .lock-title { margin: 0 0 0.3rem; font-weight: 700; display: flex; align-items: center; gap: 0.35rem; color: var(--warn); }
  .lock ul { margin: 0; padding-left: 1.1rem; font-size: 0.92rem; }
  .hint { margin: 0 0 0.5rem; color: var(--ink-3); font-size: 0.88rem; }
  .diff {
    font-family: var(--font-text); font-size: 1rem; line-height: 1.75; white-space: pre-wrap;
    max-height: 50vh; overflow: auto; margin-bottom: 0.9rem;
  }
  .chg { font: inherit; display: inline; padding: 0 2px; border-radius: 4px; background: var(--w-clarity); }
  .chg del { color: var(--c-correctness); text-decoration-thickness: 1.5px; margin-right: 2px; opacity: 0.75; }
  .chg ins { color: var(--c-clarity); text-decoration: none; font-weight: 600; }
  .chg.off { background: transparent; box-shadow: inset 0 0 0 1px var(--rule); }
  .chg.off del { text-decoration: none; color: var(--ink); opacity: 1; }
  .chg.off ins { display: none; }
  .nochange { display: flex; gap: 0.4rem; align-items: center; color: var(--ok); }
  .row { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .error { color: var(--c-correctness); display: flex; gap: 0.4rem; }
</style>
