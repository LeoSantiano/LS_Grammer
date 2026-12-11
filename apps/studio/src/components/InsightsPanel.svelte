<script lang="ts">
  import type { Insights } from '@writiq/engine-wasm';
  let { insights }: { insights: Insights | null } = $props();
  const minutes = (m: number) => (m < 1 ? `${Math.max(1, Math.round(m * 60))} sec` : `${Math.round(m)} min`);
  const pct = (x: number) => `${Math.round(x * 100)}%`;
</script>

{#if insights}
  <section class="insights" aria-label="Insights">
    <div class="big">
      <div><b>{insights.words.toLocaleString()}</b><span>words</span></div>
      <div><b>{minutes(insights.readingMinutes)}</b><span>to read</span></div>
      <div><b>{minutes(insights.speakingMinutes)}</b><span>to say aloud</span></div>
    </div>

    <h3>Readability</h3>
    <div class="meter" role="meter" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(insights.readingEase)} aria-label="Reading ease">
      <span style:width="{insights.readingEase}%"></span>
    </div>
    <p class="line"><b>{insights.readabilityLabel}</b> (reading ease {Math.round(insights.readingEase)}, school grade {insights.gradeLevel.toFixed(1)})</p>
    <dl>
      <dt>Average sentence</dt><dd>{insights.avgSentenceWords.toFixed(1)} words</dd>
      <dt>Longest sentence</dt><dd>{insights.longestSentenceWords} words</dd>
      <dt>Passive sentences</dt><dd>{insights.passiveSentences} ({pct(insights.passiveRatio)})</dd>
      <dt>Word variety</dt><dd>{pct(insights.vocabularyVariety)}</dd>
    </dl>

    <h3>Tone signals</h3>
    <div class="scale" aria-label="Formality {insights.formality} out of 100">
      <span class="end">Casual</span>
      <span class="track"><span class="knob" style:left="{insights.formality}%"></span></span>
      <span class="end">Formal</span>
    </div>
    <dl>
      <dt>Softening words</dt>
      <dd>{insights.hedges.length ? insights.hedges.slice(0, 4).map((h) => `${h.word} (${h.count})`).join(', ') : 'none'}</dd>
      <dt>Polite words</dt><dd>{insights.politeness}</dd>
      <dt>Contractions</dt><dd>{insights.contractions}</dd>
      <dt>Exclamation marks</dt><dd>{insights.exclamations}</dd>
    </dl>
    {#if insights.repeatedWords.length}
      <h3>Words you use often</h3>
      <p class="line">{insights.repeatedWords.map((w) => `${w.word} (${w.count})`).join(', ')}</p>
    {/if}
    <p class="note">These are signals, measured on your device, not grades. Plain-English writing usually scores 60 or more for reading ease.</p>
  </section>
{/if}

<style>
  .insights { background: var(--sheet); border-radius: var(--r-lg); box-shadow: var(--shadow-pop); padding: 1rem 1.1rem; }
  .big { display: flex; justify-content: space-between; gap: 0.5rem; margin-bottom: 0.5rem; }
  .big div { display: flex; flex-direction: column; }
  .big b { font-family: var(--font-text); font-size: 1.5rem; font-weight: 600; }
  .big span { color: var(--ink-3); font-size: 0.85rem; }
  h3 { font-size: 0.95rem; margin: 1rem 0 0.4rem; }
  .meter { height: 8px; border-radius: 99px; background: var(--rule); overflow: hidden; }
  .meter span { display: block; height: 100%; background: linear-gradient(90deg, var(--c-correctness), var(--marigold) 45%, var(--c-clarity) 70%); }
  .line { margin: 0.35rem 0; color: var(--ink-2); font-size: 0.92rem; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 0.25rem 1rem; margin: 0.4rem 0 0; font-size: 0.92rem; }
  dt { color: var(--ink-3); }
  dd { margin: 0; text-align: right; }
  .scale { display: flex; align-items: center; gap: 0.6rem; font-size: 0.85rem; color: var(--ink-3); }
  .track { position: relative; flex: 1; height: 6px; border-radius: 99px; background: var(--rule); }
  .knob { position: absolute; top: 50%; width: 14px; height: 14px; border-radius: 50%; background: var(--indigo); transform: translate(-50%, -50%); box-shadow: 0 0 0 3px var(--sheet); }
  .note { margin: 1rem 0 0; font-size: 0.82rem; color: var(--ink-3); }
</style>
