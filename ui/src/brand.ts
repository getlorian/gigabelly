/**
 * The brand color. Buttons, links and all of Belly's shading derive from this
 * line. After changing it, run `npm run icon` to update the app icon and the
 * saved HTML report.
 */
export const BRAND = '#ff7139';

/** The color that all shades in the code were designed for. Do not change. */
const DRAWN_FOR = '#ff7139';

type V = [number, number, number];
const linear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const gamma = (c: number) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);
const rgb = (hex: string) => [1, 3, 5].map((i) => linear(parseInt(hex.slice(i, i + 2), 16) / 255)) as V;

/** Lightness, chroma and hue (radians) in OKLab, where equal steps look equal in every color. */
function lch(hex: string): V {
  const [r, g, b] = rgb(hex);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, Math.hypot(A, B), Math.atan2(B, A)];
}
function hex([L, C, h]: V): string {
  const A = C * Math.cos(h);
  const B = C * Math.sin(h);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  return '#' + [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s]
    .map((c) => Math.round(gamma(Math.min(1, Math.max(0, c))) * 255).toString(16).padStart(2, '0')).join('');
}

/** Maps a shade designed for the original orange to the brand color. */
export function tone(shade: string): string {
  if (BRAND.toLowerCase() === DRAWN_FOR) return shade;
  const [from, to, s] = [lch(DRAWN_FOR), lch(BRAND), lch(shade)];
  // Lightness keeps its relative position between black, the brand color and white.
  const L = s[0] < from[0] ? (s[0] / from[0]) * to[0] : to[0] + ((s[0] - from[0]) / (1 - from[0])) * (1 - to[0]);
  return hex([L, (s[1] / from[1]) * to[1], s[2] - from[2] + to[2]]);
}

/** Text color that is readable on a cream background. Also used by the HTML report. */
export const textOnLight = () => tone('#b83c0b');

export function paintBrand(root: HTMLElement) {
  const set = (name: string, value: string) => root.style.setProperty(name, value);
  set('--orange', BRAND);
  set('--brand-hover', tone('#ff855a'));
  set('--brand-text-on-dark', tone('#ff8a5c'));
  set('--brand-text-on-light', textOnLight());
  set('--brand-focus-on-light', tone('#d94d18'));
  set('--brand-ink', tone('#55200a'));
  // Dark text on light brand colors, light text on dark ones.
  set('--ink-on-brand', lch(BRAND)[0] > 0.62 ? '#141414' : '#ffffff');
}
