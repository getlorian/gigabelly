/**
 * Shared transitions. Everything that opens or closes uses one of these, so that
 * motion is consistent and "reduce motion" applies everywhere.
 * Inside an {#if} that opens together with an enclosing block, a transition only
 * plays with `|global`.
 */
import { backOut, cubicIn, cubicInOut, cubicOut, quintOut } from 'svelte/easing';
import { prefersReducedMotion } from 'svelte/motion';
import { fade, fly, scale, slide } from 'svelte/transition';

const ms = (n: number) => (prefersReducedMotion.current ? 0 : n);

/** Rows and panels that unfold in place. */
export const expand = (el: Element) => slide(el, { duration: ms(240), easing: cubicOut });
/** Overlays. */
export const pop = (el: Element) => scale(el, { start: 0.95, duration: ms(220), easing: cubicOut });
export const dim = (el: Element) => fade(el, { duration: ms(180) });
/** Pages and page parts. */
export const rise = (el: Element) => fly(el, { y: 8, duration: ms(260), easing: cubicOut });
/** Going into (1) or out of (-1) something. */
export const push = (el: Element, { x }: { x: number }) => fly(el, { x: x * 36, duration: ms(300), easing: quintOut });
/** A notice grows out of the corner and shrinks back into it. */
export const toast = (_: Element) => ({ direction }: { direction?: 'in' | 'out' } = {}) => ({
  duration: ms(direction === 'out' ? 300 : 560),
  easing: direction === 'out' ? cubicIn : backOut,
  css: (t: number) => `opacity:${Math.min(1, Math.max(0, t * 1.5))};transform:translateY(${(1 - t) * 34}px) scale(${0.84 + 0.16 * t})`,
});
/** Contents of a notice or list, staggered by index `i`. */
export const follow = (el: Element, i: number) => fly(el, { y: 9, delay: ms(120 + i * 70), duration: ms(320), easing: cubicOut });
/** Icons settling into place, staggered by index `i`. */
export const land = (_: Element, i: number) => ({
  delay: ms(80 + i * 60), duration: ms(420), easing: backOut,
  css: (t: number) => `opacity:${Math.min(1, Math.max(0, t * 2))};transform:translateY(${(1 - t) * 10}px) scale(${0.8 + 0.2 * t})`,
});
/** Closes in a circle around the element matching `into`. */
export const swallow = (el: Element, { into }: { into: string }) => {
  const b = el.querySelector(into)!.getBoundingClientRect();
  const [x, y] = [b.left + b.width / 2, b.top + b.height / 2];
  const far = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  return { duration: ms(620), easing: cubicInOut, css: (t: number) => `clip-path:circle(${t * far}px at ${x}px ${y}px)` };
};
export const numberMs = () => ms(420);
