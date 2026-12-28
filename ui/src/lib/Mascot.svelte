<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { MASCOTS, moodFor, type Cue, type Mood } from '../mascot';
  import { Fling, MIDDLE, type Phase } from './fling';
  import { moodLine, pokeLine, whimLine } from './i18n';
  import { pop } from './motion';
  import { add } from './progress';
  import { fullness, jokes, poke, settings } from './state.svelte';
  import { boredom, partying, stagePlace, stars, whim } from './whims.svelte';

  let { mood, line, full = fullness(), bubble = true, drift, toss, watch, cue, drop, onarrive }: {
    /** Falls into the window after this many seconds, also with the mood 'arriving'. */
    drop?: number;
    /** The mascot has fallen into the window and stands. */
    onarrive?: () => void;
    mood?: Mood; line?: string; full?: number; drift?: { x: number; y: number };
    watch?: { x: number; y: number } | null; cue?: Cue;
    /** 'above' places it over the mascot without taking up layout space. */
    bubble?: boolean | 'above';
    /**
     * Allows picking up and throwing. 'page': the page would clip the mascot, so it
     * is positioned relative to the window while in the air. 'free': nothing clips it.
     */
    toss?: 'page' | 'free';
  } = $props();

  const Shape = $derived((MASCOTS[settings().mascot] ?? MASCOTS.belly!).component);
  let poked = $state(0);
  let answer = $state('');
  let spoke = 0;
  let timer: ReturnType<typeof setTimeout>;
  function onpoke() {
    if (carried || starring) return;
    poked = poke();
    // Quick pokes do not replace a line before it can be read.
    if (Date.now() - spoke > 900 || poked === 10) {
      answer = pokeLine(poked);
      spoke = Date.now();
    }
    clearTimeout(timer);
    timer = setTimeout(() => (poked = 0), poked >= 10 ? 2500 : 1600);
  }

  let falls = false;
  const body = new Fling();
  const still = { phase: 'rest' as Phase, style: '', pull: { x: 0, y: 0 }, jolt: { x: 0, y: 0, n: 0 }, press: undefined as number | undefined, flex: undefined as { mid: number; tip: number; pivot: number } | undefined };
  let air = $state.raw(still);
  let seat: HTMLElement;
  let hand = -1;
  let down = { x: 0, y: 0 };
  /** The current press is a drag, so the click that ends it is not a poke. */
  let carried = false;
  let frame = 0;
  let before = 0;
  function wake() {
    if (frame) return;
    before = 0;
    frame = requestAnimationFrame(run);
  }
  const home = () => {
    const b = seat.getBoundingClientRect();
    return { x: b.left, y: b.top, w: b.width };
  };
  function onpointerdown(e: PointerEvent) {
    if (!toss || starring || e.button || prefersReducedMotion.current) return;
    hand = e.pointerId;
    down = { x: e.clientX, y: e.clientY };
    carried = body.phase !== 'rest';
    (e.currentTarget as Element).setPointerCapture(hand);
    // Caught in mid-air.
    if (carried) body.grab(down, home());
  }
  function onpointermove(e: PointerEvent) {
    if (e.pointerId !== hand) return;
    const at = { x: e.clientX, y: e.clientY };
    if (!carried && Math.hypot(at.x - down.x, at.y - down.y) > 6) {
      carried = true;
      body.grab(down, home());
    }
    if (!carried) return;
    body.move(at);
    wake();
  }
  function release(e: PointerEvent) {
    if (e.pointerId !== hand) return;
    hand = -1;
    if (carried) {
      body.drop();
      if (body.phase === 'flying') add('throws');
    }
    wake();
  }
  function run(ms: number) {
    const h = home();
    let left = Math.min(0.05, (ms - (before || ms)) / 1000);
    before = ms;
    while (left > 0) {
      const dt = Math.min(1 / 240, left);
      left -= dt;
      body.step(dt, h, { w: innerWidth, h: innerHeight });
    }
    const { phase, spot, tilt } = body;
    const from = Fling.middle(h);
    if (phase === 'rest') {
      air = { ...still, jolt: body.jolt };
      frame = 0;
      if (falls) onarrive?.();
      falls = false;
      return;
    }
    // The corner draws its content at a different scale.
    const zoom = h.w / (seat.offsetWidth || 1);
    const by = `translate(${(spot.x - from.x) / zoom}px,${(spot.y - from.y) / zoom}px) rotate(${tilt}rad)`;
    air = {
      phase, pull: body.pull, jolt: body.jolt,
      press: phase === 'stuck' ? undefined : body.stretch,
      flex: phase === 'stuck' ? undefined : { ...body.flex },
      style: phase === 'stuck' ? '' : toss === 'page' ? `position:fixed;z-index:4;left:${h.x}px;top:${h.y}px;width:${h.w}px;transform:${by}` : `transform:${by}`,
    };
    frame = requestAnimationFrame(run);
  }
  $effect(() => {
    if (toss) return;
    hand = -1;
    body.recall();
  });
  onMount(() => {
    if (mood === 'arriving' || drop !== undefined) {
      if (prefersReducedMotion.current) onarrive?.();
      else {
        falls = true;
        body.enter(home(), drop);
        run(performance.now());
      }
    }
    return () => cancelAnimationFrame(frame);
  });

  // New Year show: moves to the stage and back home, driven by a single spring.
  $effect(() => {
    if (!toss || mood) return;
    const me = Symbol();
    stars.add(me);
    return () => void stars.delete(me);
  });
  const starring = $derived(!!toss && !mood && partying());
  let walk = $state.raw<{ style: string; drift: { x: number; y: number } } | null>(null);
  $effect(() => {
    if (!starring) return;
    untrack(() => {
      hand = -1;
      body.recall();
      if (walk) return;
      const h = home();
      const m = Fling.middle(h);
      const p = { x: m.x, y: m.y, w: h.w };
      const speed = { x: 0, y: 0, w: 0 };
      let then = performance.now();
      const go = (ms: number) => {
        const h = home();
        const to = starring ? stagePlace() : h;
        const goal = { ...Fling.middle(to), w: to.w };
        let left = Math.min(0.05, Math.max(0, ms - then) / 1000);
        then = ms;
        while (left > 0) {
          const dt = Math.min(1 / 120, left);
          left -= dt;
          for (const a of ['x', 'y', 'w'] as const) {
            speed[a] += ((goal[a] - p[a]) * 42 - speed[a] * 12) * dt;
            p[a] += speed[a] * dt;
          }
        }
        if (!starring && Math.hypot(goal.x - p.x, goal.y - p.y, goal.w - p.w) < 0.4 && Math.hypot(speed.x, speed.y) < 4) {
          walk = null;
          return;
        }
        const from = Fling.middle(h);
        const zoom = h.w / (seat.offsetWidth || 1);
        const by = `translate(${(p.x - from.x) / zoom}px,${(p.y - from.y) / zoom}px) scale(${p.w / h.w})`;
        const part = (v: number) => Math.max(-1, Math.min(1, v / 900));
        const moves = Math.hypot(speed.x, speed.y) > 25;
        walk = {
          style: toss === 'page' ? `position:fixed;z-index:4;left:${h.x}px;top:${h.y}px;width:${h.w}px;transform:${by}` : `transform:${by}`,
          drift: moves ? { x: part(speed.x), y: part(speed.y) } : { x: 0, y: 0 },
        };
        walking = requestAnimationFrame(go);
      };
      walking = requestAnimationFrame(go);
    });
  });
  let walking = 0;
  onMount(() => () => cancelAnimationFrame(walking));

  // Idle scenes after a while without interaction: play with the hat or chase the pointer.
  let idea = $state<Mood | null>(null);
  let prey = { x: 0, y: 0, at: -1e9 };
  const spot = (e: PointerEvent) => { prey = { x: e.clientX, y: e.clientY, at: performance.now() }; };
  const bored = $derived(!!toss && !mood && !whim.mood && !poked && jokes() && !prefersReducedMotion.current);
  $effect(() => {
    if (!bored) return;
    let timer: ReturnType<typeof setTimeout>;
    const wait = (s: number, f: () => void) => { timer = setTimeout(f, s * 1000); };
    const near = () => {
      const m = Fling.middle(home());
      const d = Math.hypot(prey.x - m.x, prey.y - m.y);
      return performance.now() - prey.at < 4000 && d > home().w * 0.8 && d < 460;
    };
    const next = (first = false) => wait(boredom(first), choose);
    function choose() {
      if (body.phase !== 'rest' || document.hidden || document.querySelector('dialog[open]')) return wait(3, choose);
      if (!near()) {
        idea = 'blinded';
        return wait(6.3, rest);
      }
      idea = 'hunting';
      wait(1.7, () => {
        // Pounces only if the pointer is still in range.
        if (near() && body.phase === 'rest') {
          body.pounce(prey, home());
          wake();
        }
        idea = 'aloof';
        wait(5.5, rest);
      });
    }
    function rest() {
      idea = null;
      next();
    }
    next(true);
    return () => {
      clearTimeout(timer);
      idea = null;
    };
  });

  const HANDLED: Partial<Record<Phase, Mood>> = { stuck: 'held', held: 'held', flying: 'flying', dazed: 'dazed', home: 'leaping' };
  const handled = $derived(mood === 'arriving' && air.phase === 'flying' ? undefined : air.phase === 'dazed' && idea === 'aloof' ? 'aloof' : HANDLED[air.phase]);
  /** A given `mood` takes precedence over idle scenes, except 'eager' while asking. */
  const urge = $derived(!mood || (mood === 'asking' && whim.mood === 'eager') ? (whim.mood ?? (mood ? null : idea)) : null);
  const does = $derived(handled ?? (poked ? 'poked' : (urge ?? mood ?? moodFor(full))));
  // A line that belongs to a given `mood`, such as the final confirmation, is not replaced by idle lines.
  const says = $derived(poked ? answer : ((mood ? undefined : whimLine(urge)) ?? line ?? moodLine(full)));
