<script lang="ts">
  /**
   * New Year. Night falls over the window, Belly comes on stage (Mascot.svelte
   * moves him, moves.ts plays him) and this brings the rest: paper hat, horn,
   * fireworks, confetti. Holding the button down until its outline is full ends it.
   */
  import { onMount } from 'svelte';
  import { cubicInOut } from 'svelte/easing';
  import { fade } from 'svelte/transition';
  import { SHOW } from '../mascot/moves';
  import { Blowout } from './blowout';
  import { clock } from './clock';
  import { Confetti, Fireworks } from './fireworks';
  import { stageLine, t } from './i18n';
  import { pop } from './motion';
  import { bang, toot } from './noises';
  import { HAT, partyHat } from './partyhat';
  import { endParty, whim } from './whims.svelte';

  let back: HTMLCanvasElement;
  let front: HTMLCanvasElement;
  let line = $state('');
  /** Seconds into the new year's first minute; stands still until midnight. */
  let c = 0;
  let over = false;

  let sound: AudioContext | null = null;
  /** Browsers may keep it silent until something was clicked. Then it is a silent party. */
  function play(f: (s: AudioContext) => void) {
    if (sound?.state === 'running') f(sound);
  }
  const sky = new Fireworks((kind) => play((s) => bang(s, s.currentTime + 0.12, kind === 'crackle' || kind === 'words')));
  const paper = new Confetti();
  const horn = new Blowout();
  let air = 0;

  interface Spot { x: number; y: number }
  /** Where his head and lips are right now, in the window. */
  function look() {
    const star = document.querySelector('[data-star]');
    const at = (name: string): Spot | null => {
      const b = star?.querySelector(`[data-spot=${name}]`)?.getBoundingClientRect();
      return b ? { x: b.left + b.width / 2, y: b.top + b.height / 2 } : null;
    };
    const [l, r, lips] = [at('left'), at('right'), at('lips')];
    if (!l || !r || !lips) return null;
    return { x: (l.x + r.x) / 2, y: (l.y + r.y) / 2, turn: Math.atan2(r.y - l.y, r.x - l.x), wide: Math.hypot(r.x - l.x, r.y - l.y), lips };
  }
  /** Pixels for one unit of his drawing. Follows slowly: paper does not stretch when he does. */
  let unit = 0;
  const cap = { is: 'none' as 'none' | 'on' | 'off', x: 0, y: 0, a: 0, vx: 0, vy: 0, va: 0, size: 0, vs: 0 };
  const roll = { is: 'none' as 'none' | 'comes' | 'on' | 'off', x: 0, y: 0, a: 0, vx: 0, vy: 0, va: 0, left: 0 };
  const COMES = 0.75;
  const FALL = 1500;
  let lastHead: Spot | null = null;

  function gear(dt: number) {
    const head = look();
    if (!head) return;
    const now = head.wide / 176;
    unit += (now - (unit || now)) * Math.min(1, dt * 3) + (unit ? 0 : now);
    if (cap.is === 'none' && c >= SHOW.hat + 0.06 && !over) {
      Object.assign(cap, { is: 'on', x: head.x, y: head.y, a: head.turn, vs: 16 });
      paper.throw(head.x, head.y - 20, 0, 26);
    }
    if (cap.is === 'on') {
      cap.vs += ((1 - cap.size) * 260 - cap.vs * 15) * dt;
      cap.size += cap.vs * dt;
      // Sits on the head, held by a rubber band: thrown up it comes off a little and is pulled back.
      const was = lastHead ?? head;
      const vy = Math.max(-1500, Math.min(1500, (head.y - was.y) / Math.max(dt, 0.004)));
      cap.vy += (FALL + Math.max(0, head.y - cap.y) * 260) * dt;
      cap.vy *= 1 - 3 * dt;
      cap.y += cap.vy * dt;
      if (cap.y >= head.y) {
        cap.y = head.y;
        cap.vy = Math.min(vy, -0.25 * Math.max(0, cap.vy - vy) + vy);
      }
      cap.vx = (head.x - was.x) / Math.max(dt, 0.004);
      cap.x = head.x;
      cap.va += ((head.turn - cap.a) * 420 - cap.va * 17 - Math.max(-900, Math.min(900, cap.vx)) * 0.02) * dt;
      cap.a += cap.va * dt;
      if (c >= SHOW.drop + 0.2 || over) Object.assign(cap, { is: 'off', vx: 190, vy: -260, va: 2.6 });
    } else if (cap.is === 'off') fall(cap, dt);
    lastHead = { x: head.x, y: head.y };

    const rest = head.turn + 0.2;
    if (roll.is === 'none' && c >= SHOW.horn + 0.2 && !over) {
      // Thrown to him from the wings, in one arc that ends at his lips.
      const from = { x: head.lips.x + innerWidth * 0.42, y: head.lips.y - 40 };
      Object.assign(roll, { is: 'comes', ...from, a: rest + 7.2, va: -7.2 / COMES, vx: (head.lips.x - from.x) / COMES, vy: (head.lips.y - from.y) / COMES - (FALL * COMES) / 2, left: COMES });
    }
    if (roll.is === 'comes') {
      fall(roll, dt);
      roll.left -= dt;
      // He moves a bit himself, so the last piece of the way leads to where he is now.
      const close = Math.max(0, 1 - roll.left / 0.25) * Math.min(1, dt * 22);
      roll.x += (head.lips.x - roll.x) * close;
      roll.y += (head.lips.y - roll.y) * close;
      if (roll.left <= 0) roll.is = 'on';
    } else if (roll.is === 'on') {
      roll.x += (head.lips.x - roll.x) * Math.min(1, dt * 60);
      roll.y += (head.lips.y - roll.y) * Math.min(1, dt * 60);
      roll.va += ((rest - roll.a) * 500 - roll.va * 26) * dt;
      roll.a += roll.va * dt;
      if (c >= SHOW.sober + 0.55 || over) Object.assign(roll, { is: 'off', vx: 120, vy: -60, va: 2.2 });
    } else if (roll.is === 'off') fall(roll, dt);
    const blows = roll.is === 'on' && SHOW.blows.some(([from, long]) => c >= from && c < from + long);
    air += ((blows ? 1 : 0) - air) * Math.min(1, dt * (blows ? 26 : 16));
    horn.step(air < 0.02 ? 0 : air, dt);
  }
  function fall(o: typeof cap | typeof roll, dt: number) {
    o.vy += FALL * dt;
    o.x += o.vx * dt;
    o.y += o.vy * dt;
    o.a += o.va * dt;
  }

  /** Points along the figures of the year. */
  function figures(text: string) {
    const w = Math.min(640, innerWidth * 0.62);
    const s = document.createElement('canvas');
    [s.width, s.height] = [640, 240];
    const g = s.getContext('2d', { willReadFrequently: true })!;
    g.font = `600 232px ${getComputedStyle(document.documentElement).getPropertyValue('--display') || 'sans-serif'}`;
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillText(text, 320, 128, 640);
    const d = g.getImageData(0, 0, 640, 240).data;
    const points: Spot[] = [];
    for (let y = 4; y < 240; y += 8) for (let x = 4; x < 640; x += 8) if (d[(y * 640 + x) * 4 + 3]! > 120) points.push({ x: innerWidth / 2 + ((x - 320 + Math.random() * 3) * w) / 640, y: innerHeight * 0.25 + ((y - 120 + Math.random() * 3) * w) / 640 });
    return points;
  }

  const once = (at: number, dt: number) => c - dt < at && c >= at;
  let volley = 0;
  function direct(dt: number) {
    for (const [from, long] of SHOW.blows) {
      if (!once(from, dt)) continue;
      play((s) => toot(s, s.currentTime + 0.01, long));
      shot();
      if (long > 1) for (const way of [1, -1]) paper.throw(way > 0 ? -10 : innerWidth + 10, innerHeight * 0.86, way, 45);
    }
    // A volley with room to breathe, and silence before the last one.
    if (c > SHOW.blows[2][0] + 0.4 && c < SHOW.year - 1.2 && (volley -= dt) < 0) {
      shot();
      volley = 0.35 + Math.random() * 0.5;
    }
    if (once(SHOW.year - 0.85, dt)) sky.launch(innerWidth / 2, innerHeight * 0.25, innerHeight, 'words', figures(String(clock().getFullYear())));
    if (once(SHOW.granted - 0.5, dt)) sky.rewrite(figures('+1 TB'));
    if (once(SHOW.granted + 0.3, dt)) for (const way of [1, -1]) paper.throw(way > 0 ? -10 : innerWidth + 10, innerHeight * 0.86, way, 45);
    for (const [at, x] of [[0.3, 0.12], [0.6, 0.88]] as const) if (once(SHOW.year + at, dt) || once(SHOW.granted + at, dt)) sky.launch(innerWidth * x, innerHeight * (0.2 + Math.random() * 0.2), innerHeight, 'willow');
    const says = stageLine(c);
    if (says !== line) line = says;
    if (c >= SHOW.end) endParty();
  }
  function shot() {
    // Not two in a row at the same side.
    side = -side;
    sky.launch(innerWidth * (0.5 + side * (0.1 + Math.random() * 0.33)), innerHeight * (0.1 + Math.random() * 0.3), innerHeight);
  }
  let side = 1;

  function count(g: CanvasRenderingContext2D) {
    const d = clock();
    const left = 60 - d.getSeconds() - d.getMilliseconds() / 1000;
    const n = Math.ceil(left);
    if (whim.mood !== 'countdown' || n > 10 || n < 1) return;
    const t = n - left;
    // Comes a little too big, settles, and makes room for the next.
    const size = 1 + 0.22 * Math.exp(-t * 9) - 0.05 * t;
    g.save();
    g.translate(innerWidth / 2, innerHeight * 0.26);
    g.scale(size, size);
    g.globalAlpha = Math.min(1, t * 9) * Math.min(1, (1 - t) * 6);
    g.fillStyle = '#f7f3ea';
    g.font = `300 ${Math.min(210, innerHeight * 0.28)}px ${getComputedStyle(document.documentElement).getPropertyValue('--display') || 'sans-serif'}`;
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillText(String(n), 0, 0);
    g.restore();
  }

  function clean(canvas: HTMLCanvasElement) {
    const k = Math.min(2, devicePixelRatio || 1);
    const [w, h] = [Math.round(innerWidth * k), Math.round(innerHeight * k)];
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    const g = canvas.getContext('2d')!;
    g.setTransform(k, 0, 0, k, 0, 0);
    g.clearRect(0, 0, innerWidth, innerHeight);
    return g;
  }
  onMount(() => {
    try {
      sound = new AudioContext();
      sound.resume().catch(() => {});
    } catch { /* No sound here. */ }
    let before = performance.now();
    let frame = requestAnimationFrame(function run(ms) {
      frame = requestAnimationFrame(run);
      const dt = Math.min(0.05, Math.max(0, ms - before) / 1000);
      before = ms;
      if (whim.mood === 'newyear') c += dt;
      else if (whim.mood !== 'countdown') over = true;
      if (!over && whim.mood === 'newyear') direct(dt);
      for (let left = dt; left > 0; left -= 1 / 120) {
        sky.step(Math.min(1 / 120, left));
        paper.step(Math.min(1 / 120, left), innerHeight);
      }
      gear(dt);
      hold(dt);
      const g = clean(back);
      sky.draw(g, 1);
      count(g);
      const f = clean(front);
      if (cap.is !== 'none' && cap.size > 0.02) {
        const s = unit * 1.06;
        f.save();
        f.translate(cap.x, cap.y);
        f.rotate(cap.a);
        f.scale(s * (0.6 + 0.4 * cap.size), s * cap.size);
        f.imageSmoothingQuality = 'high';
        f.drawImage(partyHat(), -HAT.x, -HAT.y - 6);
        f.restore();
      }
      if (roll.is !== 'none') {
        f.save();
        f.translate(roll.x, roll.y);
        f.rotate(roll.a);
        f.scale(unit, unit);
        horn.draw(f, air);
        f.restore();
      }
      paper.draw(f, 1);
    });
    // Whatever you were typing: it must not reach the page nobody can see.
    const key = (e: KeyboardEvent) => {
      // Closing or leaving the app is always allowed.
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      if (['Escape', 'Enter', ' '].includes(e.key)) press(true);
    };
    window.addEventListener('keydown', key, { capture: true });
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener('keydown', key, { capture: true });
      sound?.close().catch(() => {});
    };
  });
  /** How much of the outline is full. Let go too early and it runs back. */
  let full = $state(0);
  let held = $state(false);
  /** A short tap: says what to do instead. */
  let hint = $state(false);
  let forget: ReturnType<typeof setTimeout>;
  const HOLD = 1.1;
  const RIM = 'M56 1.5H94A16.5 16.5 0 0 1 94 34.5H18A16.5 16.5 0 0 1 18 1.5Z';
  function press(down: boolean) {
    if (held === down) return;
    held = down;
    clearTimeout(forget);
    if (down) hint = true;
    else forget = setTimeout(() => (hint = false), 1600);
  }
  function hold(dt: number) {
    if (over) return;
    full = Math.max(0, Math.min(1, full + (held ? dt / HOLD : -dt / 0.35)));
    if (full === 1) endParty();
  }
