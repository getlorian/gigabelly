<script lang="ts">
  /**
   * Upside-down scene, shown while the mascot's place on the result page is out of view.
   * Positions are in window pixels and refer to the middle of the body.
   */
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { MASCOTS, type Mood } from '../mascot';
  import { wish } from './clock';
  import { MIDDLE } from './fling';
  import { dangleLine } from './i18n';
  import { pop } from './motion';
  import { fullness, jokes, settings, unlock } from './state.svelte';
  import { partying } from './whims.svelte';

  let { unseen, away = $bindable() }: { /** The mascot's place on the page is out of view. */ unseen: boolean; /** The mascot is shown here instead of in its place. */ away: boolean } = $props();
  const Shape = $derived((MASCOTS[settings().mascot] ?? MASCOTS.belly!).component);

  /** Seconds before it appears, and before it may appear again. */
  const [FIRST, AGAIN] = wish('hang') ? [0.3, 3] : [2.5, 75];
  const GRAVITY = 2400;
  /** Middle of the body to the feet and to the top of the head, in widths. */
  const FEET = 0.34, HEAD = 0.72;
  /** Angle at which the hat lies on its crown with the opening on top, and its height there in drawing units. */
  const UPTURNED = 210, CROWN = 205;
  const TURN = Math.PI / 180;
  /** Height of the feet above the window edge while hanging, in widths. Only the eyes and the hat are in view. */
  const ABOVE = 0.42;

  type Stage = 'hang' | 'oops' | 'sly' | 'fall' | 'plop' | 'flip' | 'stand' | 'leap' | 'flee';
  const MOODS: Record<Stage, Mood> = { hang: 'hanging', oops: 'startled', sly: 'sly', fall: 'startled', plop: 'dazed', flip: 'startled', stand: 'aloof', leap: 'leaping', flee: 'startled' };
  let stage = $state<Stage | null>(null);
  let line = $state('');
  let view = $state.raw({ x: 0, y: 0, a: 0, flex: { mid: 0, tip: 0, pivot: FEET }, press: 0 });
  let hat = $state.raw<{ x: number; y: number; a: number; scale: number; id: string } | null>(null);
  let bare = $state(false);
  let right = $state(true);
  let w = $state(140);
  let el = $state<HTMLElement>();

  const p = { x: 0, y: 0, a: 0, vx: 0, vy: 0, va: 0 };
  const rope = { x: 0, y: 0, vy: 0, swing: 0, vs: 0 };
  const soft = { q: 0, v: 0 };
  const fall = { vx: 0, vy: 0, va: 0, landed: 0 };
  /** The hat relative to the middle of the body, before rotation, in pixels. */
  let worn = { x: 0, y: 0 };
  let c = 0;
  let frame = 0;
  let before = 0;
  /** The pointer has clicked or come close. */
  let spotted = $state(false);
  let last = -1e9;

  function to(s: Stage) {
    stage = s;
    c = 0;
    line = s === 'hang' ? '' : (dangleLine(s) ?? '');
  }
  function start() {
    const main = document.querySelector('main')!.getBoundingClientRect();
    // Uses the free space next to the content where there is enough.
    const margin = (main.width - 600) / 2;
    w = Math.max(104, Math.min(150, margin - 14));
    right = wish('hang') ? wish('hang') === 'right' : Math.random() < 0.5;
    const off = Math.max(margin / 2, w * 0.56);
    Object.assign(rope, { x: right ? main.right - off : main.left + off, y: -w, vy: 0, swing: right ? 0.05 : -0.05, vs: 0 });
    Object.assign(soft, { q: 0.1, v: 0 });
    hat = null;
    bare = spotted = false;
    away = true;
    to('hang');
    before = 0;
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(run);
  }
  function end() {
    cancelAnimationFrame(frame);
    stage = hat = null;
    line = '';
    last = performance.now();
    away = false;
  }

  /** Moves the hat from the mascot drawing to its own layer, at the same position. */
  function dropHat() {
    const g = el?.querySelector<SVGGElement>('[data-hat]');
    const m = (g?.parentNode as SVGGElement | null)?.transform.baseVal.consolidate()?.matrix;
    if (!g || !m) return end();
    // The drawing is 1260 units wide and starts 10 units above the box.
    const unit = w / 1260;
    worn = { x: (400 * m.a + 350 * m.c + m.e) * unit - MIDDLE.x * w, y: (400 * m.b + 350 * m.d + m.f + 10) * unit - MIDDLE.y * w };
    const [cos, sin] = [Math.cos(p.a), Math.sin(p.a)];
    const a = (p.a + Math.atan2(m.b, m.a)) / TURN;
    hat = { x: p.x + worn.x * cos - worn.y * sin, y: p.y + worn.x * sin + worn.y * cos, a, scale: Math.hypot(m.a, m.b) * unit, id: g.id };
    Object.assign(fall, { vx: rope.vs * w * 0.25, vy: 40, va: rope.vs * 30, landed: 0 });
    bare = true;
    soft.v -= 1.6;
    to('oops');
  }
  function moveHat(dt: number) {
    if (!hat) return;
    const h = { ...hat };
    const floor = stage === 'flee' ? Infinity : innerHeight - CROWN * h.scale;
    fall.vy += GRAVITY * dt;
    h.x += fall.vx * dt;
    h.y += fall.vy * dt;
    if (h.y > floor) {
      h.y = floor;
      if (fall.vy > 90) fall.va += fall.vy * 0.12 * (fall.vx < 0 ? -1 : 1);
      fall.vy = fall.vy > 90 ? -fall.vy * 0.36 : 0;
      fall.landed ||= performance.now();
    }
    if (fall.landed) {
      fall.vx -= fall.vx * 6 * dt;
      fall.va += ((UPTURNED - h.a) * 90 - fall.va * 5) * dt;
    }
    h.a += fall.va * dt;
    hat = h;
  }

  /** Starts the fall with the speed and rotation that end in the hat. */
  function letGo() {
    const goal = intoHat();
    const time = Math.sqrt((2 * Math.max(20, goal.y - p.y)) / GRAVITY);
    Object.assign(p, { vx: (goal.x - p.x) / time, vy: 0, va: (UPTURNED * TURN - p.a) / time });
    to('fall');
  }
  function intoHat() {
    const [cos, sin] = [Math.cos(UPTURNED * TURN), Math.sin(UPTURNED * TURN)];
    return { x: hat!.x - (worn.x * cos - worn.y * sin), y: hat!.y - (worn.x * sin + worn.y * cos) };
  }

  function step(dt: number) {
    const was = c;
    c += dt;
    const at = (s: number) => was < s && c >= s;
    moveHat(dt);
    soft.v += (((stage === 'hang' || stage === 'oops' || stage === 'sly' ? 0.1 : 0) - soft.q) * 230 - soft.v * 10) * dt;
    soft.q = Math.max(-0.4, Math.min(0.5, soft.q + soft.v * dt));

    const hangs = stage === 'hang' || stage === 'oops' || stage === 'sly' || (stage === 'flee' && rope.y > -w * 1.5);
    if (hangs) {
      const top = stage === 'flee' ? -w * 2 : -w * ABOVE;
      rope.vy += ((top - rope.y) * 60 - rope.vy * 12) * dt;
      rope.y += rope.vy * dt;
      // The body bends with the swing speed, so the swing follows a smooth target instead of impulses.
      const sway = stage === 'hang' ? 0.045 * Math.sin(c * 1.7) * (right ? 1 : -1) : 0;
      rope.vs += ((sway - rope.swing) * 24 - rope.vs * 8) * dt;
      rope.swing += rope.vs * dt;
      const long = FEET * w * (1 + soft.q);
      Object.assign(p, { x: rope.x - long * Math.sin(rope.swing), y: rope.y + long * Math.cos(rope.swing), a: Math.PI + rope.swing });
    }
    // Shown briefly, because the line covers part of the page.
    if (stage === 'hang' && at(0.75)) line = dangleLine('hang') ?? '';
    if (stage === 'hang' && at(3.4)) line = '';
    if (stage === 'hang' && ((spotted && c > 0.7) || c > 4.5)) return dropHat();
    if (stage === 'oops' && fall.landed && performance.now() - fall.landed > (spotted ? 700 : 1500)) return to('sly');
    if (stage === 'sly' && c > 2.3) return letGo();
    if (stage === 'flee' && rope.y < -w * 1.3) return end();
    if (stage === 'fall' || stage === 'flip' || stage === 'leap') {
      p.vy += GRAVITY * dt;
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.a += p.va * dt;
    }
    if (stage === 'fall' && p.y >= intoHat().y) {
      Object.assign(p, intoHat(), { a: UPTURNED * TURN });
      hat = null;
      bare = false;
      soft.v = -4.4;
      return to('plop');
    }
    if (stage === 'plop' && c > 1.4) {
      const rise = 780;
      const time = (rise + Math.sqrt(rise * rise + 2 * GRAVITY * Math.max(0, ground() - p.y))) / GRAVITY;
      Object.assign(p, { vx: 0, vy: -rise, va: (2 * Math.PI - p.a) / time });
      soft.v = 3;
      return to('flip');
    }
    if (stage === 'flip' && p.vy > 0 && p.y >= ground()) {
      Object.assign(p, { y: ground(), a: 0 });
      soft.v = -3.2;
      return to('stand');
    }
    if (stage === 'stand') {
      if (c > 1.75) soft.v -= 26 * dt;
      if (c > 2.05) {
        Object.assign(p, { vx: 0, vy: -Math.sqrt(2 * GRAVITY * (innerHeight + w * 1.6)), va: 0 });
        soft.v = 4;
        return to('leap');
      }
    }
    if (stage === 'leap' && (p.y < -w || p.vy > 0)) end();
  }
  const ground = () => innerHeight - FEET * w - 2;

  function run(ms: number) {
    let left = Math.min(0.05, (ms - (before || ms)) / 1000);
    before = ms;
    while (left > 0 && stage) {
      const dt = Math.min(1 / 240, left);
      left -= dt;
      step(dt);
    }
    if (!stage) return;
    // Squashing moves the head towards the feet. On its head, the head has to stay on the floor.
    const by = stage === 'plop' ? HEAD * w * soft.q : 0;
    const lag = hangingNow() ? rope.vs : 0;
    view = { x: p.x - Math.sin(p.a) * by, y: p.y + Math.cos(p.a) * by, a: p.a, press: soft.q, flex: { mid: lag * 0.012, tip: lag * 0.036, pivot: FEET } };
    frame = requestAnimationFrame(run);
  }
  const hangingNow = () => stage === 'hang' || stage === 'oops' || stage === 'sly' || stage === 'flee';

  function spot() {
    spotted = true;
  }
  function onpointermove(e: PointerEvent) {
    if (stage && Math.hypot(e.clientX - p.x, e.clientY - p.y) < w * 0.8) spot();
  }

  $effect(() => {
    if (!unseen || !jokes() || prefersReducedMotion.current || partying()) return;
    // Every scroll restarts the wait.
    let timer: ReturnType<typeof setTimeout>;
    const wait = () => {
      clearTimeout(timer);
      const rest = Math.max(FIRST, AGAIN - (performance.now() - untrack(() => last)) / 1000);
      timer = setTimeout(() => {
        if (untrack(() => stage)) return;
        if (document.hidden || !document.hasFocus() && !wish('hang') || document.querySelector('dialog[open]')) wait();
        else start();
      }, rest * 1000);
    };
    wait();
    window.addEventListener('scroll', wait, { capture: true, passive: true });
    return () => {
      clearTimeout(timer);
      window.removeEventListener('scroll', wait, { capture: true });
      untrack(() => {
        if (!stage) return;
        if (hangingNow()) to('flee');
        else if (stage !== 'leap') {
          hat = null;
          bare = false;
          Object.assign(p, { vx: 0, vy: -Math.sqrt(2 * GRAVITY * (innerHeight + w * 1.6)), va: 0 });
          to('leap');
        }
      });
    };
  });
  onMount(() => () => {
    cancelAnimationFrame(frame);
    away = false;
  });
