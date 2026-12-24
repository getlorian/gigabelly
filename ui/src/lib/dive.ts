/** Belly's ballistic jump into the water. After the splash, slime.ts takes over. */
import { FIGURE } from './slime';
import type { Shot } from './snapshot';

export interface Pose { x: number; y: number; w: number }
export interface Pool {
  /** Screen point where the feet meet the water, and the mascot width there. */
  target: () => { x: number; y: number; w: number };
  enter: (shot: Shot, fall: number) => void;
  /** Position while swimming, or null once gone. */
  where: () => Pose | null;
}

const TIME = 0.62;
/** Pixels per second squared. */
const GRAVITY = 2300;
const FEET = { x: FIGURE.x / FIGURE.w, y: (FIGURE.feet + 10) / FIGURE.w };
export const standing = (feet: { x: number; y: number }, w: number): Pose => ({ x: feet.x - w * FEET.x, y: feet.y - w * FEET.y, w });

export class Dive {
  lean = 0;
  #c = 0;
  #from: Pose;
  constructor(private pool: Pool, at: Pose) {
    this.#from = { x: at.x + at.w * FEET.x, y: at.y + at.w * FEET.y, w: at.w };
  }
  get left() { return TIME - this.#c; }
  /** Vertical impact speed in pixels per second. */
  get fall() { return this.#speed() + GRAVITY * TIME; }
  #speed() { return (this.pool.target().y - this.#from.y) / TIME - (GRAVITY * TIME) / 2; }
  step(dt: number): Pose {
    const c = (this.#c = Math.min(TIME, this.#c + dt));
    const to = this.pool.target();
    const t = c / TIME;
    // Leans into the jump and straightens to land feet first.
    this.lean = -13 * Math.sin(t * Math.PI);
    return standing({ x: this.#from.x + (to.x - this.#from.x) * t, y: this.#from.y + this.#speed() * c + (GRAVITY * c * c) / 2 }, this.#from.w + (to.w - this.#from.w) * t);
  }
}
