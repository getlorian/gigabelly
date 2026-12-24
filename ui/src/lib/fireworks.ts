/** Rockets, bursts and confetti. Every spark has velocity, drag and gravity. */
type Rgb = [number, number, number];
const TINTS: Rgb[] = [[255, 120, 62], [196, 243, 107], [255, 214, 130], [160, 132, 255], [112, 214, 255], [255, 240, 220], [255, 112, 150]];
const GOLD: Rgb = [255, 196, 104];
const pick = <T>(l: readonly T[]) => l[Math.floor(Math.random() * l.length)]!;
const between = (a: number, b: number) => a + Math.random() * (b - a);

interface Spark { x: number; y: number; vx: number; vy: number; age: number; life: number; tint: Rgb; r: number; drag: number; heavy: number; path: number[]; long: number; twinkle: number; pops: boolean; to?: { x: number; y: number } }
interface Rocket { x: number; y: number; vx: number; vy: number; left: number; kind: Kind; tint: Rgb; words?: { x: number; y: number }[] }
interface Flash { x: number; y: number; age: number; tint: Rgb; r: number }
export type Kind = 'ball' | 'willow' | 'ring' | 'crackle' | 'words';

const lamps = new Map<string, HTMLCanvasElement>();
/** Returns a soft point of light, cached per color. */
function lamp(tint: Rgb) {
  const key = tint.join();
  let c = lamps.get(key);
  if (c) return c;
  c = document.createElement('canvas');
  c.width = c.height = 64;
  const g = c.getContext('2d')!;
  const f = g.createRadialGradient(32, 32, 0, 32, 32, 32);
  f.addColorStop(0, 'rgba(255,255,255,1)');
  f.addColorStop(0.14, `rgba(${tint.map((v) => (v + 255) >> 1).join()},0.95)`);
  f.addColorStop(0.34, `rgba(${key},0.32)`);
  f.addColorStop(1, `rgba(${key},0)`);
  g.fillStyle = f;
  g.fillRect(0, 0, 64, 64);
  lamps.set(key, c);
  return c;
}

export class Fireworks {
  sparks: Spark[] = [];
  rockets: Rocket[] = [];
  #flashes: Flash[] = [];
  constructor(private bang: (kind: Kind) => void) {}

