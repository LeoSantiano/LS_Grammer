<script lang="ts">
  import { VARIETIES } from '@writiq/engine-wasm';
  import { settings, saveSettings } from '../lib/settings.svelte';
  import Logo from './Logo.svelte';

  let { ondone }: { ondone: (withSample: boolean) => void } = $props();
  function finish(sample: boolean) {
    settings.onboarded = true;
    saveSettings();
    ondone(sample);
  }
</script>

<div class="wrap">
  <main class="sheet">
    <Logo size={34} />
    <h1>Write with confidence, on your own device.</h1>
    <p class="lede">
      Writiq checks spelling, grammar and clarity as you type, and explains every suggestion.
      It runs entirely on this device: no account, no subscription, and your words are never uploaded.
    </p>

    <fieldset>
      <legend>Which English do you write?</legend>
      <div class="opts">
        {#each VARIETIES as v (v.code)}
          <label class:on={settings.engine.variety === v.code}>
            <input type="radio" name="ob-variety" value={v.code} bind:group={settings.engine.variety} />
            {v.label}
          </label>
        {/each}
      </div>
    </fieldset>

    <fieldset>
      <legend>Who usually reads it?</legend>
      <div class="opts">
        <label class:on={settings.engine.audience === 'local'}>
          <input type="radio" name="ob-aud" value="local" bind:group={settings.engine.audience} />
          People who share my English
        </label>
        <label class:on={settings.engine.audience === 'global'}>
          <input type="radio" name="ob-aud" value="global" bind:group={settings.engine.audience} />
          Readers around the world
        </label>
      </div>
      <p class="fine">With a global audience, Writiq points out regional expressions such as “prepone” or “lakh” and offers alternatives. They're never treated as mistakes.</p>
    </fieldset>

    <div class="row">
      <button class="btn btn-primary" onclick={() => finish(true)}>Try it on a sample letter</button>
      <button class="btn btn-quiet" onclick={() => finish(false)}>Start with a blank page</button>
    </div>
  </main>
</div>

<style>
  .wrap { min-height: 100vh; display: grid; place-items: center; padding: 2rem 1rem; }
  .sheet { width: min(640px, 100%); background: var(--sheet); border-radius: var(--r-lg); box-shadow: var(--shadow-sheet); padding: 2.4rem 2.6rem; }
  h1 { font-family: var(--font-text); font-weight: 600; font-size: clamp(1.7rem, 3.6vw, 2.3rem); line-height: 1.15; letter-spacing: -0.015em; margin: 1.4rem 0 0.8rem; }
  .lede { color: var(--ink-2); font-size: 1.05rem; margin: 0 0 1.6rem; max-width: 56ch; }
  fieldset { border: 0; padding: 0; margin: 0 0 1.4rem; }
  legend { font-weight: 700; margin-bottom: 0.6rem; }
  .opts { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  .opts label { padding: 0.5rem 0.9rem; border-radius: 99px; box-shadow: inset 0 0 0 1.5px var(--rule); cursor: pointer; }
  .opts label.on { box-shadow: inset 0 0 0 2px var(--indigo); background: var(--indigo-wash); color: var(--indigo); font-weight: 600; }
  .opts input { position: absolute; opacity: 0; }
  .opts label:has(input:focus-visible) { outline: 2.5px solid var(--marigold); outline-offset: 2px; }
  .fine { color: var(--ink-3); font-size: 0.9rem; margin: 0.6rem 0 0; }
  .row { display: flex; gap: 0.5rem; flex-wrap: wrap; margin-top: 0.4rem; }
  @media (max-width: 560px) { .sheet { padding: 1.6rem 1.3rem; } }
</style>
