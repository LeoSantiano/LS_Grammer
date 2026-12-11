<script lang="ts">
  // A small accessible popover menu.
  import type { Snippet } from 'svelte';
  let { label, children, align = 'left', up = false, disabled = false }:
    { label: Snippet; children: Snippet<[() => void]>; align?: 'left' | 'right'; up?: boolean; disabled?: boolean } = $props();
  let open = $state(false);
  let root: HTMLElement;
  let trigger: HTMLButtonElement;
  let pos = $state('');
  function close() { open = false; }
  // The popover is fixed-positioned so a scrolling toolbar (on phones) can't clip it.
  function toggle() {
    if (!open) {
      const r = trigger.getBoundingClientRect();
      const vert = up ? `bottom:${innerHeight - r.top + 6}px` : `top:${r.bottom + 6}px`;
      const horiz = align === 'right'
        ? `right:${Math.max(8, innerWidth - r.right)}px`
        : `left:${Math.max(8, Math.min(r.left, innerWidth - 236))}px`;
      pos = `${vert};${horiz}`;
    }
    open = !open;
  }
  function onwindowclick(e: MouseEvent) { if (open && !root.contains(e.target as Node)) open = false; }
  function onkey(e: KeyboardEvent) { if (e.key === 'Escape') open = false; }
</script>

<svelte:window onclick={onwindowclick} onkeydown={onkey} onresize={close} />

<div class="menu" bind:this={root}>
  <button class="trigger" bind:this={trigger} aria-haspopup="menu" aria-expanded={open} {disabled} onclick={toggle}>
    {@render label()}
  </button>
  {#if open}
    <div class="pop" role="menu" style={pos}>
      {@render children(close)}
    </div>
  {/if}
</div>

<style>
  .menu { position: relative; display: inline-flex; }
  .trigger { display: inline-flex; align-items: center; gap: 0.35rem; padding: 0.45rem 0.75rem; border-radius: 999px; font-weight: 600; color: var(--ink-2); }
  .trigger:hover:not([disabled]) { background: var(--indigo-wash); color: var(--ink); }
  .trigger[disabled] { opacity: 0.5; cursor: default; }
  .pop {
    position: fixed; z-index: 70;
    min-width: 220px; max-width: calc(100vw - 16px); max-height: 60vh; overflow: auto;
    background: var(--sheet); border-radius: var(--r-md); box-shadow: var(--shadow-pop);
    padding: 0.35rem;
  }
  .pop :global([role='menuitem']) {
    display: flex; width: 100%; align-items: baseline; gap: 0.5rem;
    padding: 0.5rem 0.65rem; border-radius: 7px; text-align: left; color: var(--ink);
  }
  .pop :global([role='menuitem']:hover), .pop :global([role='menuitem']:focus-visible) { background: var(--indigo-wash); }
  .pop :global(.hint) { color: var(--ink-3); font-size: 0.85rem; margin-left: auto; }
</style>