  /** Launches a rocket from the floor that bursts at (x, y). */
  launch(x: number, y: number, floor: number, kind: Kind = pick(['ball', 'ball', 'willow', 'ring', 'crackle']), words?: { x: number; y: number }[]) {
    const left = between(0.75, 0.95);
    const from = { x: x + between(-90, 90), y: floor + 20 };
    // Initial velocity chosen so the rocket has nearly stopped where it bursts.
    this.rockets.push({ ...from, vx: (x - from.x) / left, vy: ((y - from.y) / left) * 1.75, left, kind, tint: pick(TINTS), words });
  }
  #spark(x: number, y: number, vx: number, vy: number, tint: Rgb, more: Partial<Spark> = {}) {
    this.sparks.push({ x, y, vx, vy, age: 0, life: between(1.1, 1.7), tint, r: between(3.2, 5), drag: 1.9, heavy: 95, path: [], long: 11, twinkle: Math.random() * 7, pops: false, ...more });
  }
  #open(r: Rocket) {
    const { x, y, kind, tint } = r;
    this.bang(kind);
    this.#flashes.push({ x, y, age: 0, tint: kind === 'willow' ? GOLD : tint, r: kind === 'words' ? 420 : 260 });
    if (kind === 'words') {
      for (const to of r.words!) {
        const a = Math.random() * Math.PI * 2;
        const v = between(60, 520);
        this.#spark(x, y, Math.cos(a) * v, Math.sin(a) * v, Math.random() < 0.22 ? [255, 240, 220] : GOLD, { to, life: between(6.9, 7.3), r: between(3.4, 4.8), long: 4 });
      }
      return;
    }
    const other = pick(TINTS);
    const count = kind === 'ring' ? 54 : kind === 'willow' ? 96 : 130;
    const turn = [between(0.25, 0.6), Math.random() * Math.PI] as const;
    const power = between(300, 400);
    for (let i = 0; i < count; i++) {
      if (kind === 'ring') {
        const a = (i / count) * Math.PI * 2;
        const [u, v] = [Math.cos(a) * power, Math.sin(a) * power * turn[0]];
        this.#spark(x, y, u * Math.cos(turn[1]) - v * Math.sin(turn[1]), u * Math.sin(turn[1]) + v * Math.cos(turn[1]), tint);
        continue;
      }
      // Uniform over a sphere, projected from the front.
      const z = between(-1, 1);
      const a = Math.random() * Math.PI * 2;
      const flat = Math.sqrt(1 - z * z);
      // Speed is biased so that most sparks end up at the rim.
      const v = power * (0.5 + 0.54 * Math.random() ** 0.45);
      const [vx, vy] = [Math.cos(a) * flat * v, Math.sin(a) * flat * v];
      if (kind === 'willow') this.#spark(x, y, vx * 0.8, vy * 0.8 - 40, GOLD, { life: between(1.9, 2.7), drag: 1.5, heavy: 125, long: 26, r: 3.4 });
      else this.#spark(x, y, vx, vy, i % 3 ? tint : other, { pops: kind === 'crackle' && i % 2 === 0, r: between(3, 4.4) + z });
    }
    // Small inner core in a second color.
    if (kind === 'ball') for (let i = 0; i < 30; i++) {
      const a = Math.random() * Math.PI * 2;
      const v = between(40, 130);
      this.#spark(x, y, Math.cos(a) * v, Math.sin(a) * v, other, { life: between(0.7, 1.1), long: 4 });
    }
  }
  /** Moves the sparks that form a word to the points of another word. */
  rewrite(points: { x: number; y: number }[]) {
    const all = this.sparks.filter((s) => s.to).sort((a, b) => a.to!.x - b.to!.x);
    const to = [...points].sort((a, b) => a.x - b.x);
    all.forEach((s, i) => {
      s.to = to[Math.floor((i / all.length) * to.length)]!;
      // A random impulse keeps the sparks from just sliding across.
      s.vx += between(-260, 260);
      s.vy += between(-420, 120);
    });
  }
  step(dt: number) {
    for (const r of this.rockets) {
      r.left -= dt;
      r.vy *= Math.max(0, 1 - 1.55 * dt);
      r.x += r.vx * dt;
      r.y += r.vy * dt;
      if (Math.random() < dt * 90) this.#spark(r.x, r.y, between(-14, 14), between(20, 70), GOLD, { life: between(0.25, 0.6), r: between(1.4, 2.6), long: 2, heavy: 160 });
      if (r.left <= 0) this.#open(r);
    }
    this.rockets = this.rockets.filter((r) => r.left > 0);
    for (const s of [...this.sparks]) {
      s.age += dt;
      s.path.unshift(s.x, s.y);
      if (s.path.length > s.long * 2) s.path.length = s.long * 2;
      const holds = s.to && s.age > 0.25 && s.age < s.life - 0.85;
      if (holds) {
        s.vx += ((s.to!.x - s.x) * 34 - s.vx * 8.5) * dt;
        s.vy += ((s.to!.y - s.y) * 34 - s.vy * 8.5) * dt;
      } else {
        const slow = Math.max(0, 1 - s.drag * dt);
        s.vx *= slow;
        s.vy = s.vy * slow + s.heavy * dt;
      }
      s.x += s.vx * dt;
      s.y += s.vy * dt;
      if (s.pops && s.age > s.life * 0.62) {
        s.pops = false;
        s.age = s.life;
        for (let i = 0; i < 4; i++) this.#spark(s.x, s.y, between(-85, 85), between(-85, 85), [255, 240, 220], { life: between(0.12, 0.4), r: between(1.8, 3), long: 2 });
      }
    }
    this.sparks = this.sparks.filter((s) => s.age < s.life);
    for (const f of this.#flashes) f.age += dt;
    this.#flashes = this.#flashes.filter((f) => f.age < 0.5);
  }
  draw(g: CanvasRenderingContext2D, seen: number) {
    g.save();
    g.globalCompositeOperation = 'lighter';
    // Brief glow around each burst.
    for (const f of this.#flashes) {
      const c = f.tint.join();
      const light = g.createRadialGradient(f.x, f.y, 0, f.x, f.y, f.r);
      light.addColorStop(0, `rgba(${c},${0.34 * (1 - f.age / 0.5) ** 2 * seen})`);
      light.addColorStop(1, `rgba(${c},0)`);
      g.fillStyle = light;
      g.fillRect(f.x - f.r, f.y - f.r, f.r * 2, f.r * 2);
    }
    g.lineCap = 'round';
    for (const s of this.sparks) {
      const left = 1 - s.age / s.life;
      let alpha = Math.min(1, s.to ? (s.life - s.age) / 0.8 : left * 2.4) * seen;
      if (left < 0.5 || s.to) alpha *= 0.72 + 0.28 * Math.sin(s.age * 24 + s.twinkle);
      const n = s.path.length;
      if (n > 3) {
        const half = (n >> 2) << 1;
        g.strokeStyle = `rgba(${s.tint.join()},${alpha * 0.6})`;
        g.lineWidth = s.r * 0.42;
        g.beginPath();
        g.moveTo(s.x, s.y);
        g.lineTo(s.path[half]!, s.path[half + 1]!);
        g.stroke();
        g.strokeStyle = `rgba(${s.tint.join()},${alpha * 0.28})`;
        g.beginPath();
        g.moveTo(s.path[half]!, s.path[half + 1]!);
        g.lineTo(s.path[n - 2]!, s.path[n - 1]!);
        g.stroke();
      }
      g.globalAlpha = Math.max(0, alpha);
      const r = s.r * (1.1 + left);
      g.drawImage(lamp(s.tint), s.x - r, s.y - r, r * 2, r * 2);
      g.globalAlpha = 1;
    }
    g.restore();
  }
}

