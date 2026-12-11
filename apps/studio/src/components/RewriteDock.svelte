<script lang="ts">
  import type { Task, Tone } from '@writiq/engine-wasm';
  import Icon from './Icon.svelte';
  import Menu from './Menu.svelte';

  let {
    scope, aiReady, aiReason, busy, correctnessCount,
    onrun, onfixall, onsetupai,
  }: {
    scope: 'selection' | 'draft'; aiReady: boolean; aiReason: string; busy: boolean; correctnessCount: number;
    onrun: (t: Task) => void; onfixall: () => void; onsetupai: () => void;
  } = $props();

  const tones: { tone: Tone; label: string; hint: string }[] = [
    { tone: 'professional', label: 'Professional', hint: 'clear and businesslike' },
    { tone: 'friendly', label: 'Friendly', hint: 'warm and approachable' },
    { tone: 'confident', label: 'Confident', hint: 'direct, no hedging' },
    { tone: 'polite', label: 'Polite', hint: 'softer requests' },
    { tone: 'persuasive', label: 'Persuasive', hint: 'focused on benefits' },
    { tone: 'empathetic', label: 'Empathetic', hint: 'understanding' },
    { tone: 'formal', label: 'Formal', hint: 'official or academic' },
    { tone: 'casual', label: 'Casual', hint: 'relaxed' },
  ];
  const languages = ['Hindi', 'Spanish', 'French', 'German', 'Portuguese', 'Arabic', 'Bengali', 'Tamil', 'Telugu', 'Marathi', 'Japanese', 'Chinese (Simplified)', 'Indonesian', 'Swahili'];
  let custom = $state('');
</script>

<div class="dock" role="toolbar" aria-label="Rewrite">
  <button class="btn btn-outline fixall" onclick={onfixall} disabled={correctnessCount === 0 || busy}
    title="Apply the first suggestion for every correctness issue">
    <Icon name="check" size={16} /> Fix {correctnessCount || ''} {correctnessCount === 1 ? 'mistake' : 'mistakes'}
  </button>

  <span class="sep" aria-hidden="true"></span>

  {#if aiReady}
    <span class="scope">{scope === 'selection' ? 'Selection' : 'Whole draft'}</span>
    <button class="act" disabled={busy} onclick={() => onrun({ type: 'improve' })}>Improve</button>
    <button class="act" disabled={busy} onclick={() => onrun({ type: 'paraphrase' })}>Paraphrase</button>
    <Menu up disabled={busy}>
      {#snippet label()}Tone <Icon name="chevron" size={14} />{/snippet}
      {#snippet children(close)}
        {#each tones as t (t.tone)}
          <button role="menuitem" onclick={() => { close(); onrun({ type: 'tone', tone: t.tone }); }}>{t.label}<span class="hint">{t.hint}</span></button>
        {/each}
      {/snippet}
    </Menu>
    <button class="act" disabled={busy} onclick={() => onrun({ type: 'shorten' })}>Shorten</button>
    <Menu up disabled={busy}>
      {#snippet label()}Translate <Icon name="chevron" size={14} />{/snippet}
      {#snippet children(close)}
        <button role="menuitem" onclick={() => { close(); onrun({ type: 'toEnglish' }); }}>Into English<span class="hint">from any language or Hinglish</span></button>
        {#each languages as l (l)}
          <button role="menuitem" onclick={() => { close(); onrun({ type: 'translate', language: l }); }}>{l}</button>
        {/each}
      {/snippet}
    </Menu>
    <Menu up align="right" disabled={busy}>
      {#snippet label()}More <Icon name="chevron" size={14} />{/snippet}
      {#snippet children(close)}
        <button role="menuitem" onclick={() => { close(); onrun({ type: 'fix' }); }}>Deep grammar fix<span class="hint">AI, minimal changes</span></button>
        <button role="menuitem" onclick={() => { close(); onrun({ type: 'simplify' }); }}>Simplify<span class="hint">plain English</span></button>
        <button role="menuitem" onclick={() => { close(); onrun({ type: 'expand' }); }}>Expand</button>
        <button role="menuitem" onclick={() => { close(); onrun({ type: 'summarize', style: 'bullets' }); }}>Summarize</button>
        <button role="menuitem" onclick={() => { close(); onrun({ type: 'explain' }); }}>Explain my mistakes</button>
        <form class="custom" onsubmit={(e) => { e.preventDefault(); if (custom.trim()) { close(); onrun({ type: 'custom', instruction: custom }); } }}>
          <label for="custom-instr">Your own instruction</label>
          <input id="custom-instr" bind:value={custom} placeholder="e.g. Make it sound like a LinkedIn post" />
        </form>
      {/snippet}
    </Menu>
  {:else}
    <button class="setup" onclick={onsetupai} title={aiReason}>
      <Icon name="sparkle" size={16} /> Rewrite with local AI
    </button>
  {/if}
</div>

<style>
  .dock {
    display: flex; align-items: center; flex-wrap: wrap; gap: 0.15rem;
    padding: 0.35rem;
    background: var(--sheet);
    border-radius: 999px;
    box-shadow: var(--shadow-pop);
  }
  .fixall { padding: 0.45rem 0.9rem; }
  .sep { width: 1px; align-self: stretch; margin: 0.3rem 0.35rem; background: var(--rule); }
  .scope { font-size: 0.82rem; color: var(--ink-3); padding: 0 0.4rem 0 0.2rem; }
  .act { padding: 0.45rem 0.75rem; border-radius: 999px; font-weight: 600; color: var(--ink-2); }
  .act:hover:not([disabled]) { background: var(--indigo-wash); color: var(--ink); }
  .act[disabled] { opacity: 0.5; cursor: default; }
  .setup { display: inline-flex; align-items: center; gap: 0.4rem; padding: 0.45rem 0.9rem; border-radius: 999px; font-weight: 600; color: var(--indigo); }
  .setup:hover { background: var(--indigo-wash); }
  .custom { padding: 0.5rem 0.65rem 0.35rem; border-top: 1px solid var(--rule); margin-top: 0.3rem; }
  .custom label { display: block; font-size: 0.85rem; color: var(--ink-3); margin-bottom: 0.3rem; }
  .custom input { width: 100%; padding: 0.45rem 0.6rem; border-radius: 7px; border: 1.5px solid var(--rule); background: var(--sheet); }
</style>
