/**
 * One animation loop for everything that moves all the time, so that the window is
 * composed once per frame. While nothing moves quickly, the loop runs at half the rate.
 */
interface Animation {
  run: (ms: number) => void;
  /** True while the lower rate is not noticeable. */
  calm: () => boolean;
}
/**
 * Pause before the next calm frame is requested, in ms. A pending frame request makes
 * the browser compose the window even if nothing is drawn, so the pause uses a timer.
 */
const PAUSE = 20;

const all = new Set<Animation>();
let frame = 0;
let timer: ReturnType<typeof setTimeout> | undefined;

function request() {
  timer = undefined;
  frame = requestAnimationFrame(tick);
}
function tick(ms: number) {
  frame = 0;
  for (const a of [...all]) a.run(ms);
  if (!all.size) return;
  if ([...all].every((a) => a.calm())) timer = setTimeout(request, PAUSE);
  else request();
}

/** Calls `run` on every frame until the returned function is called. */
export function animate(run: Animation['run'], calm: Animation['calm']): () => void {
  const a = { run, calm };
  all.add(a);
  if (!frame && timer === undefined) request();
  return () => {
    all.delete(a);
    if (all.size) return;
    cancelAnimationFrame(frame);
    clearTimeout(timer);
    frame = 0;
    timer = undefined;
  };
}