interface Scrap { x: number; y: number; vx: number; vy: number; a: number; va: number; flip: number; vf: number; w: number; h: number; tint: Rgb; age: number; curl: boolean }
/** Confetti: fast launch, then dominated by air drag. */
export class Confetti {
  scraps: Scrap[] = [];
  throw(x: number, y: number, way: number, count: number) {
    for (let i = 0; i < count; i++) {
      const a = -Math.PI / 2 + way * between(0.12, 0.75);
      const v = between(500, 1500);
      this.scraps.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, a: Math.random() * 7, va: between(-5, 5), flip: Math.random() * 7, vf: between(5, 13), w: between(5, 9), h: between(9, 15), tint: pick(TINTS), age: 0, curl: Math.random() < 0.14 });
    }
  }
  step(dt: number, floor: number) {
    for (const s of this.scraps) {
      s.age += dt;
      s.flip += s.vf * dt;
      s.a += s.va * dt;
      // Edge-on pieces fall faster than flat ones.
      const face = Math.abs(Math.cos(s.flip));
      s.vx += (-s.vx * 2.1 + Math.sin(s.flip * 0.5 + s.a) * 130) * dt;
      s.vy += (520 - s.vy * (2.2 + 2.6 * face)) * dt;
      s.x += s.vx * dt;
      s.y += s.vy * dt;
    }
    this.scraps = this.scraps.filter((s) => s.y < floor + 30 && s.age < 9);
  }
  draw(g: CanvasRenderingContext2D, seen: number) {
    for (const s of this.scraps) {
      const c = Math.cos(s.flip);
      const lit = 0.52 + 0.48 * Math.abs(c) + (c > 0.86 ? 0.35 : 0);
      const tint = s.tint.map((v) => Math.min(255, v * lit * (c < 0 ? 0.78 : 1)) | 0).join();
      g.save();
      g.globalAlpha = seen;
      g.translate(s.x, s.y);
      g.rotate(s.a);
      if (s.curl) {
        g.strokeStyle = `rgb(${tint})`;
        g.lineWidth = 2.6;
        g.beginPath();
        for (let i = 0; i <= 18; i++) g.lineTo((i - 9) * 1.9, Math.sin(i * 0.9 + s.flip) * 4.5);
        g.stroke();
      } else {
        g.scale(1, Math.max(0.08, Math.abs(c)));
        g.fillStyle = `rgb(${tint})`;
        g.fillRect(-s.w / 2, -s.h / 2, s.w, s.h);
      }
      g.restore();
    }
  }
}