</script>

<svelte:window {onpointermove} />

{#if stage}
  <button
    bind:this={el} onclick={() => { unlock('hanging'); spot(); }} aria-label="Belly" tabindex="-1"
    style="width:{w}px;transform-origin:{w * MIDDLE.x}px {w * MIDDLE.y}px;transform:translate({view.x - w * MIDDLE.x}px,{view.y - w * MIDDLE.y}px) rotate({view.a}rad)"
  >
    <Shape fullness={fullness()} mood={MOODS[stage]} tilt={view.a} {bare} press={view.press} flex={view.flex} watch={stage === 'oops' && hat && !(fall.landed && spotted) ? hat : null} />
  </button>
  {#if hat}
    <svg aria-hidden="true"><use href="#{hat.id}" transform="translate({hat.x} {hat.y}) rotate({hat.a}) scale({hat.scale}) translate(-400 -350)" /></svg>
  {/if}
  {#if line}
    {#key line}
      <p class="voice" transition:pop style="{right ? 'right:14px' : 'left:258px'};top:{Math.max(10, Math.min(innerHeight - 50, hangingNow() ? w * (1.08 - ABOVE) : view.y - w * 0.95))}px">{line}</p>
    {/key}
  {/if}
{/if}

<style>
  /* Moved by transform only: `left` and `top` are rounded to whole pixels, which shows in slow motion. */
  button { position: fixed; top: 0; left: 0; z-index: 4; border: 0; padding: 0; background: none; aspect-ratio: 1260 / 1180; }
  svg { position: fixed; inset: 0; width: 100%; height: 100%; z-index: 4; pointer-events: none; }
  p { position: fixed; z-index: 4; padding: 5px 16px 6px; border-radius: 17px; background: var(--raised); box-shadow: 0 6px 22px rgb(0 0 0 / 0.22); white-space: nowrap; pointer-events: none; }
</style>
