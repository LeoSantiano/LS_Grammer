<script lang="ts">
  import { drafts, newDraft, deleteDraft, draftTitle } from '../lib/drafts.svelte';
  import { openTextFile } from '../lib/platform';
  import Icon from './Icon.svelte';

  let { open = $bindable(), onselect }: { open: boolean; onselect: (id: string) => void } = $props();
  const sorted = $derived([...drafts.list].sort((a, b) => b.updated - a.updated));
  const when = (t: number) => new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(t);

  async function importFile() {
    const f = await openTextFile();
    if (!f) return;
    const d = newDraft(f.text);
    onselect(d.id);
  }
</script>

{#if open}
  <nav class="drawer" aria-label="Drafts">
    <div class="top">
      <h2>Drafts</h2>
      <button class="close" onclick={() => (open = false)} aria-label="Close drafts"><Icon name="x" /></button>
    </div>
    <div class="row">
      <button class="btn btn-primary" onclick={() => { const d = newDraft(); onselect(d.id); }}><Icon name="plus" size={16} /> New draft</button>
      <button class="btn btn-quiet" onclick={importFile}><Icon name="open" size={16} /> Open file</button>
    </div>
    <ul>
      {#each sorted as d (d.id)}
        <li class:current={d.id === drafts.currentId}>
          <button class="pick" onclick={() => onselect(d.id)}>
            <span class="t">{draftTitle(d)}</span>
            <span class="w">{when(d.updated)}</span>
          </button>
          <button class="del" onclick={() => deleteDraft(d.id)} aria-label="Delete {draftTitle(d)}"><Icon name="trash" size={16} /></button>
        </li>
      {/each}
    </ul>
    <p class="fine">Drafts are saved on this device only.</p>
  </nav>
{/if}

<style>
  .drawer {
    position: fixed; z-index: 40; top: 0; left: 0; bottom: 0; width: min(340px, 90vw);
    background: var(--sheet); box-shadow: var(--shadow-pop); padding: 1rem; display: flex; flex-direction: column; gap: 0.8rem;
  }
  .top { display: flex; justify-content: space-between; align-items: center; }
  h2 { margin: 0; font-size: 1.1rem; }
  .close { color: var(--ink-3); padding: 0.3rem; border-radius: 6px; }
  .row { display: flex; gap: 0.3rem; flex-wrap: wrap; }
  ul { list-style: none; padding: 0; margin: 0; overflow: auto; flex: 1; }
  li { display: flex; align-items: center; border-radius: var(--r-md); }
  li.current { background: var(--indigo-wash); }
  .pick { flex: 1; text-align: left; padding: 0.55rem 0.7rem; display: flex; flex-direction: column; min-width: 0; }
  .t { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .w { color: var(--ink-3); font-size: 0.82rem; }
  .del { color: var(--ink-3); padding: 0.4rem; border-radius: 6px; }
  .del:hover { color: var(--c-correctness); }
  .fine { color: var(--ink-3); font-size: 0.85rem; margin: 0; }
</style>
