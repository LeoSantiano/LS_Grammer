<script lang="ts">
  import { ai, formatBytes, type AiStatus, type DownloadProgress } from '../lib/ai';
  import { settings, saveSettings } from '../lib/settings.svelte';
  import Icon from './Icon.svelte';

  let { status = $bindable(), onchange }: { status: AiStatus | null; onchange: () => void } = $props();
  let progress = $state<Record<string, DownloadProgress>>({});
  let error = $state<string | null>(null);

  async function download(id: string) {
    error = null;
    progress[id] = { id, received: 0, total: 1, stage: 'downloading' };
    try {
      await ai.download(id, (p) => (progress[id] = p));
      await ai.activate(id);
      settings.aiModel = id;
      saveSettings();
    } catch (e) {
      error = String((e as Error).message ?? e);
    } finally {
      delete progress[id];
      onchange();
    }
  }
  async function activate(id: string) {
    await ai.activate(id);
    settings.aiModel = id;
    saveSettings();
    onchange();
  }
  async function remove(id: string) {
    await ai.remove(id);
    if (settings.aiModel === id) settings.aiModel = null;
    saveSettings();
    onchange();
  }
</script>

{#if status}
  {#if !status.supported}
    <p class="muted">{status.reason}</p>
  {:else}
    <p class="muted">
      Rewriting, tone changes and translation use a language model that runs on this device. It's a one-time
      download; after that it works offline and your text never leaves this {status.ramGb ? 'computer' : 'device'}.
      {#if status.ramGb}This device has {status.ramGb.toFixed(0)} GB of memory.{/if}
    </p>
    <ul class="models">
      {#each status.models as m (m.id)}
        {@const p = progress[m.id]}
        {@const tooBig = status.ramGb !== undefined && m.minRamGb > status.ramGb}
        <li class:active={status.active === m.id}>
          <div class="info">
            <p class="name">{m.name} {#if m.recommended && !tooBig}<span class="chip">Recommended</span>{/if}</p>
            <p class="desc">{m.summary}</p>
            <p class="meta">{formatBytes(m.sizeBytes)} download, needs {m.minRamGb} GB memory. {m.family} ({m.parameters}), <a href={m.licenseUrl} target="_blank" rel="noreferrer">{m.license}</a>.</p>
            {#if p}
              <div class="bar"><span style:width="{(p.received / Math.max(p.total, 1)) * 100}%"></span></div>
              <p class="meta">{p.stage === 'verifying' ? 'Checking the file’s integrity…' : `${formatBytes(p.received)} of ${formatBytes(p.total)}`}</p>
            {/if}
          </div>
          <div class="do">
            {#if p}
              <button class="btn btn-quiet" onclick={() => ai.cancelDownload(m.id)}>Cancel</button>
            {:else if m.installed && status.active === m.id}
              <span class="inuse"><Icon name="check" size={16} /> In use</span>
              <button class="btn btn-quiet" onclick={() => remove(m.id)}>Remove</button>
            {:else if m.installed}
              <button class="btn btn-outline" onclick={() => activate(m.id)}>Use</button>
              <button class="btn btn-quiet" onclick={() => remove(m.id)}>Remove</button>
            {:else}
              <button class="btn btn-outline" onclick={() => download(m.id)} disabled={tooBig} title={tooBig ? 'This device does not have enough memory for this model' : ''}>
                <Icon name="download" size={16} /> Download
              </button>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
    {#if error}<p class="err">{error}</p>{/if}
  {/if}
{/if}

<style>
  .muted { color: var(--ink-2); margin: 0 0 0.8rem; }
  .models { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.6rem; }
  li { display: flex; gap: 1rem; justify-content: space-between; align-items: center; padding: 0.75rem 0.9rem; border-radius: var(--r-md); box-shadow: inset 0 0 0 1.5px var(--rule); }
  li.active { box-shadow: inset 0 0 0 2px var(--indigo); }
  .name { margin: 0; font-weight: 700; display: flex; gap: 0.5rem; align-items: center; }
  .desc { margin: 0.15rem 0; color: var(--ink-2); }
  .meta { margin: 0.15rem 0 0; color: var(--ink-3); font-size: 0.85rem; }
  .meta a { color: inherit; }
  .do { display: flex; gap: 0.3rem; flex: none; align-items: center; }
  .inuse { display: inline-flex; gap: 0.3rem; align-items: center; color: var(--ok); font-weight: 600; }
  .bar { height: 6px; border-radius: 99px; background: var(--rule); margin-top: 0.4rem; overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--indigo); transition: width 200ms linear; }
  .err { color: var(--c-correctness); }
</style>
