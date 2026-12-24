/**
 * The paper roll you blow into. One strip of a fixed length: what the air has
 * not reached yet stays wound up at its end, so it unrolls instead of growing.
 * Units are those of the mascot's drawing.
 */
const LONG = 860;
const LAYER = 9;
const CORE = 13;
const FULL = 27;
const PIPE = 92;
type Rgb = [number, number, number];
const BANDS: Rgb[] = [[196, 243, 107], [250, 246, 236], [255, 113, 57], [250, 246, 236]];
/** Across the paper tube: place, and how the light falls there. */
const LANES = Array.from({ length: 9 }, (_, i) => {
  const q = (i - 4) / 4.5;
  const n = Math.sqrt(1 - q * q);
  return { q, light: 0.46 + 0.68 * Math.max(0, -q * 0.62 + n * 0.62), shine: Math.exp(-(((q + 0.5) / 0.2) ** 2)) };
});

export class Blowout {
  /** 0 = rolled up, 1 = blown out. */
  out = 0;
  #speed = 0;
  #time = 0;
  /** `air`: how hard somebody blows, 0 to 1. */
  step(air: number, dt: number) {
    this.#time += dt;
    // Air pushes hard; on the way back only the curl of the paper pulls.
    const [k, c] = air > this.out ? [150, 15] : [85, 7.5];
    this.#speed += ((air - this.out) * k - this.#speed * c) * dt;
    this.out += this.#speed * dt;
    if (this.out < 0) {
      this.out = 0;
      this.#speed *= -0.3;
    }
    if (this.out > 1.02) {
      this.out = 1.02;
      this.#speed *= -0.25;
    }
  }
  /** Draws it with the mouthpiece at 0, 0, pointing right. */
  draw(g: CanvasRenderingContext2D, air: number) {
    const flat = Math.max(0, Math.min(1, this.out)) * LONG;
    const left = LONG - flat;
    const roll = Math.sqrt((left * LAYER) / Math.PI + CORE * CORE);
    const STEP = 7;
    const p: { x: number; y: number; nx: number; ny: number; w: number; s: number }[] = [];
    let [x, y, a] = [PIPE - 6, 0, 0];
    for (let s = 0; s <= LONG; s += STEP) {
      const wound = s - flat;
      if (wound < 0) {
        // Hangs a little, and shivers while the air rushes through.
        const far = s / LONG;
        a = 0.16 * far * far * this.out + (0.05 * air + 0.03 * Math.min(1, Math.abs(this.#speed))) * Math.sin(s * 0.018 - this.#time * 46) * far;
      } else a += STEP / Math.max(CORE, Math.sqrt(Math.max(0, ((left - wound) * LAYER) / Math.PI) + CORE * CORE));
      const near = Math.max(0, Math.min(1, -wound / 70));
      const puff = LAYER * 0.62 + (FULL - LAYER * 0.62) * near * (0.42 + 0.58 * Math.max(air, 0.1)) * (1 + 0.05 * Math.sin(s * 0.09 - this.#time * 60));
      p.push({ x, y, nx: -Math.sin(a), ny: Math.cos(a), w: Math.max(LAYER * 0.62, puff), s });
      x += Math.cos(a) * STEP;
      y += Math.sin(a) * STEP;
    }
    g.lineCap = 'butt';
    // From the inside of the roll outwards.
    const shadow = p[Math.min(p.length - 1, Math.ceil(flat / STEP))]!;
    if (left > 60) {
      const mid = { x: shadow.x + shadow.nx * roll, y: shadow.y + shadow.ny * roll };
      const dark = g.createRadialGradient(mid.x, mid.y, 0, mid.x, mid.y, roll);
      dark.addColorStop(0, '#2a1a12');
      dark.addColorStop(1, '#7a5a3a');
      g.fillStyle = dark;
      g.beginPath();
      g.arc(mid.x, mid.y, roll * 0.94, 0, 7);
      g.fill();
    }
    for (let i = p.length - 2; i >= 0; i--) {
      const [q, r] = [p[i]!, p[i + 1]!];
      const band = BANDS[Math.floor(q.s / 58) % BANDS.length]!;
      // Rolled up you see the edge of the paper turn through the light.
      const face = q.s > flat ? 0.86 + 0.3 * (q.ny * 0.75 + q.nx * 0.5) : 1;
      const crease = q.s % 58 < 7 ? 0.8 : 1;
      for (const l of LANES) {
        const lit = l.light * face * crease;
        const shine = l.shine * 95 * (0.6 + 0.4 * Math.sin(q.s * 0.05));
        g.strokeStyle = `rgb(${band.map((v) => Math.min(255, Math.max(0, v * lit + shine)) | 0).join()})`;
        g.lineWidth = (q.w * 2) / 6.6;
        g.beginPath();
        g.moveTo(q.x + q.nx * q.w * l.q, q.y + q.ny * q.w * l.q);
        g.lineTo(r.x + r.nx * r.w * l.q + (r.x - q.x) * 0.12, r.y + r.ny * r.w * l.q + (r.y - q.y) * 0.12);
        g.stroke();
      }
    }
    // The mouthpiece: a short turned tube with a collar.
    const tube = (from: number, to: number, r: number, tint: Rgb) => {
      const f = g.createLinearGradient(0, -r, 0, r);
      for (const [at, v, w] of [[0, 0.62, 0], [0.2, 1, 40], [0.3, 1, 130], [0.42, 1, 20], [0.8, 0.5, 0], [1, 0.62, 0]] as const) f.addColorStop(at, `rgb(${tint.map((t) => Math.min(255, t * v + w) | 0).join()})`);
      g.fillStyle = f;
      g.beginPath();
      g.roundRect(from, -r, to - from, r * 2, 5);
      g.fill();
    };
    tube(-14, PIPE, 15, [126, 92, 226]);
    tube(PIPE - 24, PIPE + 4, 21, [232, 186, 92]);
  }
}
