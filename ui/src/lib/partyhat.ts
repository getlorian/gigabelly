/** A paper party hat, painted pixel by pixel: a foil cone lit from the upper left, a tinsel brim, a wool pompom. */
export const HAT = { w: 460, h: 640, /** The middle of the brim, where it sits on the head. */ x: 230, y: 560 };
const TALL = 410;
const WIDE = 148;
/** How round the brim looks from here. */
const DEEP = 40;
type Rgb = [number, number, number];
const STRIPES: Rgb[] = [[255, 113, 57], [250, 244, 230], [112, 82, 214], [250, 244, 230]];
const seeded = (s: number) => () => ((s = (s * 16807) % 2147483647) - 1) / 2147483646;

let done: HTMLCanvasElement | undefined;
export function partyHat() {
  if (done) return done;
  const c = document.createElement('canvas');
  c.width = HAT.w;
  c.height = HAT.h;
  const g = c.getContext('2d')!;
  const image = g.createImageData(HAT.w, HAT.h);
  const top = HAT.y - TALL;
  const random = seeded(7);
  const grain = Float32Array.from({ length: 4096 }, () => random());
  for (let j = 0; j < HAT.h; j++) for (let i = 0; i < HAT.w; i++) {
    const x = i + 0.5 - HAT.x;
    const y = j + 0.5 - top;
    if (y <= 0) continue;
    // Which height of the cone is seen here: its rings hang down a little at the front.
    let h = y / (TALL + DEEP);
    let side = 0;
    for (let k = 0; k < 6; k++) {
      side = Math.min(1, Math.abs(x) / (WIDE * Math.max(h, 0.001)));
      h = (y / TALL) / (1 + (DEEP / TALL) * Math.sqrt(1 - side * side));
    }
    const edge = WIDE * h - Math.abs(x);
    const alpha = Math.min(1, Math.max(0, edge * 0.8 + 0.5)) * Math.min(1, Math.max(0, (1 - h) * TALL + 0.5));
    if (!alpha) continue;
    const around = Math.asin(Math.max(-1, Math.min(1, x / (WIDE * h))));
    // Stripes wind around the cone.
    const s = (((around / Math.PI) * 1.6 + h * 5.2) % 4 + 4) % 4;
    const [a, b] = [STRIPES[Math.floor(s)]!, STRIPES[(Math.floor(s) + 1) % 4]!];
    const mix = Math.max(0, Math.min(1, (s % 1 - 0.97) / 0.03));
    const [nx, nz] = [Math.sin(around), Math.cos(around)];
    const light = nx * -0.5 + nz * 0.78 - 0.12;
    const shade = 0.42 + 0.66 * Math.max(0, light);
    // Foil: a hard streak, a softer one, and a cool reflection on the far side.
    const n = grain[(i * 7 + j * 131) & 4095]! - 0.5;
    const streak = Math.exp(-(((around + 0.62 + n * 0.05) / 0.11) ** 2)) * 0.75 + Math.exp(-(((around + 0.5) / 0.34) ** 2)) * 0.2;
    const back = Math.exp(-(((around - 1.18) / 0.16) ** 2)) * 0.3;
    const low = 1 - 0.34 * Math.max(0, (h - 0.86) / 0.14);
    const o = (j * HAT.w + i) * 4;
    for (let k = 0; k < 3; k++) {
      const base = a[k]! + (b[k]! - a[k]!) * mix;
      image.data[o + k] = Math.min(255, (base * shade + n * 9) * low + 255 * streak + [110, 130, 190][k]! * back);
    }
    image.data[o + 3] = alpha * 255;
  }
  g.putImageData(image, 0, 0);
  g.lineCap = 'round';
  // Tinsel: many thin strips along the brim, the dark ones first.
  for (const [count, light, long] of [[240, 0.45, 40], [260, 0.8, 34], [170, 1.25, 26]] as const) for (let i = 0; i < count; i++) {
    const a = Math.PI * (0.02 + 0.96 * random());
    const x = HAT.x - Math.cos(a) * WIDE;
    const y = HAT.y + Math.sin(a) * DEEP - 5;
    const to = Math.PI / 2 + Math.cos(a) * 0.5 + (random() - 0.5) * 2.3;
    const l = long * (0.55 + random() * 0.6);
    const lit = light * (0.7 + 0.5 * random()) * (1.12 - 0.5 * (x - HAT.x + WIDE) / (2 * WIDE));
    g.strokeStyle = `rgb(${[232, 186, 92].map((v) => Math.min(255, v * lit)).join()})`;
    g.lineWidth = 2 + random() * 2.4;
    g.beginPath();
    g.moveTo(x, y);
    g.quadraticCurveTo(x + Math.cos(to) * l * 0.5 + (random() - 0.5) * 9, y + Math.sin(to) * l * 0.5, x + Math.cos(to) * l, y + Math.sin(to) * l * 0.8);
    g.stroke();
  }
  // Pompom: threads from the inside out, lit like a ball.
  for (let i = 0; i < 1500; i++) {
    const z = i / 1500;
    const a = random() * Math.PI * 2;
    const q = Math.sqrt(random()) * (1 - z * 0.25);
    const [ux, uy] = [Math.cos(a) * q, Math.sin(a) * q];
    const lit = Math.max(0.3, Math.min(1.12, 0.5 + 0.38 * z - ux * 0.3 - uy * 0.38 + (random() - 0.5) * 0.28));
    g.strokeStyle = `rgb(${[206, 246, 122].map((v) => Math.min(255, v * lit)).join()})`;
    g.lineWidth = 1.6 + random() * 1.8;
    const [x, y] = [HAT.x + ux * 42, top + 2 + uy * 42];
    const l = 9 + random() * 15;
    const to = a + (random() - 0.5) * 0.9;
    g.beginPath();
    g.moveTo(x, y);
    g.lineTo(x + Math.cos(to) * l, y + Math.sin(to) * l);
    g.stroke();
  }
  return (done = c);
}
