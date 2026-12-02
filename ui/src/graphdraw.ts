// A workspace's graph drawn: what the page's colours are as the graph is
// drawn among them, which things are lit (the one pointed at or chosen,
// and those beside it), what every way of drawing it does (`Surface`), and
// the flat one, on a canvas, moved by a drag and zoomed by the wheel. The
// one in three dimensions is `graph3d.ts`, loaded only when it is asked
// for. Each draws when it is asked to and at no other time: the page asks
// once a frame while the layout moves, and when the pointer, the keyboard
// or the theme changes something.
//
// What a frame costs is worked out once where it can be: the colours once
// for each theme (every shade a thing or a line is drawn in), each edge's
// ends once for each graph, where each thing stands as typed arrays the
// layout hands over; each thing is a dot of its colour drawn once and
// stamped, or a square where it is too small to be seen round; and what
// lies under what is lit is drawn once on a canvas of its own for as long
// as nothing moves, so that the pointer going from thing to thing stamps
// that canvas and draws the few things lit over it, never all of them.

import { besideOf, KIND_INK, KINDS, radiusOf } from './graph.ts';
import type { Drawn, Kind } from './graph.ts';
import { Spots } from './graphseen.ts';

/** The page's colours as the browser computes its tokens, which the graph is drawn among, each shade worked out once. */
export interface Look {
  ink: Record<Kind, string>;
  /** Each kind's colour as a thing is drawn that is not lit while another is. */
  unlit: Record<Kind, string>;
  ground: string;
  /** The lines as drawn with nothing lit, and with something lit; and the lines of what is lit. */
  line: string;
  lineQuiet: string;
  lineLit: string;
  text: string;
  /** The colour names are written in, and the letters they are written in (and in bold, for the one lit). */
  dim: string;
  font: string;
  fontStrong: string;
  /** How large the names' letters are, in pixels. */
  letters: number;
}

/** A colour the browser computed, see-through by `alpha`. */
export function faded(colour: string, alpha: number): string {
  const parts = colour.match(/[\d.]+/g);
  if (!parts || parts.length < 3) return colour;
  return `rgba(${parts[0]}, ${parts[1]}, ${parts[2]}, ${alpha})`;
}

/** The colours the page wears now: read again whenever the theme or the light changes (`themechange`). */
export function lookNow(): Look {
  const probe = document.createElement('span');
  probe.className = 'graph-name';
  probe.hidden = true;
  document.body.append(probe);
  const token = (name: string) => {
    probe.style.color = `var(--${name})`;
    return getComputedStyle(probe).color;
  };
  const ink = Object.fromEntries(KINDS.map((kind) => [kind, token(KIND_INK[kind])])) as Record<Kind, string>;
  const line = token('line-strong');
  const text = token('text');
  const style = getComputedStyle(probe);
  const letters = parseFloat(style.fontSize) || 11.5;
  const font = `${letters}px ${style.fontFamily}`;
  const look: Look = {
    ink,
    unlit: Object.fromEntries(KINDS.map((kind) => [kind, faded(ink[kind], 0.22)])) as Record<Kind, string>,
    ground: token('bg0'),
    line: faded(line, 0.9),
    lineQuiet: faded(line, 0.35),
    lineLit: faded(text, 0.55),
    text,
    dim: token('dim'),
    font,
    fontStrong: `600 ${font}`,
    letters,
  };
  probe.remove();
  return look;
}

/** What is drawn now: the graph, where each thing stands (`dims` numbers each, nothing until it is laid out), and which are chosen and pointed at. */
export interface Shown {
  drawn: Drawn;
  pos: Float32Array | null;
  dims: 2 | 3;
  chosen: number | null;
  hovered: number | null;
}

/** The things lit, where one is pointed at or chosen: it and those beside it. Nothing where none is, which lights them all. */
export function litOf(shown: Pick<Shown, 'drawn' | 'chosen' | 'hovered'>): Set<number> | null {
  const at = shown.hovered ?? shown.chosen;
  if (at === null) return null;
  return new Set([at, ...besideOf(shown.drawn, at)]);
}

/** Where the thing `i` stands, its first `dims` numbers: nothing where it has not been laid out in the dimensions shown. */
export function standing(shown: Shown, i: number, dims: 2 | 3): Float32Array | null {
  const { pos } = shown;
  if (!pos || shown.dims !== dims || pos.length < (i + 1) * dims) return null;
  return pos.subarray(i * dims, (i + 1) * dims);
}

