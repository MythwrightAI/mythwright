// Where a pointer is on a chart (`views/charted.tsx`), and the range each of
// its axes is drawn over (card 879; the owner, 2026-12-03: "no matter where i
// point my mouse i get a tooltip" and "if i wanted to basically see the top
// and bottom as 75 and 150 instead of 0 and 1000"). Plain functions with
// cases (`chartzoom.test.ts`).
//
// A chart says a row only where the pointer is near one of its marks: a
// point within `NEAR` of its middle (a hit target a little larger than the
// mark, as the dataviz guidance has it), a bar within `SLACK` of its edges
// and never less than `LEAST` tall, and along a line the nearest place along
// the x axis, as a crosshair finds it, but only over the plot itself.
//
// An axis is drawn over the range its rows reach, rounded out to a ruling
// (`scaleOf`), unless it is held: by the range kept with a view (`y_from`,
// `y_to`, `x_from`, `x_to` of `ChartSaid`), or by a box dragged over the plot,
// which zooms in until it is reset. A held axis starts and ends where it is
// held (`heldScale`), its ends named, and its rulings the round values
// between them.

import type { Scale } from './charts.ts';
import { clockOf, dayAt, momentSaid } from './charttime.ts';

/** How near the pointer is to a point's middle, in pixels, for it to say its row. */
export const NEAR = 12;
/** How far past a bar's edges the pointer still counts as on it. */
export const SLACK = 4;
/** The least a bar's hit target is tall, however short the bar is: about it, round the bar's end. */
export const LEAST = 12;
/** How far a box must be dragged, in pixels, along an axis for that axis to be zoomed: less is a press. */
export const DRAGGED = 8;

/** A mark's middle, by the place along the x axis it is of. */
export interface Spot {
  at: number;
  x: number;
  y: number;
}

