<script lang="ts">
  /** A picture to share: how much was cleaned up. It contains no names of files or people. */
  import { tick } from 'svelte';
  import Mascot from './Mascot.svelte';
  import Modal from './Modal.svelte';
  import Segmented from './Segmented.svelte';
  import { BRAND } from '../brand';
  import { api } from './api';
  import { clock } from './clock';
  import { bytes, date, splitBytes } from './format';
  import { t, worthUnits } from './i18n';
  import { dim } from './motion';
  import { portrait } from './snapshot';
  import { app, attempt, lang } from './state.svelte';
  import { periods, type Period } from './summary';

  let { open, onclose }: { open: boolean; onclose: () => void } = $props();
  const list = $derived(periods(app.boot!.saved, clock().getTime() / 1000));
  let at = $state(0);
  const shown = $derived(list[at] ?? list[0]);
  let canvas = $state<HTMLCanvasElement>();
  let model = $state<HTMLElement>();
  let saved = $state(false);

  const W = 1080, H = 1350;
  const INK = '#1f1c18', MUTED = '#6a6357', PAPER = '#f7f4ed';
  const title = (p: Period) => (p.year ? t('card_year', { n: p.year }) : p.since ? t('card_since', { d: date(p.since) }) : t('card_all'));

  async function draw(c: HTMLCanvasElement, p: Period) {
    const svg = model?.querySelector('svg');
    if (!svg) return;
    const display = '"Nunito Variable"';
    const fonts = [`300 200px ${display}`, `500 40px ${display}`, `800 54px ${display}`];
    const [belly] = await Promise.all([portrait(svg, 1200), ...fonts.map((f) => document.fonts.load(f))]);
    const g = c.getContext('2d')!;
    g.fillStyle = PAPER;
    g.fillRect(0, 0, W, H);
    g.textAlign = 'center';
    const text = (s: string, y: number, font: string, color: string, spacing = 0) => {
      g.font = `${font} ${display}, system-ui`;
      g.letterSpacing = `${spacing}px`;
      g.fillStyle = color;
      g.fillText(s, W / 2 + spacing / 2, y, W - 120);
    };
    text('gigabelly', 128, '800 54px', BRAND, -1);
    const w = 620, h = (w * belly.height) / belly.width;
    g.drawImage(belly, (W - w) / 2, 200, w, h);
    text(title(p), 862, '500 40px', MUTED);
    const [n, unit] = splitBytes(p.bytes);
    text(`${n} ${unit}`, 1036, '300 190px', INK, -7);
    text(t('card_did'), 1112, '500 44px', INK);
    const [much] = worthUnits(p.bytes);
    if (much) text(t('card_worth', { a: much }), 1176, '500 34px', MUTED);
    text('github.com/getlorian/gigabelly', 1284, '500 28px', MUTED);
  }
  $effect(() => {
    void lang();
    const [c, p] = [canvas, shown];
    saved = false;
    if (c && p && model) tick().then(() => draw(c, p)).catch(console.warn);
  });
  async function save() {
    const blob = await new Promise<Blob | null>((r) => canvas!.toBlob(r, 'image/png'));
    if (blob && (await attempt(api.saveCard(new Uint8Array(await blob.arrayBuffer()))))) saved = true;
  }
</script>

<Modal {open} {onclose} label={t('card')}>
  {#if shown}
    {#if list.length > 1}<div class="which"><Segmented bind:value={at} label={t('card')} options={list.map((p, i) => [i, p.year ? String(p.year) : t('card_total')])} /></div>{/if}
    <!-- The model for the picture. -->
    <div class="model" bind:this={model} aria-hidden="true" inert><Mascot bubble={false} mood="glad" /></div>
    <div role="img" aria-label="{title(shown)}: {bytes(shown.bytes)}"><canvas bind:this={canvas} width={W} height={H}></canvas></div>
    <p class="muted">{t('card_private')}</p>
    <div class="acts">
      {#if saved}<span class="ok" transition:dim>{t('report_saved')}</span>{/if}
      <button class="btn" onclick={onclose}>{t('close')}</button>
      <button class="btn main" onclick={save}>{t('card_save')}</button>
    </div>
  {/if}
</Modal>

<style>
  .which { display: flex; justify-content: center; margin-bottom: 16px; }
  .model { position: absolute; width: 300px; left: -2000px; }
  canvas { display: block; height: min(470px, calc(100vh - 230px)); margin: 0 auto 14px; border-radius: 16px; box-shadow: 0 0 0 1px var(--line); }
  p { text-align: center; font-size: var(--note); }
  .acts { display: flex; justify-content: flex-end; align-items: center; gap: 10px; margin-top: 18px; }
  .ok { margin-right: auto; color: var(--good-text); font-weight: 500; }
</style>
