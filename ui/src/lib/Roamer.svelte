<script lang="ts">
  /**
   * The mascot in the corner of the window. Empty pages offer it a place (`app.place`);
   * it slides there and back again when the place disappears. A single instance is kept
   * throughout: springs pull it towards its goal, so its movement is continuous.
   */
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import Mascot from './Mascot.svelte';
  import { Dive } from './dive';
  import { shoot, type Shot } from './snapshot';
  import { bluff, scanLine, t } from './i18n';
  import { dim } from './motion';
  import Snack from './Snack.svelte';
  import Twin from './Twin.svelte';
  import type { Cue } from '../mascot';
  import { app } from './state.svelte';

  let { corner }: { corner: HTMLElement | undefined } = $props();

  const WIDTH = 210;
  /** Vertical movement is faster than horizontal, which curves the path around the text. */
  const PULL = { x: { k: 32, c: 9.2 }, y: { k: 52, c: 11.5 }, w: { k: 34, c: 10 } };
  type Axis = keyof typeof PULL;
  const axes = Object.keys(PULL) as Axis[];

  let at = $state.raw<Record<Axis, number> | null>(null);
  let drift = $state.raw({ x: 0, y: 0 });
  const speed = { x: 0, y: 0, w: 0 };
  let dive: Dive | null = null;
  let el = $state<HTMLElement>();
  /** During a dive: 'jumps' in the air, 'swims' in the water, where the bowl draws the mascot. */
  let away = $state<'' | 'jumps' | 'swims'>('');
  let lean = $state(0);
  let shot: Shot | null = null;
  /** Briefly true after returning from the pipe. */
  let back = $state(false);
  /** Last line shown. Kept while leaving, so that the text does not change. */
  let said: string | undefined;
  const story = $derived.by(() => (said = app.part ? t(app.part === 'asking' ? 'flush_sure' : 'flush_go') : bluff(app.view) ?? said));
  let frame = 0;
  let before = 0;

  const peeking = $derived(!app.place && !app.hiding && !!app.perch && !prefersReducedMotion.current);
  /** Position behind a notice, near its right end, with only the hat visible above it. */
  function behind(card: HTMLElement): Record<Axis, number> {
    // The card is still animating in. Its frame is already in place.
    const frame = card.parentElement!.getBoundingClientRect();
    const w = Math.min(128, card.offsetHeight * 1.3);
    return { x: frame.left + card.offsetWidth - w - 28, y: frame.bottom - card.offsetHeight - w * 0.216, w };
  }
  function goal(): Record<Axis, number> {
    if (peeking) return behind(app.perch!);
    const box = (app.place ?? corner)?.getBoundingClientRect();
    if (app.hiding && ducked && box?.width) return { x: box.left, y: innerHeight + 30, w: box.width };
    // Makes room for the twin.
    if (twin && box?.width) return { x: box.left - 48, y: box.top, w: box.width };
    // Low windows have no corner, so the mascot waits below the edge.
    return box?.width ? { x: box.left, y: box.top, w: box.width } : { x: 76, y: innerHeight + 30, w: 92 };
  }
  function run(ms: number) {
    if (dive) return plunge(ms);
    const to = goal();
    let left = Math.min(0.05, (ms - (before || ms)) / 1000);
    before = ms;
    const next = { ...(at ?? to) };
    if (prefersReducedMotion.current) Object.assign(next, to);
    else while (left > 0) {
      const dt = Math.min(1 / 120, left);
      left -= dt;
      for (const a of axes) {
        speed[a] += ((to[a] - next[a]) * PULL[a].k - speed[a] * PULL[a].c) * dt;
        next[a] += speed[a] * dt;
      }
    }
    const still = axes.every((a) => Math.abs(to[a] - next[a]) < 0.1 && Math.abs(speed[a]) < 2);
    at = still ? to : next;
    app.seated = !!app.place && (app.seated || Math.hypot(to.x - next.x, to.y - next.y) < 50);
    const part = (v: number) => Math.max(-1, Math.min(1, v / 900));
    drift = still ? { x: 0, y: 0 } : { x: part(speed.x), y: part(speed.y) };
    if (still) speed.x = speed.y = speed.w = 0;
    if (ducked && app.hiding === 'slips' && next.y > innerHeight) app.hiding = 'gone';
    frame = still && ms > awake ? 0 : requestAnimationFrame(run);
  }
  function plunge(ms: number) {
    const dt = Math.min(0.05, (ms - (before || ms)) / 1000);
    before = ms;
    frame = requestAnimationFrame(run);
    drift = { x: 0, y: 0 };
    const pool = app.pool!;
    if (away === 'jumps') {
      at = dive!.step(dt);
      lean = dive!.lean;
      // The snapshot is taken just before landing, so that the switch is not visible.
      if (dive!.left < 0.16 && !shooting) {
        shooting = true;
        shoot(el!.querySelector('svg')!).then((s) => (shot = s), (e) => { console.warn(e); app.pool = null; });
      }
      if (dive!.left > 0 || !shot) return;
      pool.enter(shot, dive!.fall);
      away = 'swims';
      lean = 0;
      return;
    }
    const here = pool.where();
    if (here) {
      at = here;
      quiet = 0.55;
      return;
    }
    if ((quiet -= dt) > 0) return;
    // Reappears from below the edge of the window.
    app.pool = null;
    at = { ...goal(), y: innerHeight + 24 };
    Object.assign(speed, { x: 0, y: 0, w: 0 });
    back = true;
    setTimeout(() => (back = false), 2600);
  }
  let shooting = false;
  let quiet = 0;
  $effect(() => {
    const from = at0();
    dive = app.pool && from ? new Dive(app.pool, from) : null;
    away = dive ? 'jumps' : '';
    shooting = false;
    shot = null;
    if (!dive) lean = 0;
    wake();
  });
  /** Current position, read without tracking it. */
  const at0 = () => untrack(() => at);
  /** Keeps the loop running until this time, because a place still moves during the page transition. */
  let awake = 0;
  function wake() {
    awake = performance.now() + 500;
    if (frame) return;
    before = 0;
    frame = requestAnimationFrame(run);
  }
  /** Moving down out of the corner, after a short look around. */
  let ducked = $state(false);
  $effect(() => {
    if (app.hiding !== 'slips') return;
    const timer = setTimeout(() => {
      ducked = true;
      wake();
    }, 950);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (app.hiding) return;
    ducked = false;
    // Starts from where the mascot was found.
    if (app.exit) {
      at = app.exit;
      app.exit = null;
      Object.assign(speed, { x: 0, y: -760, w: 0 });
    }
    wake();
  });
  let bite = $state.raw<{ x: number; y: number } | null>(null);
  let chews = $state(false);
  const mouth = () => ({ x: at!.x + at!.w * 0.68, y: at!.y + at!.w * 0.3 });
  function caught() {
    app.snack = bite = null;
    chews = true;
    setTimeout(() => (chews = false), 3100);
  }
  /** True while the mascot is in the corner and nothing else is going on. */
  const free = $derived(!app.place && !peeking && !app.hiding && !app.scanning && !away && !prefersReducedMotion.current);
  $effect(() => {
    // The mascot is not available to catch it.
    if (app.snack && (app.hiding || app.place || prefersReducedMotion.current)) app.snack = null;
  });
  const twin = $derived(app.twin && free && innerHeight >= 740);
  let cue = $state.raw<Cue>();
  const own = $derived(app.snack ? 'catching' : chews ? 'munching' : app.heavy ? 'lifting' : app.hiding ? 'slipping' : twin ? 'duet' : app.gaze?.close ? 'craving' : undefined);
  $effect(() => {
    void twin;
    void app.place;
    void peeking;
    void app.perch;
    void corner;
    wake();
  });
  onMount(() => () => {
    cancelAnimationFrame(frame);
    app.seated = false;
  });
