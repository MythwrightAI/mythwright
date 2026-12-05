// The names of a graph's things, written on a canvas over the drawing, in
// the page's letters and colours (`Look`): every name in a small graph,
// else the most linked, and what is chosen or pointed at, those first; a
// name that would lie over one written before it left out unless it is
// the one chosen or pointed at. Written on a canvas, a name costs the
// page no element to lay out, and the pointer moving over thousands of
// things changes nothing but the two canvases.
//
// Where each name was written is handed back, which the page says on the
// stage for whoever reads it (a check presses a thing by it).

import { namedAlways } from './graph.ts';
import type { Drawn } from './graph.ts';
import type { Look, Shown, Surface } from './graphdraw.ts';

/** Up to how many things every name is written; past it, the most linked and whatever is pointed at or chosen. */
export const ALL_NAMED = 60;
const MOST_NAMED = 14;
/** How tall a line of a name is, in pixels, and how wide a name may be, in its letters' size. */
const LINE = 16;
const WIDEST = 15;
/** How wide a name is written where it finds no clear place at its widest, and at last in a graph whose every name is written. */
const SHORTER = 8;
const SHORTEST = 5;

/** The names written of a graph whatever is chosen or pointed at, worked out once for each graph drawn. */
const always = new WeakMap<Drawn, number[]>();

/** The things whose names are written: every one in a small graph; else the most linked, and what is chosen and pointed at, those first. */
export function namesShown(drawn: Drawn, chosen: number | null, hovered: number | null): number[] {
  let rest = always.get(drawn);
  if (!rest) {
    rest = drawn.nodes.length <= ALL_NAMED ? drawn.nodes.map((_, i) => i) : [...namedAlways(drawn, MOST_NAMED)];
    always.set(drawn, rest);
  }
  const first = [chosen, hovered].filter((one): one is number => one !== null);
  return first.length === 0 ? rest : [...new Set([...first, ...rest])];
}

/** The names, on a canvas of their own laid over the drawing. */
export class Names {
  private readonly context: CanvasRenderingContext2D;
  private readonly canvas: HTMLCanvasElement;
  private width = 1;
  private height = 1;
  /** Each title as written within the widest a name may be, and how wide, measured once each. */
  private fitted = new Map<string, { text: string; width: number }>();

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.context = canvas.getContext('2d')!;
  }

  resize(width: number, height: number): void {
    const ratio = window.devicePixelRatio || 1;
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
    this.canvas.width = Math.round(this.width * ratio);
    this.canvas.height = Math.round(this.height * ratio);
    this.context.setTransform(ratio, 0, 0, ratio, 0, 0);
  }

  /** The letters or the colours changed: every title is measured again. */
  look(): void {
    this.fitted.clear();
  }

  private fit(title: string, strong: boolean, look: Look, widest = WIDEST): { text: string; width: number } {
    const key = `${strong ? 1 : 0}${widest}${title}`;
    let made = this.fitted.get(key);
    if (made) return made;
    const c = this.context;
    const most = widest * look.letters;
    let text = title;
    let width = c.measureText(text).width;
    if (width > most) {
      let keep = text.length;
      while (keep > 1 && c.measureText(`${text.slice(0, keep).trimEnd()}…`).width > most) keep = Math.floor(keep * 0.9);
      text = `${title.slice(0, keep).trimEnd()}…`;
      width = c.measureText(text).width;
    }
    // Titles given anew are measured anew; what was measured of many is let go of now and then.
    if (this.fitted.size > 4000) this.fitted.clear();
    made = { text, width };
    this.fitted.set(key, made);
    return made;
  }

  /**
   * Writes the names of `named` by their things, as seen now, and says where each written name's thing is seen. A name
   * goes under its thing, else over it, to its right or its left, where it lies over no name written before it; where
   * none of those is clear, shorter, the same ways. In a graph whose every name is written (`ALL_NAMED` things or fewer)
   * one that still finds no clear place is written under its thing shortest, so that every thing is named.
   */
  draw(shown: Shown, surface: Surface, named: readonly number[], look: Look, lit: Set<number> | null): Map<number, [number, number]> {
    const every = shown.drawn.nodes.length <= ALL_NAMED;
    const c = this.context;
    c.clearRect(0, 0, this.width, this.height);
    const written = new Map<number, [number, number]>();
    const taken: [number, number, number, number][] = [];
    c.textBaseline = 'middle';
    c.lineJoin = 'round';
    c.lineWidth = 3;
    c.strokeStyle = look.ground;
    for (const i of named) {
      const node = shown.drawn.nodes[i];
      const seen = node ? surface.seen(shown, i) : null;
      if (!node || !seen) continue;
      const strong = i === shown.chosen || i === shown.hovered;
      c.font = strong ? look.fontStrong : look.font;
      const clear = (box: [number, number, number, number]) => !taken.some(([l, t, r, b]) => box[0] < r && box[2] > l && box[1] < b && box[3] > t);
      // Each place a name may go, for a name so wide: under, over, right, left.
      const places = (width: number): [number, number, number, number][] =>
        [
          [seen.x - width / 2, seen.y + seen.r + 3],
          [seen.x - width / 2, seen.y - seen.r - 3 - LINE],
          [seen.x + seen.r + 4, seen.y - LINE / 2],
          [seen.x - seen.r - 4 - width, seen.y - LINE / 2],
        ].map(([left, top]) => [left!, top!, left! + width, top! + LINE]);
      let chosen: { text: string; box: [number, number, number, number] } | null = null;
      for (const widest of strong ? [WIDEST] : [WIDEST, SHORTER]) {
        const { text, width } = this.fit(node.title, strong, look, widest);
        const box = strong ? places(width)[0]! : places(width).find(clear);
        if (box) {
          chosen = { text, box };
          break;
        }
      }
      if (!chosen && every) {
        const { text, width } = this.fit(node.title, strong, look, SHORTEST);
        chosen = { text, box: places(width)[0]! };
      }
      if (!chosen) continue;
      const { text, box } = chosen;
      const [left, top] = box;
      if (box[2] < 0 || box[0] > this.width || box[3] < 0 || box[1] > this.height) continue;
      taken.push(box);
      c.globalAlpha = lit && !lit.has(i) ? 0.28 : 1;
      c.fillStyle = strong ? look.text : look.dim;
      c.strokeText(text, left, top + LINE / 2);
      c.fillText(text, left, top + LINE / 2);
      written.set(i, [Math.round(seen.x), Math.round(seen.y)]);
    }
    c.globalAlpha = 1;
    return written;
  }
}