</script>

<svelte:window onkeyup={() => press(false)} onpointerup={() => press(false)} onpointercancel={() => press(false)} onblur={() => press(false)} />
<div class="night" transition:fade={{ duration: 900, easing: cubicInOut }}><canvas bind:this={back} aria-hidden="true"></canvas></div>
<div class="fore" out:fade={{ duration: 900, easing: cubicInOut }}>
  <canvas bind:this={front} aria-hidden="true"></canvas>
  <div class="line" aria-live="polite">{#key line}{#if line}<p class="voice" transition:pop>{line}</p>{/if}{/key}</div>
  <button class={['skip', { held }]} aria-label="{t('show_skip')}: {t('show_hold')}" onpointerdown={() => press(true)} in:fade={{ delay: 900, duration: 400 }}>
    <!-- Starts at the top and goes all the way round. -->
    <svg viewBox="0 0 112 36" aria-hidden="true"><path class="track" d={RIM} /><path d={RIM} pathLength="1" stroke-dasharray="1 1" stroke-dashoffset={1 - full} opacity={full ? 1 : 0} /></svg>
    {#key hint}<span transition:fade={{ duration: 160 }}>{t(hint ? 'show_hold' : 'show_skip')}</span>{/key}
  </button>
</div>

<style>
  .night { position: fixed; inset: 0; z-index: 2; background: linear-gradient(#090a12, #12121c 70%, #191720); }
  .fore { position: fixed; inset: 0; z-index: 5; pointer-events: none; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
  .line { position: absolute; inset: auto 0 20px; display: grid; justify-items: center; }
  .line p { grid-area: 1 / 1; padding: 5px 18px 6px; border-radius: 17px; background: #2b2a31; color: #f7f3ea; white-space: nowrap; }
  .skip { position: absolute; right: 24px; bottom: 20px; width: 112px; height: 36px; display: grid; place-items: center; padding: 0; border: 0; border-radius: 18px; background: rgb(255 255 255 / 0.06); color: #f7f3ea; font-size: var(--small); opacity: 0.7; pointer-events: auto; touch-action: none; transition: opacity 0.2s, transform 0.2s, background 0.2s; }
  .skip:hover, .skip.held { opacity: 1; background: rgb(255 255 255 / 0.1); }
  .skip.held { transform: scale(0.97); }
  .skip svg { position: absolute; inset: 0; fill: none; stroke: #f7f3ea; stroke-width: 2; stroke-linecap: round; }
  .skip .track { stroke-opacity: 0.16; stroke-width: 1; }
  .skip span { grid-area: 1 / 1; }
</style>