/** A way of drawing the graph: flat on a canvas (`Flat`), or in three dimensions (`graph3d.ts`). */
export interface Surface {
  readonly dims: 2 | 3;
  /** Draws a frame of what is shown. */
  draw(shown: Shown): void;
  /** Where the thing `i` is seen, in pixels from the stage's top left, and how large; nothing where it is behind whoever looks. */
  seen(shown: Shown, i: number): { x: number; y: number; r: number } | null;
  /** The thing a point of the stage is on, found by where each is seen as it was last drawn (`Spots`). */
  hit(shown: Shown, x: number, y: number): number | null;
  /** Shows the whole graph, or, where it was moved by hand, leaves it where it was put (`touched`). */
  fit(shown: Shown): void;
  /** Brings the thing `i` to the middle. */
  centre(shown: Shown, i: number): void;
  zoom(by: number): void;
  /** Whether the person has moved or zoomed it (or a thing was brought to the middle), after which it is no longer fitted as the layout moves. */
  touched: boolean;
  look(look: Look): void;
  resize(width: number, height: number): void;
  dispose(): void;
}

/** Each kind's things by their places, worked out once for each graph drawn: what a colour's path is drawn of. */
const byKind = new WeakMap<Drawn, Int32Array[]>();
export function kindsOf(drawn: Drawn): Int32Array[] {
  let made = byKind.get(drawn);
  if (!made) {
    const lists = KINDS.map(() => [] as number[]);
    drawn.nodes.forEach((node, i) => lists[KINDS.indexOf(node.kind)]!.push(i));
    made = lists.map((list) => Int32Array.from(list));
    byKind.set(drawn, made);
  }
  return made;
}

/** Below how many pixels across a thing is drawn as a square: too small to be seen round, and far cheaper. */
const SQUARE_BELOW = 1.6;
/** How wide a dot is drawn once, in pixels, to be stamped at the size of each thing (smaller, or a little larger). */
const DOT = 64;

/** Every line and thing drawn on a canvas of its own, and what it was drawn of: stamped whole while only what is lit changes. */
interface Layer {
  canvas: HTMLCanvasElement;
  drawn: Drawn;
  pos: Float32Array | null;
  view: string;
  look: Look;
}

/**
 * The graph flat on a canvas: dragged to move it about, the wheel (or two
 * fingers) to zoom about the pointer. Moved or zoomed, `moved` is told, so
 * that the page draws again.
 */
export class Flat implements Surface {
  readonly dims = 2 as const;
  private readonly context: CanvasRenderingContext2D;
  private colours: Look;
  private width = 1;
  private height = 1;
  /** What a unit of the layout is on the stage, and where the layout's middle is seen. */
  private scale = 1;
  private x = 0;
  private y = 0;
  touched = false;
  private readonly off: () => void;
  private readonly canvas: HTMLCanvasElement;
  /** Where each was seen as last drawn, and whether its grid is made of that. */
  private readonly spots = new Spots();
  private indexed = false;
  /** What lies under what is lit, as last drawn: in the things' colours (nothing lit), and quiet (something lit). */
  private readonly layers: (Layer | undefined)[] = [];
  private seenFor: { drawn: Drawn | null; pos: Float32Array | null; view: string } = { drawn: null, pos: null, view: '' };
  /** A dot of each colour, drawn once: stamping it eight thousand times is far cheaper than eight thousand arcs, or one path of them. */
  private readonly dots = new Map<string, HTMLCanvasElement>();

  private dot(ink: string): HTMLCanvasElement {
    let made = this.dots.get(ink);
    if (!made) {
      made = document.createElement('canvas');
      made.width = DOT;
      made.height = DOT;
      const c = made.getContext('2d')!;
      c.fillStyle = ink;
      c.beginPath();
      c.arc(DOT / 2, DOT / 2, DOT / 2 - 1, 0, Math.PI * 2);
      c.fill();
      this.dots.set(ink, made);
    }
    return made;
  }