</script>

<svelte:window onpointermove={spot} />

<div class="wrap">
  {#if bubble && jokes()}
    <!-- Both lines share one grid cell, so a text change does not shift the layout. -->
    <div class={['says', { above: bubble === 'above', mute: air.style || walk }]} aria-live="polite" transition:pop>{#key says}<p class="voice" transition:pop>{says}</p>{/key}</div>
  {/if}
  <!-- Reserves the space while the mascot is in the air. -->
  <div class="seat" bind:this={seat}>
    <button
      class={{ toss, held: air.phase === 'held' || air.phase === 'stuck' }} style={air.style || walk?.style} data-star={walk ? '' : undefined} aria-label="Belly" tabindex="-1"
      style:transform-origin="{MIDDLE.x * 100}% {(MIDDLE.y * 126000) / 1180}%"
      onclick={onpoke} {onpointerdown} {onpointermove} onpointerup={release} onpointercancel={release} onlostpointercapture={release}
    >
      <Shape fullness={full} mood={does} pokes={poked} drift={walk?.drift ?? drift} {watch} {cue} bait={whim.bait} pull={air.pull} press={air.press} flex={air.flex} jolt={air.jolt} />
    </button>
  </div>
</div>

<style>
  .wrap { position: relative; display: flex; flex-direction: column; align-items: center; gap: 10px; }
  .seat { width: 100%; aspect-ratio: 1260 / 1180; }
  button { display: block; border: 0; background: none; padding: 0; width: 100%; }
  .toss { cursor: grab; touch-action: none; -webkit-user-select: none; user-select: none; }
  .held { cursor: grabbing; }
  .says { display: grid; justify-items: center; align-items: end; height: 34px; width: 300px; margin: 0 -100px; transition: opacity 0.18s; }
  .mute { opacity: 0; }
  .above { position: absolute; bottom: calc(100% + 10px); transform: scale(var(--readable, 1)); transform-origin: bottom; }
  .says p { grid-area: 1 / 1; background: var(--fill); border-radius: 17px; padding: 5px 16px 6px; text-align: center; white-space: nowrap; transform-origin: bottom; }
</style>
