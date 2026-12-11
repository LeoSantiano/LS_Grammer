<script lang="ts">
  import type { Issue } from '@writiq/engine-wasm';
  import Icon from './Icon.svelte';

  let {
    issue, active = false, compact = false,
    onapply, onignore, onaddword, ondisablerule, onfocus,
  }: {
    issue: Issue; active?: boolean; compact?: boolean;
    onapply: (i: Issue, r: string) => void;
    onignore: (i: Issue) => void;
    onaddword: (i: Issue) => void;
    ondisablerule: (i: Issue) => void;
    onfocus: (i: Issue) => void;
  } = $props();

  let why = $state(false);
  const categoryName: Record<string, string> = {
    correctness: 'Correctness', clarity: 'Clarity', style: 'Style', audience: 'Audience',
  };
  const isSpelling = $derived(issue.kind === 'spelling' || issue.kind === 'typo');
  const shownOriginal = $derived(issue.original.length > 60 ? issue.original.slice(0, 57) + '…' : issue.original);
  function display(r: string) {
    if (r === '') return 'Remove';
    return r.trim() === '' ? '␣' : r.trim();
  }
</script>

<article
  class="note cat-{issue.category}"
  class:active
  class:compact={compact && !active}
  data-note={issue.id}
>
  <button class="head" onclick={() => onfocus(issue)} aria-expanded={active}>
    <span class="dot" aria-hidden="true"></span>
    <span class="title">{issue.title}</span>
    <span class="visually-hidden">({categoryName[issue.category]})</span>
    {#if !active && issue.replacements[0] !== undefined}
      <span class="peek">{display(issue.replacements[0])}</span>
    {/if}
  </button>

  {#if active}
    <div class="body">
      {#if issue.replacements.length > 0}
        <div class="fixes">
          {#if issue.rule !== 'writiq.LongSentence'}<s class="orig">{shownOriginal}</s>{/if}
          {#each issue.replacements as r, k (k)}
            <button class="fix" onclick={() => onapply(issue, r)} title="Replace with this">{display(r)}</button>
          {/each}
        </div>
      {/if}
      <p class="msg">{issue.message}</p>
      {#if issue.explanation}
        <button class="why" onclick={() => (why = !why)} aria-expanded={why}>
          <Icon name="book" size={15} /> {why ? 'Hide explanation' : 'Why?'}
        </button>
        {#if why}<p class="explain">{issue.explanation}</p>{/if}
      {/if}
      <div class="actions">
        <button class="act" onclick={() => onignore(issue)}>Ignore</button>
        {#if isSpelling}
          <button class="act" onclick={() => onaddword(issue)}>Add “{issue.original}” to my words</button>
        {:else}
          <button class="act" onclick={() => ondisablerule(issue)}>Turn off this check</button>
        {/if}
      </div>
    </div>
  {/if}
</article>

<style>
  .note {
    background: var(--sheet);
    border-radius: var(--r-md);
    box-shadow: 0 0 0 1px var(--rule);
    border-left: 3px solid var(--cat);
    overflow: hidden;
    transition: box-shadow 140ms ease, transform 140ms ease;
  }
  .note.active { box-shadow: var(--shadow-pop); border-left-width: 4px; }
  .head {
    display: flex; align-items: center; gap: 0.5rem;
    width: 100%;
    padding: 0.5rem 0.7rem;
    text-align: left;
  }
  .compact .head { padding: 0.35rem 0.6rem; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--cat); flex: none; }
  .title { font-weight: 700; font-size: 0.92rem; color: var(--ink); white-space: nowrap; }
  .peek {
    margin-left: auto;
    max-width: 55%;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-family: var(--font-text);
    font-size: 0.92rem;
    color: var(--cat);
  }
  .body { padding: 0 0.85rem 0.8rem; }
  .fixes { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.4rem; margin-bottom: 0.45rem; }
  .orig { font-family: var(--font-text); color: var(--ink-3); text-decoration-color: var(--cat); }
  .fix {
    font-family: var(--font-text);
    font-size: 1rem;
    padding: 0.18rem 0.6rem;
    border-radius: 7px;
    background: var(--cat-wash);
    color: var(--ink);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--cat) 35%, transparent);
  }
  .fix:hover { background: var(--cat); color: #fff; }
  .msg { margin: 0 0 0.4rem; color: var(--ink-2); font-size: 0.93rem; }
  .why { display: inline-flex; align-items: center; gap: 0.3rem; color: var(--indigo); font-weight: 600; font-size: 0.88rem; }
  .explain { margin: 0.4rem 0 0; font-size: 0.9rem; color: var(--ink-2); background: var(--indigo-wash); padding: 0.55rem 0.7rem; border-radius: var(--r-sm); }
  .actions { display: flex; flex-wrap: wrap; gap: 0.2rem 0.9rem; margin-top: 0.6rem; }
  .act { color: var(--ink-3); font-size: 0.85rem; font-weight: 600; }
  .act:hover { color: var(--ink); text-decoration: underline; }
</style>
