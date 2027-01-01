<script lang="ts">
  /**
   * Snowfall behind the page, snow on top of one box, and snowballs. Both canvases
   * ignore pointer events. Input is read from window listeners instead.
   */
  import { untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { animate } from '../frames';
  import { wish } from './clock';
  import { ledges } from './season.svelte';
  import { Ball, burst, Drift, moveCrumbs, powder, STEP, type Crumb, type Edge } from './snow';
  import { paintBall, type Tint } from './snowball';
  import { app, isDark, type View } from './state.svelte';

  let { on }: { on: boolean } = $props();
  let back: HTMLCanvasElement;
  let front: HTMLCanvasElement;
  /** Snow amount outside the overview: a thin layer and fewer flakes, since those pages are for picking files. */
  const THIN = 0.34;
  let drift = new Drift();
  /** Saved drifts of the other pages and when each was last shown. */
  const drifts = new Map<View, { drift: Drift; left: number }>();
  let page: View | null = null;
  /** 1 on the overview, 0 elsewhere, interpolated during the transition. */
  let thick = 1;
  /** Opacity factor. 0 once the box has scrolled behind the top of its page. */
  let veil = 1;
  let edge: Edge | null = null;
  let balls: Ball[] = [];
  /** Snowfall intensity, 0 to 1. Rises slowly and falls faster. */
  let amount = 0;
  let shown = 1;
  let crumbs: Crumb[] = [];
  /** `vx`, `vy`: pointer velocity in pixels per second, used to push nearby flakes. */
  const mouse = { x: -99, y: -99, vx: 0, vy: 0, at: 0, down: false, way: 1 };

  interface Flake { x: number; y: number; r: number; fall: number; sway: number; pace: number; phase: number; alpha: number; vx: number; vy: number }
  const flake = (y: number): Flake => {
    // Distant flakes are smaller, slower and fainter.
    const near = Math.random();
    return { x: Math.random() * innerWidth, y, r: 0.6 + near * 1.15, fall: 15 + near * 24, sway: 6 + Math.random() * 13, pace: 0.35 + Math.random() * 0.6, phase: Math.random() * 7, alpha: 0.32 + near * 0.42, vx: 0, vy: 0 };
  };
  let flakes: Flake[] = [];
  let time = 0;

  // The light theme needs cool shades for white snow to be visible.
  const paint = $derived(isDark()
    ? { flake: '236,240,246', top: '#f4f1ea', low: '#cdd2da', line: 'rgba(255,255,255,0.5)', shade: 'rgba(120,130,150,0.4)', under: '70,82,106', ball: { lit: [250, 248, 243], dim: [122, 136, 160] } as Tint }
    : { flake: '142,158,184', top: '#fffefb', low: '#dfe5ec', line: 'rgba(118,132,156,0.6)', shade: 'rgba(134,148,172,0.32)', under: '112,130,160', ball: { lit: [255, 255, 254], dim: [158, 174, 200] } as Tint });

  function fit() {
    // The flakes are soft dots, so one pixel per point is enough and saves memory.
    size(back, { x: 0, y: 0, w: innerWidth, h: innerHeight }, 1);
    drawn = '';
    const n = Math.min(130, Math.round((innerWidth * innerHeight) / 11000));
    while (flakes.length < n) flakes.push(flake(still ? Math.random() * innerHeight : -6 - Math.random() * innerHeight * 0.55));
    flakes.length = n;
  }
  interface Area { x: number; y: number; w: number; h: number }
  /** Makes the canvas cover an area of the window. Drawing still uses window coordinates. */
  function size(c: HTMLCanvasElement, a: Area, k: number) {
    const [w, h] = [Math.round(a.w * k), Math.round(a.h * k)];
    if (c.width !== w) c.width = w;
    if (c.height !== h) c.height = h;
    Object.assign(c.style, { width: `${a.w}px`, height: `${a.h}px`, transform: `translate(${a.x}px,${a.y}px)` });
    c.getContext('2d')!.setTransform(k, 0, 0, k, -a.x * k, -a.y * k);
  }
  /** The part of the window that needs the front canvas: a strip along the box, or everything while snow flies. */
  function covered(): Area {
    const all = { x: 0, y: 0, w: innerWidth, h: innerHeight };
    if (!edge) return balls.length || crumbs.length ? all : { x: 0, y: 0, w: 1, h: 1 };
    const [ABOVE, BELOW, SIDE] = [110, 40, 30];
    const a = { x: Math.floor(edge.x) - SIDE, y: Math.floor(edge.y) - ABOVE, w: Math.ceil(edge.w) + 2 * SIDE, h: ABOVE + BELOW };
    const fits = (o: { x: number; y: number }, r: number) => o.x - r > a.x && o.x + r < a.x + a.w && o.y - r > a.y && o.y + r < a.y + a.h;
    return balls.every((b) => fits(b, b.size * 1.5 + 4)) && crumbs.every((c) => fits(c, c.r + 2)) ? a : all;
  }
  /** State of the front canvas when it was last drawn, and when that was. */
  let drawn = '';
  let drawnAt = 0;
  let scrolled = -1e9;
  const calm = () => !crumbs.length && balls.every((b) => b.state === 'lying' && Math.abs(b.vx) < 2)
    && Math.hypot(mouse.vx, mouse.vy) < 15 && performance.now() - scrolled > 200;

  let lies: HTMLElement | null = null;
  const hosts = new WeakMap<HTMLElement, HTMLElement>();
  /** Returns the scroll container of the box. */
  function hostOf(el: HTMLElement) {
    let host = hosts.get(el);
    if (host) return host;
    host = el.parentElement ?? el;
    while (host.parentElement && !/auto|scroll/.test(getComputedStyle(host).overflowY)) host = host.parentElement;
    hosts.set(el, host);
    return host;
  }
  /** Switches to the drift of another page. Balls left behind are merged into the old drift. */
  function turnTo(view: View) {
    if (page) {
      for (const b of balls) if (edge && b.over) drift.mound(b.x - edge.x, b.mass * 0.85);
      drifts.set(page, { drift, left: performance.now() });
      shown = 0;
    } else thick = view === 'check' ? 1 : 0;
    page = view;
    balls = [];
    crumbs = [];
    lies = edge = null;
    const old = drifts.get(view);
    drift = old?.drift ?? new Drift(view === 'check' ? 1 : THIN);
    if (old && on) drift.pass((performance.now() - old.left) / 1000);
  }
  const corners = new WeakMap<HTMLElement, number>();
  function findEdge() {
    if (app.view !== page) turnTo(app.view);
    let best: DOMRect | null = null;
    let on: HTMLElement | null = null;
    for (const el of ledges) {
      const b = el.getBoundingClientRect();
      if (b.width > 160 && b.height > 30 && (!best || b.top < best.top)) [best, on] = [b, el];
    }
    if (on && !corners.has(on)) corners.set(on, parseFloat(getComputedStyle(on).borderTopLeftRadius) || 0);
    // On scroll, everything lying on the box moves with it.
    if (edge && best && on === lies) {
      const [dx, dy] = [best.left - edge.x, best.top - edge.y];
      if (dx || dy) for (const o of [...balls.filter((b) => b.state !== 'held'), ...crumbs]) {
        o.x += dx;
        o.y += dy;
      }
    }
    lies = on;
    edge = best && { x: best.left, y: best.top, w: best.width, r: corners.get(on!) };
    if (!edge) return;
    veil = Math.max(0, Math.min(1, 1 - (hostOf(on!).getBoundingClientRect().top - edge.y) / 12));
    const first = !drift.width;
    drift.resize(edge.w, edge.r);
    // Dev only: `#deep=1` in `npm run ui` starts at full depth.
    if (first && wish('deep')) drift.settle();
  }

  function drawFlakes() {
    const g = back.getContext('2d')!;
    g.clearRect(0, 0, innerWidth, innerHeight);
    if (!amount) return;
    for (const [i, f] of flakes.entries()) {
      const alpha = f.alpha * amount * (i % 10 < 3 ? 1 : thick);
      if (alpha < 0.01) continue;
      g.fillStyle = `rgba(${paint.flake},${alpha})`;
      g.beginPath();
      g.arc(f.x + Math.sin(time * f.pace + f.phase) * f.sway, f.y, f.r, 0, 7);
      g.fill();
    }
  }
  /** Position dependent jitter for a hand-drawn look. */
  const hand = (i: number) => Math.sin(i * 0.83) * 0.4 + Math.sin(i * 0.31 + 2) * 0.7;
  /** Draws a smooth curve through the midpoints between points. */
  function curve(g: CanvasRenderingContext2D, p: (i: number) => [number, number], n: number) {
    for (let i = 1; i < n; i++) {
      const [a, b] = [p(i), p(i + 1)];
      g.quadraticCurveTo(a[0], a[1], (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
    }
  }
  function drawSnow() {
    // Settled snow only grows, which is too slow to need every frame.
    const now = `${edge?.x} ${edge?.y} ${edge?.w} ${shown.toFixed(2)} ${veil} ${paint.top} ${balls.length}`;
    if (now === drawn && calm() && performance.now() - drawnAt < 250) return;
    drawn = now;
    drawnAt = performance.now();
    const g = front.getContext('2d')!;
    size(front, covered(), Math.min(2, devicePixelRatio || 1));
    g.clearRect(0, 0, innerWidth, innerHeight);
    const seen = shown * veil;
    if (seen < 0.01) return;
    g.globalAlpha = seen;
    // Balls on the box are drawn behind the snow they sit in.
    const inside = balls.filter((b) => b.size > 1.2 && edge && b.over);
    for (const b of inside) drawBall(g, b);
    if (edge) {
      const { x, y } = edge;
      const { h } = drift;
      const n = h.length - 1;
      const top = (i: number): [number, number] => [x + i * STEP, y + drift.base(i * STEP) - h[i]! - hand(i) * Math.min(1, h[i]! / 7)];
      // Overhangs the edge, more where the snow is deeper.
      const low = (i: number): [number, number] => [x + (n - i) * STEP, y + drift.base((n - i) * STEP) + Math.min(6, h[n - i]! * 0.26) * (0.75 + 0.45 * hand((n - i) * 0.55))];
      g.beginPath();
      g.moveTo(...top(0));
      curve(g, top, n);
      g.lineTo(...top(n));
      curve(g, low, n);
      g.closePath();
      const fill = g.createLinearGradient(0, y - 20, 0, y + 6);
      fill.addColorStop(0, paint.top);
      fill.addColorStop(0.55, paint.top);
      fill.addColorStop(1, paint.low);
      g.fillStyle = fill;
      g.fill();
      if (inside.length) {
        // Ball shadows on the surrounding snow.
        g.save();
        g.clip();
        for (const b of inside) {
          const foot = b.y + b.size * 0.85;
          const near = Math.max(0, 1 - (b.seat(drift, edge) - b.y) / 40);
          const wide = b.size * 1.25 + 3;
          const dark = g.createRadialGradient(b.x + b.size * 0.12, foot, 0, b.x + b.size * 0.12, foot, wide);
          dark.addColorStop(0, `rgba(${paint.under},${0.42 * near})`);
          dark.addColorStop(1, `rgba(${paint.under},0)`);
          g.fillStyle = dark;
          g.fillRect(b.x - wide * 1.2, foot - wide, wide * 2.4, wide * 2);
        }
        g.restore();
      }
      g.lineCap = g.lineJoin = 'round';
      // The outline has occasional gaps for a hand-drawn look.
      g.strokeStyle = paint.line;
      g.lineWidth = 1.1;
      g.beginPath();
      for (let i = 1; i < n; i++) {
        if (h[i]! < 1.2 || i % 37 === 11) continue;
        const [a, b, c] = [top(i - 1), top(i), top(i + 1)];
        g.moveTo((a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
        g.quadraticCurveTo(b[0], b[1], (b[0] + c[0]) / 2, (b[1] + c[1]) / 2);
      }
      g.stroke();
      g.strokeStyle = paint.shade;
      g.beginPath();
      for (let i = 4; i < n - 4; i += 17) {
        const deep = Math.min(h[i]!, h[i + 3]!);
        if (deep < 8 * drift.deep || deep < 4) continue;
        const [sx, sy] = [x + i * STEP + hand(i) * 5, y - deep * 0.42 + hand(i + 3) * 2];
        g.moveTo(sx, sy);
        g.quadraticCurveTo(sx + 6, sy + 2.4, sx + 12, sy + 0.4);
      }
      g.stroke();
    }
    for (const b of balls) if (b.size > 1.2 && !inside.includes(b)) drawBall(g, b);
    for (const c of crumbs) {
      g.globalAlpha = seen * Math.min(1, (c.life - c.age) * 4) * (c.fine ? 0.85 : 1);
      g.fillStyle = c.fine && !isDark() ? `rgb(${paint.flake})` : paint.low;
      g.beginPath();
      g.arc(c.x, c.y, c.r, 0, 7);
      g.fill();
      if (c.fine) continue;
      g.fillStyle = paint.top;
      g.beginPath();
      g.arc(c.x - c.r * 0.18, c.y - c.r * 0.22, c.r * 0.8, 0, 7);
      g.fill();
    }
    g.globalAlpha = 1;
  }
  /** Cached ball images, repainted only after rotation, growth or a theme change. */
  const pictures = new WeakMap<Ball, { c: HTMLCanvasElement; size: number; turn: number; tint: Tint; wide: number }>();
  function drawBall(g: CanvasRenderingContext2D, b: Ball) {
    let p = pictures.get(b);
    const tint = paint.ball;
    if (!p || p.tint !== tint || Math.abs(p.size - b.size) > 0.08 || Math.abs(p.turn - b.turn) > 0.01) {
      const c = p?.c ?? document.createElement('canvas');
      p = { c, size: b.size, turn: b.turn, tint, wide: paintBall(c, b.size, b.turn, Math.min(2, devicePixelRatio || 1), tint) };
      pictures.set(b, p);
    }
    g.drawImage(p.c, b.x - p.wide / 2, b.y - p.wide / 2, p.wide, p.wide);
  }

  /** Radius in pixels within which the pointer pushes flakes. */
  const DRAUGHT = 95;
  function step(dt: number) {
    time += dt;
    thick += ((page === 'check' ? 1 : 0) - thick) * Math.min(1, 1.6 * dt);
    amount = on ? Math.min(1, amount + dt / 5) : Math.max(0, amount - dt / 1.4);
    shown += ((on ? 1 : 0) - shown) * Math.min(1, dt * (on ? 6 : 2.6));
    // Pointer wind decays quickly.
    const calm = Math.max(0, 1 - 7 * dt);
    mouse.vx *= calm;
    mouse.vy *= calm;
    const windy = Math.hypot(mouse.vx, mouse.vy) > 15;
    for (const [i, f] of flakes.entries()) {
      const before = f.y;
      const x = f.x + Math.sin(time * f.pace + f.phase) * f.sway;
      if (windy) {
        const near = 1 - Math.hypot(x - mouse.x, f.y - mouse.y) / DRAUGHT;
        if (near > 0) {
          const take = near * near * Math.min(1, 9 * dt);
          f.vx += (mouse.vx * 0.32 - f.vx) * take;
          f.vy += (mouse.vy * 0.32 - f.vy) * take;
        }
      }
      f.vx -= f.vx * 1.1 * dt;
      f.vy -= f.vy * 1.6 * dt;
      f.x += f.vx * dt;
      f.y += (f.fall + f.vy) * dt;
      const over = edge && x > edge.x && x < edge.x + edge.w;
      const top = over ? edge!.y - drift.top(x - edge!.x) : Infinity;
      if (before < top && f.y >= top) {
        drift.land(x - edge!.x, f.r);
        flakes[i] = flake(-6);
      } else if (f.y > innerHeight + 6 || f.x < -40 || f.x > innerWidth + 40) flakes[i] = flake(-6);
    }
    if (on) drift.step(dt, amount);
    else drift.melt(dt);
    crumbs = moveCrumbs(crumbs, dt).filter((c) => {
      if (!edge || c.vy <= 0 || c.x <= edge.x || c.x >= edge.x + edge.w) return true;
      // Crumbs that land on the snow are removed.
      const deep = c.y - (edge.y - drift.top(c.x - edge.x));
      return deep < 0 || deep > 14;
    });
    const room = { w: innerWidth, h: innerHeight };
    for (const b of balls) {
      const from = b.x;
      if (b.state === 'held') b.follow(mouse.x, mouse.y, dt, drift, edge);
      else if (b.state === 'rolled' && edge) b.roll(mouse.x + mouse.way * b.r * 0.7, dt, drift, edge);
      else {
        const end = b.step(dt, drift, edge, room);
        if (!end) {
          gather(b, from);
          continue;
        }
        crumbs.push(...burst(b.x, b.y + b.r * 0.5, b.r, b.vx));
        if (end === 'snow') drift.mound(b.x - edge!.x, b.mass * 0.85);
        b.mass = 0;
      }
      gather(b, from);
    }
    // Balls that meet merge.
    for (const a of balls) for (const b of balls) {
      if (a === b || !a.mass || !b.mass || b.state !== 'lying' || (a.state !== 'rolled' && a.state !== 'held')) continue;
      if (Math.hypot(a.x - b.x, a.y - b.y) > (a.r + b.r) * 0.75) continue;
      a.mass = Math.min(most(), a.mass + b.mass);
      b.mass = 0;
    }
    balls = balls.filter((b) => b.mass > 1 || b.state === 'rolled' || b.state === 'held');
  }

  /** Maximum ball mass, and maximum mass gathered by the passing pointer. */
  const most = () => (drift.deep < 1 ? 520 : 5000);
  const passing = () => (drift.deep < 1 ? 360 : 2400);
  /** Depth left behind by a passing ball. */
  const rest = (floor: number) => floor * Math.sqrt(drift.deep);
  /** A rolling ball picks up the snow under it. */
  function gather(b: Ball, from: number) {
    if (!edge || !b.low || !b.mass || b.state === 'rolled' || Math.abs(b.x - from) < 0.05) return;
    const n = Math.ceil(Math.abs(b.x - from) / 6);
    let taken = 0;
    // Track width grows with the ball. A full ball pushes snow aside instead.
    const full = b.mass >= most();
    for (let i = 1; i <= n; i++) taken += drift.carve(from + ((b.x - from) * i) / n - edge.x, rest(1.5), Math.max(9, b.size * 0.8), full ? 0.55 : 0);
    if (!full) b.mass = Math.min(most(), b.mass + taken);
    dust(b, taken, Math.sign(b.x - from));
  }
  let loose = 0;
  function dust(b: Ball, taken: number, way: number) {
    loose = Math.min(9, loose + taken / 34);
    const n = Math.floor(loose);
    loose -= n;
    if (n && crumbs.length < 160) crumbs.push(...powder(b.x, b.y + b.size * 0.8, b.size, way, n));
  }
  /** Plows along the pointer path in small steps so that fast movement leaves no gaps. */
  function plough(x0: number, y0: number, x1: number, y1: number) {
    // A held ball gathers on its own.
    if (!edge || mouse.down || veil < 0.6) return;
    let ball = balls.find((b) => b.state === 'rolled');
    let touched = false;
    const n = Math.max(1, Math.ceil(Math.hypot(x1 - x0, y1 - y0) / 6));
    for (let i = 1; i <= n; i++) {
      const [x, y] = [x0 + ((x1 - x0) * i) / n - edge.x, edge.y - (y0 + ((y1 - y0) * i) / n)];
      if (x < 0 || x > edge.w) continue;
      const [deep, up] = [drift.at(x), y + drift.base(x)];
      // Only direct contact with the snow or the ball counts.
      const onBall = ball && Math.hypot(x + edge.x - ball.x, edge.y - y - ball.y) < ball.size + 4;
      if (!onBall && (up < -5 || up > deep + 5)) continue;
      // A lying ball in the path is picked up.
      if (!ball) {
        ball = balls.find((b) => b.state === 'lying' && Math.abs(b.x - edge!.x - x) < b.r + 9);
        if (!ball && deep > 3 * drift.deep + 0.5) {
          ball = new Ball(x + edge.x, edge.y - drift.top(x));
          balls.push(ball);
        }
        if (!ball) continue;
        ball.state = 'rolled';
        ball.vx = 0;
      }
      touched = true;
      const taken = drift.carve(x, rest(2.5), 13, ball.mass < passing() ? 0 : 0.55);
      if (ball.mass < passing()) ball.mass += taken;
      dust(ball, taken, mouse.way);
    }
    if (ball?.state !== 'rolled') return;
    if (touched) ball.age = 0;
    else {
      ball.state = 'lying';
      ball.vx *= 0.25;
    }
  }
  const onSnow = (x: number, y: number) => {
    if (!edge || veil < 0.6 || x < edge.x || x > edge.x + edge.w) return false;
    // The approaching pointer digs a hollow, so nearby depth counts too.
    const deep = Math.max(...[-34, -17, 0, 17, 34].map((d) => drift.at(x - edge!.x + d)));
    const line = edge.y + drift.base(x - edge.x);
    return deep > 2 * drift.deep + 0.4 && y > line - deep - 5 && y < line + 5;
  };
  const inDialog = () => !!document.querySelector('dialog[open]');

  let dragged = 0;
  function onpointerdown(e: PointerEvent) {
    dragged = 0;
    if (e.button || still || !on || inDialog()) return;
    const [x, y] = [e.clientX, e.clientY];
    let ball = balls.find((b) => Math.hypot(x - b.x, y - b.y) < b.r + 7);
    // Snow never blocks clicks on controls.
    if (!ball && (!onSnow(x, y) || (e.target as Element).closest('button,a,input'))) return;
    ball ??= balls.find((b) => b.state === 'rolled');
    if (!ball) {
      ball = new Ball(x, y);
      ball.mass = 40;
      balls.push(ball);
    }
    ball.state = 'held';
    Object.assign(mouse, { x, y, down: true });
  }
  function onpointermove(e: PointerEvent) {
    const { x, y, at } = mouse;
    [mouse.x, mouse.y, mouse.at] = [e.clientX, e.clientY, e.timeStamp];
    if (still || !on || x < 0) return;
    const [dx, dy] = [mouse.x - x, mouse.y - y];
    const dt = Math.min(0.1, Math.max(0.004, (mouse.at - at) / 1000));
    mouse.vx += (Math.max(-1600, Math.min(1600, dx / dt)) - mouse.vx) * 0.4;
    mouse.vy += (Math.max(-1600, Math.min(1600, dy / dt)) - mouse.vy) * 0.4;
    if (Math.abs(dx) > 1) mouse.way = Math.sign(dx);
    dragged += Math.hypot(dx, dy);
    // Ignores other drags, such as throwing the mascot or selecting text.
    if (inDialog() || (e.buttons && !mouse.down)) return;
    plough(x, y, mouse.x, mouse.y);
  }
  function release() {
    if (!mouse.down) return;
    mouse.down = false;
    const ball = balls.find((b) => b.state === 'held');
    if (!ball) return;
    threw = dragged > 5;
    setTimeout(() => (threw = false));
    const fast = Math.hypot(ball.vx, ball.vy);
    // A released ball that was not thrown returns to the snow instead of falling past it.
    const beside = edge && ball.x > edge.x && ball.x < edge.x + edge.w && Math.abs(ball.y - edge.y) < 80;
    ball.age = 0;
    // A ball released on the snow rolls to a stop.
    if (beside && ball.over && ball.low && ball.vy > -260) {
      ball.vx = Math.max(-900, Math.min(900, ball.vx));
      ball.state = 'lying';
      return;
    }
    if (fast < 260 && beside) {
      ball.vx = 0;
      ball.state = 'lying';
      return;
    }
    if (fast > 1500) {
      ball.vx *= 1500 / fast;
      ball.vy *= 1500 / fast;
    }
    ball.state = 'flying';
  }
  /** Suppresses the click when a dragged ball is released over a button. */
  let threw = false;
  function onclickcapture(e: MouseEvent) {
    if (!threw) return;
    threw = false;
    e.preventDefault();
    e.stopPropagation();
  }

  const still = $derived(prefersReducedMotion.current);
  let hidden = $state(document.hidden);
  $effect(() => {
    void paint;
    fit();
    if (still) {
      // Reduced motion: a static scene without interaction.
      balls = [];
      crumbs = [];
      amount = shown = on ? 1 : 0;
      if (flakes.every((f) => f.y < 0)) for (const f of flakes) f.y = Math.random() * innerHeight;
      let seen = '';
      const draw = () => {
        findEdge();
        drift.settle();
        thick = page === 'check' ? 1 : 0;
        shown = on ? 1 : 0;
        const now = `${page} ${veil} ${edge?.x} ${edge?.y} ${edge?.w} ${innerWidth} ${innerHeight}`;
        if (now === seen) return;
        seen = now;
        fit();
        drawFlakes();
        drawSnow();
      };
      draw();
      if (!on) return;
      // The page layout can still change, so redraw periodically.
      const timer = hidden ? 0 : setInterval(draw, 200);
      window.addEventListener('scroll', draw, { capture: true, passive: true });
      return () => {
        clearInterval(timer);
        window.removeEventListener('scroll', draw, { capture: true });
      };
    }
    if (hidden) return;
    const wants = on;
    // When switched back on, flakes start above the window.
    if (wants && !amount) for (const f of flakes) f.y = -6 - Math.random() * innerHeight * 0.55;
    let before = 0;
    const stop = animate((ms) => {
      let left = Math.min(0.05, (ms - (before || ms)) / 1000);
      before = ms;
      findEdge();
      while (left > 0) {
        const dt = Math.min(1 / 120, left);
        left -= dt;
        untrack(() => step(dt));
      }
      drawFlakes();
      drawSnow();
      if (wants || amount || shown > 0.02) return;
      // Stops the loop until snow is switched on again.
      stop();
      balls = [];
      crumbs = [];
      drift.h.fill(0);
      drifts.clear();
      shown = 0;
      drawn = '';
      drawSnow();
    }, calm);
    const scroll = () => (scrolled = performance.now());
    window.addEventListener('scroll', scroll, { capture: true, passive: true });
    return () => {
      stop();
      window.removeEventListener('scroll', scroll, { capture: true });
    };
  });
</script>

<svelte:window onresize={() => { if (!still) fit(); }} {onpointerdown} {onpointermove} onpointerup={release} onpointercancel={release} onblur={release} {onclickcapture} />
<!-- Forgets the pointer position on leave, so re-entry elsewhere does not plow a line. -->
<svelte:document onvisibilitychange={() => (hidden = document.hidden)} onmouseleave={() => { if (!mouse.down) mouse.x = -99; }} />

<canvas class="back" bind:this={back} aria-hidden="true"></canvas>
<canvas class="front" bind:this={front} aria-hidden="true"></canvas>

<style>
  canvas { position: fixed; top: 0; left: 0; pointer-events: none; }
  .back { z-index: -1; }
  .front { z-index: 2; }
</style>
