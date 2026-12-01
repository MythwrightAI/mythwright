// A workspace's graph drawn: what the page's colours are as the graph is
// drawn among them, which things are lit (the one pointed at or chosen,
// and those beside it), what every way of drawing it does (`Surface`), and
// the flat one, on a canvas, moved by a drag and zoomed by the wheel. The
// one in three dimensions is `graph3d.ts`, loaded only when it is asked
// for. Each draws when it is asked to and at no other time: the page asks
// once a frame while the layout moves, and when the pointer, the keyboard
// or the theme changes something.

import { besideOf, KIND_INK, KINDS, radiusOf } from './graph.ts';
import type { Drawn, Kind } from './graph.ts';
import type { Layout } from './graphlayout.ts';

/** The page's colours as the browser computes its tokens, which the graph is drawn among. */
export interface Look {
  ink: Record<Kind, string>;
  ground: string;
  line: string;
  strong: string;
  text: string;
}

/** The colours the page wears now: read again whenever the theme or the light changes (`themechange`). */
export function lookNow(): Look {
  const probe = document.createElement('span');
  probe.hidden = true;
  document.body.append(probe);
  const token = (name: string) => {
    probe.style.color = `var(--${name})`;
    return getComputedStyle(probe).color;
  };
  const look = {
    ink: Object.fromEntries(KINDS.map((kind) => [kind, token(KIND_INK[kind])])) as Record<Kind, string>,
    ground: token('bg0'),
    line: token('line-strong'),
    strong: token('faint'),
    text: token('text'),
  };
  probe.remove();
  return look;
}

/** What is drawn now: the graph, where each thing stands, and which are chosen and pointed at. */
export interface Shown {
  drawn: Drawn;
  layout: Layout;
  chosen: number | null;
  hovered: number | null;
}

/** The things lit, where one is pointed at or chosen: it and those beside it. Nothing where none is, which lights them all. */
export function litOf(shown: Pick<Shown, 'drawn' | 'chosen' | 'hovered'>): Set<number> | null {
  const at = shown.hovered ?? shown.chosen;
  if (at === null) return null;
  return new Set([at, ...besideOf(shown.drawn, at)]);
}

/** A way of drawing the graph: flat on a canvas (`Flat`), or in three dimensions (`graph3d.ts`). */
export interface Surface {
  readonly dims: 2 | 3;
  /** Draws a frame of what is shown. */
  draw(shown: Shown): void;
  /** Where the thing `i` is seen, in pixels from the stage's top left, and how large; nothing where it is behind whoever looks. */
  seen(shown: Shown, i: number): { x: number; y: number; r: number } | null;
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

/** The thing nearest a point of the stage, within its size and a few pixels: what a press or the pointer is on. */
export function hitOf(surface: Surface, shown: Shown, x: number, y: number): number | null {
  let found: number | null = null;
  let best = Infinity;
  for (let i = 0; i < shown.drawn.nodes.length; i++) {
    const seen = surface.seen(shown, i);
    if (!seen) continue;
    const far = Math.hypot(seen.x - x, seen.y - y);
    if (far <= Math.max(seen.r + 4, 9) && far < best) {
      best = far;
      found = i;
    }
  }
  return found;
}

/** A colour of the look, see-through by `alpha`. */
export function faded(colour: string, alpha: number): string {
  const parts = colour.match(/[\d.]+/g);
  if (!parts || parts.length < 3) return colour;
  return `rgba(${parts[0]}, ${parts[1]}, ${parts[2]}, ${alpha})`;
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
  }

  seen(shown: Shown, i: number): { x: number; y: number; r: number } {
    const [x = 0, y = 0] = shown.layout.at(i);
    return { x: this.x + x * this.scale, y: this.y + y * this.scale, r: radiusOf(shown.drawn.nodes[i]!) * Math.sqrt(this.scale) };
  }

  fit(shown: Shown): void {
    const n = shown.drawn.nodes.length;
    if (n === 0) {
      this.scale = 1;
      this.x = this.width / 2;
      this.y = this.height / 2;
      return;
    }
    let [left, top, right, bottom] = [Infinity, Infinity, -Infinity, -Infinity];
    for (let i = 0; i < n; i++) {
      const [x = 0, y = 0] = shown.layout.at(i);
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
    }
    const room = 48;
    this.scale = Math.min(3, Math.max(0.05, Math.min((this.width - room * 2) / Math.max(1, right - left), (this.height - room * 2) / Math.max(1, bottom - top))));
    this.x = this.width / 2 - ((left + right) / 2) * this.scale;
    this.y = this.height / 2 - ((top + bottom) / 2) * this.scale;
  }

  centre(shown: Shown, i: number): void {
    const [x = 0, y = 0] = shown.layout.at(i);
    this.x = this.width / 2 - x * this.scale;
    this.y = this.height / 2 - y * this.scale;
  }

  draw(shown: Shown): void {
    const { context: c, colours } = this;
    const { drawn } = shown;
    c.clearRect(0, 0, this.width, this.height);
    const lit = litOf(shown);
    const at = drawn.nodes.map((_, i) => this.seen(shown, i));
    // The edges first, under the things: those of what is lit drawn again over the rest, stronger.
    c.lineWidth = 1;
    c.strokeStyle = faded(colours.line, lit ? 0.35 : 0.9);
    c.beginPath();
    for (const edge of drawn.edges) {
      const a = at[drawn.index.get(edge.from)!]!;
      const b = at[drawn.index.get(edge.to)!]!;
      c.moveTo(a.x, a.y);
      c.lineTo(b.x, b.y);
    }
    c.stroke();
    const focus = shown.hovered ?? shown.chosen;
    if (focus !== null) {
      c.lineWidth = 1.5;
      c.strokeStyle = faded(colours.text, 0.55);
      c.beginPath();
      for (const edge of drawn.edges) {
        const from = drawn.index.get(edge.from)!;
        const to = drawn.index.get(edge.to)!;
        if (from !== focus && to !== focus) continue;
        c.moveTo(at[from]!.x, at[from]!.y);
        c.lineTo(at[to]!.x, at[to]!.y);
      }
      c.stroke();
    }
    for (let i = 0; i < drawn.nodes.length; i++) {
      const { x, y, r } = at[i]!;
      if (x < -r || y < -r || x > this.width + r || y > this.height + r) continue;
      const ink = colours.ink[drawn.nodes[i]!.kind];
      c.fillStyle = lit && !lit.has(i) ? faded(ink, 0.22) : ink;
      c.beginPath();
      c.arc(x, y, r, 0, Math.PI * 2);
      c.fill();
    }
    // The one chosen wears a ring, as what has the keyboard does.
    if (shown.chosen !== null) {
      const { x, y, r } = at[shown.chosen]!;
      c.lineWidth = 2;
      c.strokeStyle = colours.text;
      c.beginPath();
      c.arc(x, y, r + 3.5, 0, Math.PI * 2);
      c.stroke();
    }
  }

  dispose(): void {
    this.off();
  }
}