  constructor(canvas: HTMLCanvasElement, look: Look, moved: () => void) {
    this.canvas = canvas;
    this.context = canvas.getContext('2d')!;
    this.colours = look;
    // Moved by a drag that began on nothing (a press on a thing is the page's), zoomed by the wheel about the pointer.
    const pointers = new Map<number, { x: number; y: number }>();
    let pinch = 0;
    const down = (event: PointerEvent) => {
      pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
    };
    const move = (event: PointerEvent) => {
      const was = pointers.get(event.pointerId);
      if (!was) return;
      if (pointers.size === 2) {
        const [a, b] = [...pointers.values()];
        pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
        const [c, d] = [...pointers.values()];
        const apart = Math.hypot(c!.x - d!.x, c!.y - d!.y);
        if (pinch > 0) this.zoomAt(apart / pinch, (a!.x + b!.x) / 2 - canvas.getBoundingClientRect().left, (a!.y + b!.y) / 2 - canvas.getBoundingClientRect().top);
        pinch = apart;
      } else {
        this.x += event.clientX - was.x;
        this.y += event.clientY - was.y;
        pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
      }
      this.touched = true;
      moved();
    };
    const up = (event: PointerEvent) => {
      pointers.delete(event.pointerId);
      pinch = 0;
    };
    const wheel = (event: WheelEvent) => {
      event.preventDefault();
      const box = canvas.getBoundingClientRect();
      this.zoomAt(Math.exp(-event.deltaY * 0.0015), event.clientX - box.left, event.clientY - box.top);
      this.touched = true;
      moved();
    };
    canvas.addEventListener('pointerdown', down);
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
    canvas.addEventListener('wheel', wheel, { passive: false });
    this.off = () => {
      canvas.removeEventListener('pointerdown', down);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('pointercancel', up);
      canvas.removeEventListener('wheel', wheel);
    };
  }

  private zoomAt(by: number, x: number, y: number): void {
    const scale = Math.min(8, Math.max(0.05, this.scale * by));
    const ratio = scale / this.scale;
    this.x = x - (x - this.x) * ratio;
    this.y = y - (y - this.y) * ratio;
    this.scale = scale;
  }

  zoom(by: number): void {
    this.zoomAt(by, this.width / 2, this.height / 2);
    this.touched = true;
  }

  resize(width: number, height: number): void {
    const ratio = window.devicePixelRatio || 1;
    // Kept where it was seen: the middle stays the middle.
    this.x += (width - this.width) / 2;
    this.y += (height - this.height) / 2;
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
    this.canvas.width = Math.round(this.width * ratio);
    this.canvas.height = Math.round(this.height * ratio);
    this.context.setTransform(ratio, 0, 0, ratio, 0, 0);
  }

  look(look: Look): void {
    this.colours = look;
    this.dots.clear();
  }

  seen(shown: Shown, i: number): { x: number; y: number; r: number } | null {
    const at = standing(shown, i, 2);
    if (!at) return null;
    return { x: this.x + at[0]! * this.scale, y: this.y + at[1]! * this.scale, r: radiusOf(shown.drawn.nodes[i]!) * Math.sqrt(this.scale) };
  }

  hit(shown: Shown, x: number, y: number): number | null {
    if (this.spots.n !== shown.drawn.nodes.length) return null;
    if (!this.indexed) {
      this.spots.index(this.width, this.height);
      this.indexed = true;
    }
    return this.spots.at(x, y);
  }

  fit(shown: Shown): void {
    const n = shown.drawn.nodes.length;
    const pos = shown.dims === 2 ? shown.pos : null;
    if (n === 0 || !pos) {
      this.scale = 1;
      this.x = this.width / 2;
      this.y = this.height / 2;
      return;
    }
    let [left, top, right, bottom] = [Infinity, Infinity, -Infinity, -Infinity];
    for (let i = 0; i < n; i++) {
      const x = pos[i * 2]!;
      const y = pos[i * 2 + 1]!;
      if (x < left) left = x;
      if (x > right) right = x;
      if (y < top) top = y;
      if (y > bottom) bottom = y;
    }
    // Nothing of it laid out yet (what is new waits for the worker): left as it is.
    if (left === Infinity) return;
    const room = 48;
    this.scale = Math.min(3, Math.max(0.05, Math.min((this.width - room * 2) / Math.max(1, right - left), (this.height - room * 2) / Math.max(1, bottom - top))));
    this.x = this.width / 2 - ((left + right) / 2) * this.scale;
    this.y = this.height / 2 - ((top + bottom) / 2) * this.scale;
  }

  centre(shown: Shown, i: number): void {
    const at = standing(shown, i, 2);
    if (!at) return;
    this.x = this.width / 2 - at[0]! * this.scale;
    this.y = this.height / 2 - at[1]! * this.scale;
  }