</script>

<svelte:window onresize={wake} onscrollcapture={wake} />

{#if at}
  <div class="roamer" bind:this={el} style="width:{WIDTH}px;--readable:{WIDTH / Math.max(at.w, 60)};transform:translate({at.x}px,{at.y}px) scale({at.w / WIDTH})" transition:dim|global>
    <div style="transform:rotate({lean}deg);transform-origin:50% 60%;opacity:{away === 'swims' ? 0 : 1}">
      <Mascot
        toss={away || peeking || app.hiding || app.snack || twin ? undefined : 'free'}
        bubble={app.seated && !away ? 'above' : false}
        mood={away ? 'jumping' : back ? 'glad' : peeking ? 'peeking' : app.part ?? (app.scanning ? 'scanning' : own)}
        line={app.scanning && !app.part ? scanLine(0) : story}
        {drift} cue={twin ? cue : undefined}
        watch={bite ?? (free ? app.gaze : null)}
      />
    </div>
  </div>
{/if}

{#if app.snack && at}<Snack it={app.snack} {mouth} onmove={(p) => (bite = p)} oncatch={caught} />{/if}
{#if twin && corner}
  {const box = $derived(corner.getBoundingClientRect())}
  <Twin x={box.left + 50} y={box.top} w={box.width} oncue={(c) => (cue = c)} onend={() => (app.twin = false)} />
{/if}

<style>
  .roamer { position: fixed; left: 0; top: 0; z-index: 3; transform-origin: 0 0; }
</style>