/** A bar's box, by the place along the x axis it is of. */
export interface Bar {
  at: number;
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** The plot of a panel, in its pixels: what is within it is what the axes reach. */
export interface Plot {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** A range of an axis, in what it is drawn by: numbers, times, or of words the places' order (from 0). */
export interface Range {
  lo: number;
  hi: number;
}

/** What an axis is held to at either end, where it is: nothing at an end that is where the rows take it. */
export interface Ends {
  lo: number | null;
  hi: number | null;
}

/** What a chart is held to: each axis, where it is. */
export interface Held {
  x?: Ends;
  y?: Ends;
}

/** Whether the pointer is over the plot, or within `slack` of it. */
export function overPlot(plot: Plot, x: number, y: number, slack = 0): boolean {
  return x >= plot.left - slack && x <= plot.left + plot.width + slack && y >= plot.top - slack && y <= plot.top + plot.height + slack;
}

/** The point nearest the pointer, where it is within `near` of its middle; nothing where none is. */
export function nearestPoint(spots: Spot[], x: number, y: number, near = NEAR): number | null {
  let best: number | null = null;
  let far = near;
  for (const spot of spots) {
    const away = Math.hypot(spot.x - x, spot.y - y);
    if (away <= far) [best, far] = [spot.at, away];
  }
  return best;
}

/** The bar the pointer is on, or within `SLACK` of; a short bar is as tall as `LEAST` round its end. The nearest, where boxes overlap. */
export function barAt(bars: Bar[], x: number, y: number): number | null {
  let best: number | null = null;
  let far = Infinity;
  for (const bar of bars) {
    const short = LEAST - (bar.bottom - bar.top);
    // A short bar grows towards its value's end and past it: which end that is is where the bar is not on its baseline.
    const top = bar.top - SLACK - Math.max(0, short / 2);
    const bottom = bar.bottom + SLACK + Math.max(0, short / 2);
    if (x < bar.left - SLACK || x > bar.right + SLACK || y < top || y > bottom) continue;
    const away = Math.abs((bar.left + bar.right) / 2 - x);
    if (away < far) [best, far] = [bar.at, away];
  }
  return best;
}

/** The place along the x axis nearest the pointer, of the marks there are: what a line's crosshair snaps to. */
export function nearestAlong(spots: Pick<Spot, 'at' | 'x'>[], x: number): number | null {
  let best: number | null = null;
  let far = Infinity;
  for (const spot of spots) {
    const away = Math.abs(spot.x - x);
    if (away < far) [best, far] = [spot.at, away];
  }
  return best;
}

/** Digits grouped by a round step: a held axis's rulings. */
function niceStep(raw: number): number {
  const power = 10 ** Math.floor(Math.log10(raw));
  const share = raw / power;
  return (share <= 1 ? 1 : share <= 2 ? 2 : share <= 5 ? 5 : 10) * power;
}

/** A number as a step of `step` writes it, with nothing of a float's dust. */
const rounded = (value: number, step: number) => Number(value.toFixed(Math.max(0, Math.min(12, -Math.floor(Math.log10(step)) + 1))));

/**
 * A scale held from `lo` to `hi`: it starts and ends there, whatever is beyond, and is ruled at its two ends and at the
 * round values between them no nearer an end than `clear` of its length, whose words would crowd the end's. On a log
 * scale, at the powers of ten between.
 */
export function heldScale(lo: number, hi: number, { log = false, count = 4, clear = 0.08 } = {}): Scale {
  const [min, max] = lo < hi ? [lo, hi] : lo > hi ? [hi, lo] : [lo - 0.5, hi + 0.5];
  if (log && min > 0) {
    const inner: number[] = [];
    for (let power = Math.ceil(Math.log10(min)); 10 ** power < max; power++) inner.push(10 ** power);
    const span = Math.log10(max) - Math.log10(min);
    const apart = inner.filter((tick) => (Math.log10(tick) - Math.log10(min)) / span > clear && (Math.log10(max) - Math.log10(tick)) / span > clear);
    return { min, max, ticks: [min, ...apart, max], log: true };
  }
  const step = niceStep((max - min) / count);
  const inner: number[] = [];
  for (let at = Math.ceil(min / step - 1e-9) * step; at < max - 1e-9 * step; at += step) inner.push(rounded(at, step));
  // A ruling `clear` of the axis or less from an end crowds that end's words.
  const apart = inner.filter((tick) => (tick - min) / (max - min) > clear && (max - tick) / (max - min) > clear);
  return { min, max, ticks: [min, ...apart, max], log: false };
}

/** The value at `share` of the way along a scale, from 0 at its start to 1 at its end: where a pixel of a dragged box is. */
export function valueAt(scale: Pick<Scale, 'min' | 'max' | 'log'>, share: number): number {
  if (scale.log && scale.min > 0) return 10 ** (Math.log10(scale.min) + share * (Math.log10(scale.max) - Math.log10(scale.min)));
  return scale.min + share * (scale.max - scale.min);
}

/** What an axis is drawn over where it is held at one end or both: the held ends, and where the rows take it at the other. */
export function heldRange(ends: Ends | undefined, reach: Range | null): Range | null {
  if (!ends || (ends.lo === null && ends.hi === null)) return null;
  const lo = ends.lo ?? reach?.lo ?? null;
  const hi = ends.hi ?? reach?.hi ?? null;
  if (lo === null || hi === null) return null;
  // Held at one end past where the rows reach at the other, the other is a step beyond it.
  if (lo >= hi) return ends.lo === null ? { lo: hi - Math.abs(hi || 1), hi } : { lo, hi: lo + Math.abs(lo || 1) };
  return { lo, hi };
}

/** An end of a range as a view keeps it, in what its x axis is drawn by: a number, or a day with or without the time of day as a time (`charttime.ts`). */
export function endOf(said: number | string | null | undefined): number | null {
  if (typeof said === 'number') return Number.isFinite(said) ? said : null;
  if (typeof said !== 'string' || !said.trim()) return null;
  const day = dayAt(said);
  if (day === null) return null;
  const clock = /^\d{4}-\d{2}-\d{2}[T ](.+)$/.exec(said.trim());
  return day + (clock ? (clockOf(clock[1]!) ?? 0) : 0);
}

/** A time as a view keeps an end of its x axis: the day, and the time of day where it is not midnight (`2026-11-22T09:30`). */
export function endSaid(time: number): string {
  const iso = new Date(time).toISOString();
  return iso.slice(11, 16) === '00:00' ? iso.slice(0, 10) : iso.slice(0, 16);
}

/** A number kept as an end of a range: to three figures past its leading one, so that a dragged box keeps no float's dust. */
export function keptNumber(value: number): number {
  if (value === 0 || !Number.isFinite(value)) return 0;
  const step = 10 ** (Math.floor(Math.log10(Math.abs(value))) - 3);
  return Number((Math.round(value / step) * step).toPrecision(4));
}

/** What a range says beside its axis: `75 to 150`, a time as a row's is (`Nov 22, 2026, 9:30 AM`). */
export function rangeSaid(range: Range, said: (value: number) => string): string {
  return `${said(range.lo)} to ${said(range.hi)}`;
}

/** A time along a held axis as said beside it: its day, and the time of day where it is not midnight. */
export const timeSaid = (time: number) => momentSaid(time, new Date(time).toISOString().slice(11, 16) !== '00:00');

/**
 * A box dragged from one pixel to another as what it zooms to along one axis: nothing where it was dragged less than
 * `DRAGGED` along it. `from` and `to` are pixels along the axis from the plot's start; `at` the value at a share of it.
 */
export function draggedAlong(from: number, to: number, size: number, at: (share: number) => number): Range | null {
  if (Math.abs(to - from) < DRAGGED || size <= 0) return null;
  const clamp = (pixel: number) => Math.max(0, Math.min(1, pixel / size));
  const [a, b] = [at(clamp(Math.min(from, to))), at(clamp(Math.max(from, to)))];
  return a === b ? null : { lo: Math.min(a, b), hi: Math.max(a, b) };
}

/** The places of words a dragged box takes in, by their order, of `count` drawn `band` wide each from `first`: nothing where it takes in one or none. */
export function placesAlong(from: number, to: number, band: number, first: number, count: number): Range | null {
  if (Math.abs(to - from) < DRAGGED || band <= 0) return null;
  const place = (pixel: number) => Math.max(0, Math.min(count - 1, first + Math.floor(pixel / band)));
  const [lo, hi] = [place(Math.min(from, to)), place(Math.max(from, to))];
  return hi > lo ? { lo, hi } : null;
}