  draw(shown: Shown): void {
    const { context: c, colours, spots, width, height } = this;
    const { drawn } = shown;
    c.clearRect(0, 0, width, height);
    const n = drawn.nodes.length;
    const pos = shown.dims === 2 ? shown.pos : null;
    if (!pos || pos.length < n * 2) {
      spots.size(n);
      this.indexed = false;
      return;
    }
    const lit = litOf(shown);
    const dimmed = lit !== null;
    // What lies under whatever is lit, drawn again only where the graph, where it stands, the view or the theme changed.
    const view = `${this.x}|${this.y}|${this.scale}|${width}|${height}`;
    if (this.seenFor.pos !== pos || this.seenFor.drawn !== drawn || this.seenFor.view !== view) this.see(drawn, pos, view);
    let layer = this.layers[dimmed ? 1 : 0];
    if (!layer || layer.drawn !== drawn || layer.pos !== pos || layer.view !== view || layer.look !== colours) {
      layer = this.under(drawn, dimmed, layer?.canvas);
      layer.pos = pos;
      layer.view = view;
      this.layers[dimmed ? 1 : 0] = layer;
    }
    c.drawImage(layer.canvas, 0, 0, width, height);
    const { x: sx, y: sy, r: sr } = spots;
    const focus = shown.hovered ?? shown.chosen;
    if (focus !== null && lit) {
      // What is lit over it: the lines of the one pointed at or chosen, and it and those beside it in their colours.
      c.lineWidth = 1.5;
      c.strokeStyle = colours.lineLit;
      c.beginPath();
      for (const other of besideOf(drawn, focus)) {
        c.moveTo(sx[focus]!, sy[focus]!);
        c.lineTo(sx[other]!, sy[other]!);
      }
      c.stroke();
      for (const i of lit) this.stamp(c, i, colours.ink[drawn.nodes[i]!.kind]);
    }
    // The one chosen wears a ring, as what has the keyboard does.
    if (shown.chosen !== null) {
      const i = shown.chosen;
      c.lineWidth = 2;
      c.strokeStyle = colours.text;
      c.beginPath();
      c.arc(sx[i]!, sy[i]!, sr[i]! + 3.5, 0, Math.PI * 2);
      c.stroke();
    }
  }

  /** Where each is seen, once for where they stand and the view: what each is drawn at, and what the pointer is found over. */
  private see(drawn: Drawn, pos: Float32Array, view: string): void {
    const { spots } = this;
    const n = drawn.nodes.length;
    spots.size(n);
    this.indexed = false;
    const grow = Math.sqrt(this.scale);
    for (let i = 0; i < n; i++) {
      spots.x[i] = this.x + pos[i * 2]! * this.scale;
      spots.y[i] = this.y + pos[i * 2 + 1]! * this.scale;
      spots.r[i] = radiusOf(drawn.nodes[i]!) * grow;
    }
    this.seenFor = { drawn, pos, view };
  }

  /** A thing stamped as a dot of `ink`, or a square where it is too small to be seen round; nothing where it is off the stage. */
  private stamp(c: CanvasRenderingContext2D, i: number, ink: string): void {
    const x = this.spots.x[i]!;
    const y = this.spots.y[i]!;
    const r = this.spots.r[i]!;
    if (x < -r || y < -r || x > this.width + r || y > this.height + r) return;
    if (r < SQUARE_BELOW) {
      c.fillStyle = ink;
      c.fillRect(x - r, y - r, r * 2, r * 2);
    } else c.drawImage(this.dot(ink), x - r, y - r, r * 2, r * 2);
  }

  /** Every line and every thing, quiet (`dimmed`, under what is lit) or in their colours, on a canvas of their own. */
  private under(drawn: Drawn, dimmed: boolean, reused: HTMLCanvasElement | undefined): Layer {
    const { colours, width, height } = this;
    const ratio = window.devicePixelRatio || 1;
    const canvas = reused ?? document.createElement('canvas');
    if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
      canvas.width = Math.round(width * ratio);
      canvas.height = Math.round(height * ratio);
    }
    const c = canvas.getContext('2d')!;
    c.setTransform(ratio, 0, 0, ratio, 0, 0);
    c.clearRect(0, 0, width, height);
    const { x: sx, y: sy } = this.spots;
    const { ends } = drawn;
    const off = (a: number, b: number) => (sx[a]! < 0 && sx[b]! < 0) || (sy[a]! < 0 && sy[b]! < 0) || (sx[a]! > width && sx[b]! > width) || (sy[a]! > height && sy[b]! > height);
    c.lineWidth = 1;
    c.strokeStyle = dimmed ? colours.lineQuiet : colours.line;
    c.beginPath();
    for (let e = 0; e < ends.length; e += 2) {
      const a = ends[e]!;
      const b = ends[e + 1]!;
      if (off(a, b)) continue;
      c.moveTo(sx[a]!, sy[a]!);
      c.lineTo(sx[b]!, sy[b]!);
    }
    c.stroke();
    const lists = kindsOf(drawn);
    KINDS.forEach((kind, k) => {
      const ink = dimmed ? colours.unlit[kind] : colours.ink[kind];
      for (const i of lists[k]!) this.stamp(c, i, ink);
    });
    return { canvas, drawn, pos: null, view: '', look: colours };
  }

  dispose(): void {
    this.off();
  }
}
