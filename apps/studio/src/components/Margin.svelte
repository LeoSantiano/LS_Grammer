<script lang="ts">
  // Margin notes: each suggestion sits beside the line it concerns, like an editor's note.
  import type { Issue } from '@writiq/engine-wasm';
  import type { EditorView } from '@codemirror/view';
  import NoteCard from './NoteCard.svelte';

  let {
    view, issues, activeId, layoutTick,
    onapply, onignore, onaddword, ondisablerule, onfocus,
  }: {
    view: EditorView | null; issues: Issue[]; activeId: string | null; layoutTick: number;
    onapply: (i: Issue, r: string) => void;
    onignore: (i: Issue) => void;
    onaddword: (i: Issue) => void;
    ondisablerule: (i: Issue) => void;
    onfocus: (i: Issue) => void;
  } = $props();

  let column: HTMLElement;
  let tops = $state<Record<string, number>>({});
  let heights: Record<string, number> = {};

  const ordered = $derived([...issues].sort((a, b) => a.start - b.start));
  const compact = $derived(issues.length > 12);

  function layout() {
    if (!view || !column) return;
    const base = column.getBoundingClientRect().top;
    const next: Record<string, number> = {};
    // Desired positions.
    const desired = ordered.map((i) => {
      const c = view!.coordsAtPos(Math.min(i.start, view!.state.doc.length));
      return { id: i.id, y: c ? c.top - base - 6 : 0 };
    });
    // Measure card heights.
    for (const el of column.querySelectorAll<HTMLElement>('[data-slot]')) {
      heights[el.dataset.slot!] = el.offsetHeight;
    }
    // Keep the active note exactly at its line; push others away from it.
    const activeIndex = desired.findIndex((d) => d.id === activeId);
    let cursor = -Infinity;
    for (let k = 0; k < desired.length; k++) {
      const d = desired[k];
      const y = Math.max(d.y, cursor);
      next[d.id] = y;
      cursor = y + (heights[d.id] ?? 36) + 6;
    }
    if (activeIndex >= 0) {
      // Pull earlier notes up if the active note was pushed down.
      const target = desired[activeIndex].y;
      if (next[desired[activeIndex].id] > target) {
        next[desired[activeIndex].id] = target;
        let floor = target;
        for (let k = activeIndex - 1; k >= 0; k--) {
          const id = desired[k].id;
          const h = heights[id] ?? 36;
          if (next[id] + h + 6 > floor) next[id] = floor - h - 6;
          floor = next[id];
        }
        let c2 = target + (heights[desired[activeIndex].id] ?? 36) + 6;
        for (let k = activeIndex + 1; k < desired.length; k++) {
          const id = desired[k].id;
          next[id] = Math.max(desired[k].y, c2);
          c2 = next[id] + (heights[id] ?? 36) + 6;
        }
      }
    }
    tops = next;
  }

  $effect(() => {
    // Re-run when inputs change.
    void layoutTick; void ordered; void activeId; void compact;
    requestAnimationFrame(() => requestAnimationFrame(layout));
  });
</script>

<aside class="margin" bind:this={column} aria-label="Suggestions">
  {#each ordered as issue (issue.id + issue.start)}
    <div class="slot" data-slot={issue.id} style:top="{tops[issue.id] ?? 0}px">
      <NoteCard {issue} active={issue.id === activeId} {compact} {onapply} {onignore} {onaddword} {ondisablerule} {onfocus} />
    </div>
  {/each}
</aside>

<style>
  .margin { position: relative; min-height: 100%; }
  .slot {
    position: absolute;
    left: 0; right: 0;
    transition: top 180ms cubic-bezier(.2,.7,.2,1);
  }
</style>
