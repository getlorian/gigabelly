<script lang="ts" module>
  import { onFloor, onFront, see, slice, stack } from './solid';

  const SEAT = 172;
  const HOLE = { w: 66, l: 86, y: 6 };
  const body = stack([
    { w: 70, l: 98, y: -20, z: 0 }, { w: 68, l: 96, y: -20, z: 10 }, { w: 61, l: 88, y: -24, z: 44 },
    { w: 66, l: 93, y: -16, z: 86 }, { w: 85, l: 110, y: 0, z: 130 }, { w: 94, l: 118, y: 4, z: 164 },
  ]);
  const deck = stack([{ w: 58, l: 46, y: -98, z: 0, box: 4 }, { w: 56, l: 46, y: -100, z: 60, box: 4 }, { w: 68, l: 50, y: -112, z: 122, box: 4 }, { w: 80, l: 50, y: -116, z: 160, box: 4 }]);
  const tank = stack([{ w: 74, l: 28, y: -128, z: 158, box: 4 }, { w: 84, l: 35, y: -128, z: 166, box: 4 }, { w: 88, l: 37, y: -128, z: 184, box: 5 }, { w: 95, l: 38, y: -128, z: 318, box: 5 }]);
  const cap = stack([{ w: 97, l: 41, y: -128, z: 314, box: 5 }, { w: 103, l: 45, y: -128, z: 321, box: 5 }, { w: 103, l: 45, y: -128, z: 334, box: 5 }, { w: 99, l: 41, y: -128, z: 341, box: 5 }]);
  const capTop = slice({ w: 99, l: 41, y: -128, z: 341, box: 5 });
  const seat = stack([{ w: 98, l: 122, y: 4, z: SEAT - 4 }, { w: 101, l: 125, y: 4, z: SEAT }, { w: 101, l: 125, y: 4, z: SEAT + 7 }, { w: 97, l: 121, y: 4, z: SEAT + 13 }]);
  const hole = slice({ ...HOLE, z: SEAT + 12 });
  const seatTop = slice({ w: 97, l: 121, y: 4, z: SEAT + 13 });
  /** Outlines that throw a shadow on what is below them. */
  const seatEdge = slice({ w: 101, l: 125, y: 4, z: SEAT - 4 });
  const capEdge = slice({ w: 103, l: 45, y: -128, z: 319, box: 5 });
  const steps = (n: number, by: number) => Array.from({ length: n }, (_, i) => (i + 1) * by);
  const lip = slice({ w: 70, l: 90, y: 6, z: SEAT + 13 }) + hole;
  /** Where the front of the tank turns into its side. */
  const corner = see(-95, -90, 0)[0];
  const FRONT = -128 + 38;
  /** Place on the water (share of its size), turn, size, colour. */
  const BLOCKS = [[-0.42, 0.1, -10, 1, 'var(--orange)'], [0.4, -0.34, 14, 0.86, 'var(--image)'], [0.28, 0.42, 6, 0.72, 'var(--pickle)']] as const;
</script>

