<script lang="ts">
  import ProblemButton from './ProblemButton.svelte';
  import { ACHIEVEMENTS } from './achievements';
    import { t } from './i18n';
  import { follow, toast } from './motion';
  import { app, attempt, dismiss, go, lang, unkeep, update } from './state.svelte';
  import { explain, fixName, repair, unexpected, type Fix } from './trouble';

  // Shows one toast at a time, so that stacked toasts do not cover buttons.
  const now = $derived(app.toasts[0]);
  let held = $state(false);
  $effect(() => {
    if (!now || held) return;
    const { key } = now;
    // Errors take longer to read than achievements.
    const timer = setTimeout(() => dismiss(key), now.error || now.update ? 11000 : app.toasts.length > 1 ? 2500 : 4500);
    return () => clearTimeout(timer);
  });
  /** Registers the card covering the mascot's corner until it starts to leave. */
  function perch(card: HTMLElement) {
    app.perch = card;
    return () => leave(card);
  }
  function leave(card: EventTarget | null) {
    if (app.perch === card) app.perch = null;
  }
  /** The system settings pages exist only on macOS. */
  const canFix = (f?: Fix) => !!f && (app.boot?.os === 'macos' || f === 'rescan' || f === 'trash' || f === 'keep' || f === 'apps' || f === 'releases');
  function mend(f: Fix, key: number) {
    dismiss(key);
    held = false;
    attempt(Promise.resolve(repair(f, go)));
  }
</script>

<div class="stack" aria-live="polite">
  {#each now ? [now] : [] as x (x.key)}
    {#if x.id}
      {const a = $derived(ACHIEVEMENTS[x.id])}
      <button class="toast" {@attach perch} transition:toast|global onoutrostart={(o) => leave(o.currentTarget)} onclick={() => dismiss(x.key)}>
        <svg in:follow|global={0} viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="12" style="fill:var(--pickle)" /><path d="M7 12.5l3.5 3.5L17 9" /></svg>
        <span in:follow|global={1}><small>{t('award')}</small>{a.name[lang() === 'tr' ? 1 : 0]}</span>
      </button>
    {:else if x.kept}
      {const k = $derived(x.kept)}
      <div class="toast" role="group" {@attach perch} transition:toast|global onoutrostart={(o) => leave(o.currentTarget)} onmouseenter={() => (held = true)} onmouseleave={() => (held = false)}>
        <svg in:follow|global={0} viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="12" style="fill:var(--pickle)" /><path d="M7 12.5l3.5 3.5L17 9" /></svg>
        <span class="said" in:follow|global={1}>{t(k.skip ? 'kept_skip' : 'kept', { n: k.path.split(/[\\/]/).pop()! })}</span>
        <button class="btn" onclick={() => { held = false; dismiss(x.key); unkeep(k.path); }}>{t('undo_keep')}</button>
      </div>
    {:else if x.updated}
      <button class="toast" {@attach perch} transition:toast|global onoutrostart={(o) => leave(o.currentTarget)} onclick={() => dismiss(x.key)}>
        <svg in:follow|global={0} viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="12" style="fill:var(--pickle)" /><path d="M7 12.5l3.5 3.5L17 9" /></svg>
        <span in:follow|global={1}>{t('up_done', { v: x.updated })}</span>
      </button>
    {:else if x.update}
      <div class="toast" role="group" {@attach perch} transition:toast|global onoutrostart={(o) => leave(o.currentTarget)} onmouseenter={() => (held = true)} onmouseleave={() => (held = false)}>
        <svg in:follow|global={0} viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="12" style="fill:var(--pickle)" /><path d="M12 7v9M8 12.5l4 4 4-4" /></svg>
        <span class="said" in:follow|global={1}>{t('up_new', { v: x.update })}</span>
        <button class="btn main" onclick={() => { held = false; dismiss(x.key); update(); }}>{t('up_get')}</button>
        <button class="btn" onclick={() => { held = false; dismiss(x.key); }}>{t('up_later')}</button>
      </div>
    {:else}
      {const e = $derived(explain(x.error))}
      <!-- Stays while hovered, to allow reading and clicking. -->
      <div class="toast trouble" role="group" {@attach perch} transition:toast|global onoutrostart={(o) => leave(o.currentTarget)} onmouseenter={() => (held = true)} onmouseleave={() => (held = false)}>
        <!-- The patch from the mascot's hat, in the brand color. -->
        <svg in:follow|global={0} viewBox="0 0 24 24" aria-hidden="true"><rect width="24" height="24" rx="7" style="fill:var(--orange)" /><g transform="rotate(-8 12 12)" fill="#17130f"><rect class="eye" x="7" y="7" width="3.6" height="10" rx="1.8" /><rect class="eye" x="13.6" y="7" width="3.6" height="10" rx="1.8" /></g></svg>
        <div>
          <p class="voice" in:follow|global={1}>{e.title}</p>
          <p class="help" in:follow|global={2}>{e.help}</p>
          <div class="acts" in:follow|global={3}>
            {#if e.fix && canFix(e.fix)}<button class="btn main" onclick={() => mend(e.fix!, x.key)}>{fixName(e.fix)}</button>{/if}
            {#if unexpected(x.error)}<ProblemButton />{/if}
            <button class="btn" onclick={() => { held = false; dismiss(x.key); }}>{t('ok')}</button>
          </div>
        </div>
      </div>
    {/if}
  {/each}
</div>

<style>
  .stack { position: fixed; left: 14px; bottom: 14px; display: grid; align-items: end; z-index: 20; }
  .toast { grid-area: 1 / 1; display: flex; gap: 12px; align-items: center; text-align: left; max-width: 320px; padding: 11px 18px 11px 13px; border: 0; border-radius: 16px; background: var(--glass); -webkit-backdrop-filter: blur(22px) saturate(1.5); backdrop-filter: blur(22px) saturate(1.5); box-shadow: 0 10px 34px rgb(0 0 0 / 0.22), 0 0 0 0.5px var(--edge); transform-origin: 18% 100%; }
  .eye { transform-box: fill-box; transform-origin: center; animation: blink 0.24s 1s 2; }
  @keyframes blink { 50% { transform: scaleY(0.12); } }
  @media (prefers-reduced-motion: reduce) { .eye { animation: none; } }
  @media (prefers-reduced-transparency: reduce) { .toast { background: var(--sheet); } }
  .trouble { width: 360px; max-width: calc(100vw - 28px); align-items: flex-start; gap: 14px; padding: 16px 18px 16px 16px; border-radius: 20px; }
  .help { margin-top: 3px; font-size: var(--note); color: var(--muted); text-wrap: pretty; }
  .acts { display: flex; gap: 8px; margin-top: 12px; }
  .acts :global(.btn) { font-size: var(--note); padding: 5px 14px; }
  .said { overflow-wrap: anywhere; }
  .toast > .btn { font-size: var(--note); padding: 5px 13px; flex: none; }
  small { display: block; color: var(--muted); font-size: var(--small); }
  svg { width: 30px; flex: none; }
  path { fill: none; stroke: #141414; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
</style>
