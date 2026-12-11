<script lang="ts">
  let { size = 28, wordmark = true }: { size?: number; wordmark?: boolean } = $props();
</script>

<span class="logo" style:--s="{size}px">
  <svg viewBox="0 0 32 32" width={size} height={size} aria-hidden="true">
    <rect width="32" height="32" rx="9" fill="var(--indigo)" />
    <path d="M6.5 10.5 L11 22 L15.8 13 L20.4 22" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
    <path d="M20.4 22 L26 7.5" fill="none" stroke="var(--marigold)" stroke-width="3" stroke-linecap="round" />
  </svg>
  {#if wordmark}<span class="word">writiq</span>{/if}
</span>

<style>
  .logo { display: inline-flex; align-items: center; gap: 0.5rem; }
  .word {
    font-family: var(--font-text);
    font-weight: 640;
    font-size: calc(var(--s) * 0.78);
    letter-spacing: -0.01em;
    color: var(--ink);
    line-height: 1;
  }
</style>
