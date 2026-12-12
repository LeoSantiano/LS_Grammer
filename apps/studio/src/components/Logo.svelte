<script lang="ts">
  // The approved Writiq artwork, used as supplied (packages/design/brand): the full-colour file on
  // light surfaces, the reversed file on dark. Never redrawn or recoloured here.
  // `size` is the rendered height in px; width follows the artwork's own proportions.
  let { size = 28, wordmark = true }: { size?: number; wordmark?: boolean } = $props();
  const kind = $derived(wordmark ? 'wordmark' : 'symbol');
</script>

<span class="logo" style:--h="{size}px">
  <img class="on-light" src="./brand/Writiq-{kind}-color.svg" alt="Writiq" />
  <img class="on-dark" src="./brand/Writiq-{kind}-reverse.svg" alt="Writiq" />
</span>

<style>
  .logo { display: inline-flex; align-items: center; height: var(--h); }
  img { height: var(--h); width: auto; display: block; }
  .on-dark { display: none; }
  :global([data-theme='dark']) .on-light { display: none; }
  :global([data-theme='dark']) .on-dark { display: block; }
</style>
