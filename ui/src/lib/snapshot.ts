/**
 * Takes a picture of the mascot as he looks right now, for the graphics card.
 * Anything marked `data-loose` in his drawing gets a picture of its own, since it
 * parts from him in the water. `data-ground` (his shadow) is left out.
 */
import { PIECE } from './slime';

interface Box { x: number; y: number; w: number; h: number }
export interface Shot { body: HTMLImageElement; loose: { image: HTMLImageElement; box: Box }[] }

async function picture(svg: SVGSVGElement, box: Box, wide: number) {
  const copy = svg.cloneNode(true) as SVGSVGElement;
  copy.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
  copy.setAttribute('viewBox', `${box.x} ${box.y} ${box.w} ${box.h}`);
  copy.setAttribute('width', String(wide));
  copy.setAttribute('height', String(Math.round((wide * box.h) / box.w)));
  copy.removeAttribute('style');
  return { copy, load: () => image(new XMLSerializer().serializeToString(copy)) };
}
export async function image(svg: string) {
  const img = new Image();
  img.src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  await img.decode();
  return img;
}

export async function shoot(svg: SVGSVGElement): Promise<Shot> {
  const parts = [...svg.querySelectorAll<SVGGElement>('[data-loose]')].map((g) => g.dataset.loose!);
  const names = [...new Set(parts)];
  const body = await picture(svg, PIECE, 640);
  body.copy.querySelectorAll('[data-loose],[data-ground]').forEach((g) => g.remove());
  const toDrawing = svg.getScreenCTM()!.inverse();
  const loose = names.map(async (name) => {
    const g = [...svg.querySelectorAll<SVGGElement>(`[data-loose="${name}"]`)].at(-1)!;
    // Its own box, seen in the coordinates of the whole drawing.
    const b = g.getBBox(), m = toDrawing.multiply(g.getScreenCTM()!);
    const xs: number[] = [], ys: number[] = [];
    for (const [x, y] of [[b.x, b.y], [b.x + b.width, b.y], [b.x, b.y + b.height], [b.x + b.width, b.y + b.height]] as const) {
      const p = new DOMPoint(x, y).matrixTransform(m);
      xs.push(p.x); ys.push(p.y);
    }
    const [x, y] = [Math.min(...xs) - 8, Math.min(...ys) - 8];
    const box = { x, y, w: Math.max(...xs) + 8 - x, h: Math.max(...ys) + 8 - y };
    const shot = await picture(svg, box, 320);
    // Keeps only this part and the definitions it draws with.
    for (const el of [...shot.copy.children]) if (el.tagName !== 'defs' && (el as SVGElement).dataset.loose !== name) el.remove();
    return { image: await shot.load(), box };
  });
  return { body: await body.load(), loose: await Promise.all(loose) };
}