<script lang="ts">
  /** The toilet, made of the same clay as Belly. His blocks float in it until you flush. */
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { standing, type Pose } from './dive';
  import { Slime } from './slime';
  import { image, type Shot } from './snapshot';
  import { BOX, MIDDLE, painter, Water, type Drop, type Floater, type Worn } from './water';

  let { level, full }: { /** Where the water settles, 0 to 1. */ level: number; full: boolean } = $props();
  const id = $props.id();
  const url = (n: string) => `url(#${id}-${n})`;

  const sea = new Water(untrack(() => level));
  let frame: HTMLElement;
  let canvas: HTMLCanvasElement;
  /** Without a graphics card the water is a plain oval. */
  let plain = $state(false);
  let pulled = $state(false);
  let water = $state.raw(sea.size);
  let blocks = $state.raw<Floater[]>([]);
  let drops = $state.raw<Drop[]>([]);

  const fresh = () => BLOCKS.map(([a, b, turn, big, fill], i): Floater =>
    ({ art: i + 1, w: 36, h: 36, x: a * sea.size.w, y: b * sea.size.l, z: sea.size.z, vx: 0, vy: 0, vz: 0, turn, spin: 0, size: sea.time ? 0 : big, big, fill, sunk: false }));
  $effect(() => {
    if (full && !sea.floaters.length) sea.floaters = fresh();
    else if (!full && sea.flush < 0) sea.floaters.forEach((f) => (f.sunk = true));
    untrack(show);
  });
  function show() {
    water = sea.size;
    drops = [...sea.drops];
    blocks = sea.floaters.filter((f) => f.size > 0).map((f) => ({ ...f })).sort((a, b) => a.y - b.y);
  }

  /** Pulls the lever. The water takes about five seconds to come to rest again. */
  export function flush() {
    if (prefersReducedMotion.current) return;
    pulled = true;
    setTimeout(() => (pulled = false), 900);
    sea.stop();
    sea.flush = 0;
  }
  /** Until then the water only goes round. */
  export const drain = () => { sea.open = true; };
  /** Milliseconds until the water is fast enough to run out. */
  export const turned = () => Math.max(0, 2 - sea.flush) * 1000;
  export const stop = () => sea.stop();
  /** Is there somebody in the water who has not left yet? */
  let slime: Slime | null = null;
  let paint: ReturnType<typeof painter> = null;
  /** Hat and block. They stay on until his head goes under. */
  let worn: { art: number; at: { x: number; y: number }; w: number; h: number }[] = [];
  /** Water units he is wide, and where his feet land (shares of the surface). */
  const WIDE = 86, LAND = { a: 0.3, b: 0.12 };
  const toScreen = (x: number, y: number) => {
    const b = frame.getBoundingClientRect();
    return { x: b.left + ((x + 160) / 330) * b.width, y: b.top + ((y + 372) / 330) * b.width };
  };
  export const swims = () => !!paint;
  export function target() {
    const { w, l, y, z } = sea.size;
    const [px, py] = see(LAND.a * w, y + LAND.b * l, z);
    return { ...toScreen(px, py), w: (WIDE / 330) * frame.getBoundingClientRect().width };
  }
  export function enter(shot: Shot, fall: number) {
    const { z } = sea.size;
    slime = new Slime(LAND.a, LAND.b, z, WIDE, Math.min(330, fall / (frame.getBoundingClientRect().width / 330)));
    paint!.load(0, shot.body);
    worn = shot.loose.map(({ image, box }, i) => {
      paint!.load(10 + i, image);
      return { art: 10 + i, at: { x: box.x + box.w / 2, y: box.y + box.h / 2 }, w: box.w, h: box.h };
    });
    sea.splash(LAND.a, LAND.b, 330, 20);
  }
  export function where(): Pose | null {
    if (!slime) return null;
    const { w, l, y } = sea.size;
    const [px, py] = see(slime.place.a * w, y + slime.place.b * l, slime.feet);
    return standing(toScreen(px, py), (WIDE / 330) * frame.getBoundingClientRect().width);
  }
  export const leave = () => { slime = null; worn = []; };
  function swim(seconds: number): Worn[] {
    if (!slime) return [];
    slime.run(seconds, sea, MIDDLE);
    const { w, l, z } = sea.size;
    const placed = worn.map((o) => ({ o, c: slime!.carry(o.at.x, o.at.y) }));
    // His head goes under; hat and block stay on the water.
    if (worn.length && slime.sinking) {
      const { a, b } = slime.place;
      for (const { o, c } of placed) {
        // From the screen back to the water, at the height it has now.
        const [px, py] = see(a * w, MIDDLE + b * l, z);
        const up = Math.max(0, (py - c.y) / -see(0, 0, 1)[1]);
        sea.floaters.push({ art: o.art, w: o.w * c.k, h: o.h * c.k, x: a * w + (c.x - px) * 0.8, y: b * l - (c.x - px) * 0.58, z: z + up, vx: 0, vy: 0, vz: 0, turn: c.tilt, spin: 0, size: 1, big: 1, sunk: false });
      }
      worn = [];
    }
    if (slime.gone) leave();
    return worn.length ? placed.map(({ o, c }) => ({ art: o.art, x: c.x, y: c.y, w: o.w * c.k, h: o.h * c.k, turn: c.tilt })) : [];
  }
  /** The middle of the water on screen, and how many pixels one unit of the drawing is. */
  export function spot() {
    const b = frame.getBoundingClientRect();
    const unit = b.width / 330;
    const { y, z, w, l } = sea.size;
    const [px, py] = see(0, y, z);
    return { x: b.left + (px + 160) * unit, y: b.top + (py + 372) * unit, unit, w, l };
  }

  /** A finger in the water. */
  let last: { a: number; b: number; at: number } | null = null;
  function place(e: PointerEvent) {
    const s = spot();
    const [dx, dy] = [(e.clientX - s.x) / s.unit, (e.clientY - s.y) / s.unit];
    const [xx, xy] = see(1, 0, 0), [yx, yy] = see(0, 1, 0);
    const det = xx * yy - yx * xy;
    return { a: (yy * dx - yx * dy) / det / s.w, b: (xx * dy - xy * dx) / det / s.l, at: e.timeStamp };
  }
  function stir(e: PointerEvent) {
    const p = place(e);
    const wet = Math.hypot(p.a, p.b) < 0.95;
    if (wet && last && p.at > last.at) {
      const [va, vb] = [(p.a - last.a) / (p.at - last.at), (p.b - last.b) / (p.at - last.at)];
      sea.press(p.a, p.b, Math.min(70, Math.hypot(va, vb) * 9000), 0.12);
      for (const f of sea.floaters) {
        const near = 1 - Math.hypot(f.x / water.w - p.a, f.y / water.l - p.b) / 0.42;
        if (near > 0) {
          f.vx += Math.max(-60, Math.min(60, va * 14000)) * near;
          f.vy += Math.max(-60, Math.min(60, vb * 14000)) * near;
        }
      }
    }
    last = wet ? p : null;
  }
  function dip(e: PointerEvent) {
    const p = place(e);
    if (Math.hypot(p.a, p.b) < 0.95) sea.splash(p.a, p.b, 190, 6);
  }

  onMount(() => {
    paint = painter(canvas, { ...HOLE, z: SEAT + 12 });
    plain = !paint;
    // The blocks as pictures, in the colours of the moment.
    const colour = getComputedStyle(frame);
    BLOCKS.forEach(([, , , , fill], i) => {
      const c = colour.getPropertyValue(fill.slice(4, -1)).trim();
      const cube = `<rect x="-10" y="-22" width="27" height="26" rx="6" fill="${c}"/><rect x="-10" y="-22" width="27" height="26" rx="6" fill="#fff" opacity=".38"/><rect x="-14" y="-17" width="25" height="24" rx="5" fill="${c}"/><rect x="-14" y="-17" width="25" height="24" rx="5" fill="url(#d)"/>`;
      image(`<svg xmlns="http://www.w3.org/2000/svg" width="192" height="192" viewBox="-17 -25 36 36"><defs><linearGradient id="d" x1=".2" y1="0" x2=".4" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".12"/><stop offset=".5" stop-opacity="0"/><stop offset="1" stop-color="#3a1200" stop-opacity=".22"/></linearGradient></defs>${cube}</svg>`)
        .then((picture) => paint?.load(i + 1, picture), console.warn);
    });
    let turn = 0;
    let before = 0;
    const run = (ms: number) => {
      turn = requestAnimationFrame(run);
      const still = prefersReducedMotion.current;
      if (still) sea.level = level;
      const passed = still ? 0 : (ms - (before || ms)) / 1000;
      if (!still) sea.run(passed, level);
      const on = swim(passed);
      before = ms;
      // Whatever was flushed away is gone; new blocks come only with new rubbish.
      if (sea.flush < 0 && sea.floaters.length && sea.floaters.every((f) => f.sunk && !f.size)) sea.floaters = full ? fresh() : [];
      show();
      paint?.draw(sea, slime, on);
    };
    turn = requestAnimationFrame(run);
    return () => {
      cancelAnimationFrame(turn);
      paint?.free();
    };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (playing with the water is only for fun) -->
<div class="frame" bind:this={frame} onpointermove={stir} onpointerdown={dip} onpointerleave={() => (last = null)}>
<svg viewBox="-160 -372 330 452" aria-hidden="true">
  <defs>
    <linearGradient id="{id}-clay" gradientUnits="userSpaceOnUse" x1="-110" y1="0" x2="125" y2="0">
      <stop offset="0" stop-color="#cfbea8" /><stop offset="0.2" stop-color="#f3eadc" /><stop offset="0.46" stop-color="#fffdf8" /><stop offset="0.76" stop-color="#ece1d0" /><stop offset="0.94" stop-color="#cdbda8" /><stop offset="1" stop-color="#e2d3c0" />
    </linearGradient>
    <linearGradient id="{id}-box" gradientUnits="userSpaceOnUse" x1={corner - 48} y1="0" x2={corner + 160} y2="-40">
      <stop offset="0" stop-color="#c6b6a1" /><stop offset="0.17" stop-color="#d6c8b4" /><stop offset="0.27" stop-color="#fffaf1" /><stop offset="0.6" stop-color="#f7efe3" /><stop offset="1" stop-color="#e0d3c1" />
    </linearGradient>
    <linearGradient id="{id}-top" x1="0" y1="0" x2="1" y2="0.6"><stop offset="0" stop-color="#fffefb" /><stop offset="1" stop-color="#f3eadd" /></linearGradient>
    <linearGradient id="{id}-foot" gradientUnits="userSpaceOnUse" x1="0" y1="-20" x2="0" y2="56"><stop offset="0" stop-color="#9a7f63" stop-opacity="0" /><stop offset="1" stop-color="#9a7f63" stop-opacity="0.26" /></linearGradient>
    <linearGradient id="{id}-in" x1="0.2" y1="0" x2="0.7" y2="1"><stop offset="0" stop-color="#a8967f" /><stop offset="0.55" stop-color="#d8cab6" /><stop offset="1" stop-color="#f4ebde" /></linearGradient>
    <linearGradient id="{id}-water" x1="0.2" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="#4f97e6" /><stop offset="0.6" stop-color="#7cb8f5" /><stop offset="1" stop-color="#a9d4fb" /></linearGradient>
    <linearGradient id="{id}-dim" x1="0.2" y1="0" x2="0.4" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0.12" /><stop offset="0.5" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#3a1200" stop-opacity="0.22" /></linearGradient>
    <radialGradient id="{id}-far"><stop offset="0" style="stop-color:var(--shade, #3b2413)" stop-opacity="0.2" /><stop offset="0.35" style="stop-color:var(--shade, #3b2413)" stop-opacity="0.12" /><stop offset="0.7" style="stop-color:var(--shade, #3b2413)" stop-opacity="0.03" /><stop offset="1" style="stop-color:var(--shade, #3b2413)" stop-opacity="0" /></radialGradient>
    <radialGradient id="{id}-near"><stop offset="0.45" style="stop-color:var(--shade, #2e1a0c)" stop-opacity="0.3" /><stop offset="0.7" style="stop-color:var(--shade, #2e1a0c)" stop-opacity="0.13" /><stop offset="0.88" style="stop-color:var(--shade, #2e1a0c)" stop-opacity="0.03" /><stop offset="1" style="stop-color:var(--shade, #2e1a0c)" stop-opacity="0" /></radialGradient>
    <radialGradient id="{id}-touch"><stop offset="0.78" style="stop-color:var(--shade, #1f1006)" stop-opacity="0.55" /><stop offset="0.9" style="stop-color:var(--shade, #1f1006)" stop-opacity="0.2" /><stop offset="1" style="stop-color:var(--shade, #1f1006)" stop-opacity="0" /></radialGradient>
    <radialGradient id="{id}-gloss"><stop offset="0" stop-color="#fff" stop-opacity="0.95" /><stop offset="0.5" stop-color="#fff" stop-opacity="0.4" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></radialGradient>
    <linearGradient id="{id}-edge" x1="0" y1="0.2" x2="1" y2="0.8"><stop offset="0" stop-color="#fff" /><stop offset="0.45" stop-color="#fff" stop-opacity="0.75" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></linearGradient>
    <linearGradient id="{id}-glow" gradientUnits="userSpaceOnUse" x1="60" y1="0" x2="118" y2="0"><stop offset="0" stop-color="#ffb088" stop-opacity="0" /><stop offset="1" stop-color="#ffb088" stop-opacity="0.34" /></linearGradient>
    <clipPath id="{id}-body"><path d={body} /></clipPath>
    <clipPath id="{id}-tank"><path d={tank} /></clipPath>
    <clipPath id="{id}-back"><path d={tank} /><path d={deck} /></clipPath>
    <radialGradient id="{id}-pool-light"><stop offset="0" stop-color="#fff3e2" stop-opacity="0.13" /><stop offset="0.5" stop-color="#fff3e2" stop-opacity="0.06" /><stop offset="1" stop-color="#fff3e2" stop-opacity="0" /></radialGradient>
    <clipPath id="{id}-hole"><path d={hole} /></clipPath>
    <clipPath id="{id}-pool"><path d={slice(water)} /></clipPath>
  </defs>

  <!-- Light comes from the upper left: a long soft shadow away from it, a dark line where things touch. -->
  <g transform={onFloor}>
    <ellipse class="light" cx="20" cy="-40" rx="270" ry="250" fill={url('pool-light')} />
    <ellipse cx="62" cy="-66" rx="190" ry="176" fill={url('far')} />
    <ellipse cx="22" cy="-46" rx="122" ry="158" fill={url('near')} />
    <ellipse cx="3" cy="-38" rx="84" ry="126" fill={url('touch')} />
  </g>

  <path d={deck} fill={url('box')} />
  <path d={tank} fill={url('box')} />
  <!-- Shadows are the thing that casts them, moved down in thin steps. -->
  <g clip-path={url('tank')} fill="#7a5f45" opacity="0.55">{#each steps(16, 1.5) as d (d)}<path d={capEdge} transform="translate(2 {d})" opacity="0.045" />{/each}</g>
  <g clip-path={url('tank')}>
    <ellipse cx={corner + 38} cy="-196" rx="13" ry="76" fill={url('gloss')} opacity="0.8" transform="rotate(-2 {corner + 38} -196)" />
  </g>
  <g clip-path={url('back')}>
    <!-- The seat keeps light away from the tank behind it. -->
    <g fill="#7a5f45">{#each steps(14, 2) as d (d)}<path d={seatEdge} transform="translate({-d * 0.3} {-d})" opacity="0.022" />{/each}</g>
  </g>
  <g transform={onFront(18, FRONT, 262)}>
    <rect x="-17" y="-17" width="34" height="34" rx="5" fill="#c4f36b" />
    <rect x="-14" y="-14" width="28" height="28" rx="3" fill="none" stroke="#7fa832" stroke-width="1.2" stroke-dasharray="3 2.3" />
    <rect x="-8.5" y="-8" width="5.6" height="16" rx="2.8" fill="#17130f" /><rect x="3" y="-8" width="5.6" height="16" rx="2.8" fill="#17130f" />
  </g>
  <g transform={onFront(-64, FRONT, 288)}>
    <ellipse cx="2" cy="4" rx="11" ry="10" fill="#7a5f45" opacity="0.28" />
    <g class={['lever', { pulled }]}>
      <rect x="-8" y="-5" width="46" height="15" rx="7.5" style="fill:var(--brand-text-on-light)" />
      <rect x="-9" y="-8" width="46" height="15" rx="7.5" style="fill:var(--orange)" />
      <rect x="-4" y="-5.5" width="34" height="4" rx="2" fill="#fff" opacity="0.35" />
    </g>
  </g>
  <path d={cap} fill={url('box')} />
  <path d={capTop} fill={url('top')} stroke={url('edge')} stroke-width="2.4" />

  <path d={body} fill={url('clay')} />
  <g clip-path={url('body')}>
    <g fill="#7a5f45">{#each steps(24, 2) as d (d)}<path d={seatEdge} transform="translate({-d * 0.12} {d})" opacity="0.024" />{/each}</g>
    <path d={body} fill={url('foot')} />
    <path d={body} fill={url('glow')} />
    <ellipse cx="12" cy="2" rx="17" ry="40" fill={url('gloss')} opacity="0.85" transform="rotate(4 12 2)" />
  </g>

  <!-- A thin gap between bowl and seat. -->
  <path d={slice({ w: 96, l: 120, y: 4, z: SEAT - 8 })} fill="#6d563f" opacity="0.6" />
  <path d={seat} fill={url('clay')} />
  <path d={seat} fill={url('glow')} />
  <path d={seatTop} fill={url('top')} stroke={url('edge')} stroke-width="2.4" />
  <path d={hole} fill={url('in')} />
  {#if plain}<g clip-path={url('hole')}><path d={slice(water)} fill={url('water')} /></g>{/if}
  <!-- Under the canvas: whoever stands in the water is in front of the far edge. -->
  <path d={lip} fill-rule="evenodd" fill="#cdbca6" opacity="0.55" />
</svg>
<canvas bind:this={canvas} style="left:{((BOX.x + 160) / 330) * 100}%;top:{((BOX.y + 372) / 452) * 100}%;width:{(BOX.w / 330) * 100}%;height:{(BOX.h / 452) * 100}%"></canvas>
<svg class="over" viewBox="-160 -372 330 452" aria-hidden="true">
  <g clip-path={url('hole')}>
    {#each plain ? blocks.filter((b) => b.fill) : [] as b, i (i)}
      {const [x, y] = $derived(see(b.x, MIDDLE + b.y, b.z))}
      <g transform="translate({x} {y})">
        <ellipse cx="1" cy="5" rx={16 * b.size} ry={6 * b.size} fill="#1d5ea8" opacity="0.35" />
        <g transform="rotate({b.turn}) scale({b.size})">
          <rect x="-10" y="-22" width="27" height="26" rx="6" style="fill:{b.fill}" /><rect x="-10" y="-22" width="27" height="26" rx="6" fill="#fff" opacity="0.38" />
          <rect x="-14" y="-17" width="25" height="24" rx="5" style="fill:{b.fill}" /><rect x="-14" y="-17" width="25" height="24" rx="5" fill={url('dim')} />
        </g>
      </g>
    {/each}
  </g>
  {#each drops as d, i (i)}
    {const [x, y] = $derived(see(d.x, d.y, d.z))}
    <circle cx={x} cy={y} r={d.r} fill="#7cb8f5" /><circle cx={x - d.r * 0.3} cy={y - d.r * 0.3} r={d.r * 0.4} fill="#fff" opacity="0.85" />
  {/each}
</svg>
</div>

<style>
  /* On a dark floor a shadow needs some light around it to be seen. */
  :global(:root[data-theme='dark']) svg { --shade: #000; }
  :global(:root[data-theme='light']) .light { display: none; }
  .frame { position: relative; }
  canvas { position: absolute; display: block; }
  .over { position: absolute; inset: 0; }
  svg { display: block; width: 100%; height: auto; overflow: visible; }
  .lever { transition: transform 0.5s cubic-bezier(0.3, 1.5, 0.6, 1); }
  .lever.pulled { transform: rotate(24deg); transition-duration: 0.14s; }
</style>
