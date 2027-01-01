<script lang="ts">
  /** Shows where Full Disk Access is turned on in the settings of macOS. */
  import Dots from './Dots.svelte';
  import { t } from './i18n';
  import { expand } from './motion';

  let { waits, onopen }: { waits: boolean; onopen: () => void } = $props();
</script>

<h1>{t('guide_title')}</h1>
<p class="muted">{t('guide_sub')}</p>
<div class="how">
<div class="picture" aria-hidden="true">
  <b>{t('guide_page')}</b>
  <div class="app"><i></i><span></span><em></em></div>
  <div class="app here"><i></i><strong>GigaBelly</strong><em></em></div>
  <div class="app"><i></i><span class="short"></span><em></em></div>
</div>
<ol>
  <li>{t('guide_1')}</li>
  <li>{t('guide_2')}</li>
  <li>{t('guide_3')}</li>
</ol>
</div>
<button class="btn main big" onclick={onopen}>{t(waits ? 'guide_again' : 'guide_open')}</button>
{#if waits}<p class="wait muted" role="status" transition:expand><Dots />{t('guide_wait')}</p>{/if}

<style>
  h1 { font-size: var(--question); font-weight: 400; letter-spacing: -0.025em; }
  h1 + p { margin: 8px 0 18px; text-wrap: balance; }
  .how { width: 100%; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 18px 28px; }
  .picture { flex: 0 1 250px; padding: 12px 14px; border-radius: 16px; background: var(--card); text-align: left; }
  .picture b { display: block; padding: 0 2px 8px; font-size: var(--note); }
  .app { display: flex; align-items: center; gap: 10px; padding: 8px 10px; border-radius: 10px; }
  .app i { width: 20px; height: 20px; border-radius: 6px; background: var(--raised); }
  .app span { width: 90px; height: 7px; border-radius: 4px; background: var(--raised); }
  .app .short { width: 62px; }
  .app strong { font-size: var(--note); font-weight: 600; }
  .app em { position: relative; margin-left: auto; width: 30px; height: 18px; border-radius: 9px; background: var(--raised); }
  .app em::after { content: ''; position: absolute; top: 2px; left: 2px; width: 14px; height: 14px; border-radius: 50%; background: #fff; }
  .here { background: var(--fill); }
  .here i { background: var(--orange); }
  .here em { animation: track 3.6s infinite; }
  .here em::after { animation: knob 3.6s infinite; }
  @keyframes track { 0%, 30% { background: var(--thumb); } 42%, 100% { background: #34c759; } }
  @keyframes knob { 0%, 30% { transform: none; } 42%, 100% { transform: translateX(12px); } }
  @media (prefers-reduced-motion: reduce) {
    .here em { animation: none; background: #34c759; }
    .here em::after { animation: none; transform: translateX(12px); }
  }
  ol { flex: 1 1 250px; margin: 0; padding-left: 22px; text-align: left; display: grid; gap: 6px; }
  .big { font-size: var(--lead); padding: 11px 28px; margin-top: 18px; }
  .wait { display: grid; justify-items: center; gap: 8px; margin-top: 14px; font-size: var(--note); }
</style>
