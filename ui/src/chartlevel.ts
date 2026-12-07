// How far a chart is zoomed, as a percentage, and what is typed to zoom it so (card 1060; the owner, 2026-12-07: "next
// to the zoom icon can we include an input that says what our zoom level is at"). The whole of what an axis reaches is
// 100%, half of it 200%; an axis of words by its places. Plain functions with cases (`chartlevel.test.ts`); the box is
// `views/chartlevel.tsx`, and what is zoomed is each panel's (`views/charted.tsx`).

import type { Range } from './chartzoom.ts';

/** How many pixels of a wheel over the box are one press of zoom in or out: about a notch. */
export const LEVEL_NOTCH = 100;

/** The zoom of an axis drawn over `now` of `all` it reaches: 100 where it is all of it; on a log scale by powers of ten. */
export function levelOf(now: Range, all: Range, log = false): number {
  const [n, a] = log && now.lo > 0 && all.lo > 0 ? [Math.log10(now.hi) - Math.log10(now.lo), Math.log10(all.hi) - Math.log10(all.lo)] : [now.hi - now.lo, all.hi - all.lo];
  if (!(n > 0) || !(a > 0)) return 100;
  return Math.max(100, (a / n) * 100);
}

/** The zoom of an axis of words, `places` of `count` drawn. */
export function placesLevel(places: number, count: number): number {
  return places > 0 && count > 0 ? Math.max(100, (count / places) * 100) : 100;
}

/** How many places of `count` are drawn at `level`: never fewer than two, never more than all. */
export function placesAt(level: number, count: number): number {
  return Math.max(Math.min(2, count), Math.min(count, Math.round((count * 100) / level)));
}

/** What is typed into the box as a zoom: a number more than nothing, with or without %, written either way of grouping; nothing where it is none. */
export function levelTyped(typed: string): number | null {
  const text = typed.trim().replace(/%$/, '').trim().replace(/,(?=\d{3}\b)/g, '');
  if (!/^\d+(\.\d+)?$/.test(text)) return null;
  const level = Number(text);
  return level > 0 ? level : null;
}

/** A zoom as the box says it: a whole percentage, grouped. */
export function levelSaid(level: number): string {
  return `${Math.round(level).toLocaleString('en-US')}%`;
}

/** How many presses of zoom in (more than nothing) or out a wheel's turn comes to, of what was turned and not yet a press: up is in. */
export function levelTurned(kept: number, pixels: number): { presses: number; kept: number } {
  const turned = kept + pixels;
  const presses = Math.trunc(turned / LEVEL_NOTCH);
  return { presses: -presses, kept: turned - presses * LEVEL_NOTCH };
}

// ---- An x and a y range typed (card 1060; the owner: "can we make it so you input an x and y range for the zoom")

/** What an axis's ends are typed as: a date and time, a number, a number more than nothing on a log scale, or a place of words. */
export type EndKind = 'time' | 'number' | 'log' | 'words';

/** An end as its box first says it: a time as `2026-11-28T16:18` (the clock the chart is drawn on), a number as it is, a place by its order. */
export function endWritten(value: number, kind: EndKind): string {
  if (kind === 'time') return new Date(value).toISOString().slice(0, 16);
  if (kind === 'words') return String(Math.round(value));
  return String(Number(value.toPrecision(6)));
}

/** An end typed: nothing where the box is empty (that end of all of it), its value, or why it is none. */
function endRead(typed: string, kind: EndKind, end: string): { value: number | null } | { wrong: string } {
  const text = typed.trim();
  if (!text) return { value: null };
  if (kind === 'time') {
    const found = /^(\d{4}-\d{2}-\d{2})(?:[T ](\d{1,2}:\d{2}))?$/.exec(text);
    const day = found ? Date.parse(`${found[1]}T${found[2] ?? '00:00'}:00Z`) : NaN;
    return Number.isFinite(day) ? { value: day } : { wrong: `${end} is a day and a time, as 2026-11-28 16:18` };
  }
  const number = Number(text.replace(/,(?=\d{3}\b)/g, ''));
  if (!Number.isFinite(number)) return { wrong: `${end} is a number` };
  if (kind === 'log' && number <= 0) return { wrong: `${end} is more than nothing: a log axis holds nothing at or under it` };
  return { value: number };
}

/**
 * The range typed for an axis called `axis`, of `all` it reaches: an end left empty is that end of all of it; both empty
 * is no zoom of it (`null`). A range that is no range (from at or after to) is said in a sentence, and nothing is zoomed.
 */
export function rangeTyped(axis: string, typed: { from: string; to: string }, kind: EndKind, all: Range): Range | null | string {
  const from = endRead(typed.from, kind, `${axis}'s from`);
  const to = endRead(typed.to, kind, `${axis}'s to`);
  if ('wrong' in from) return `${from.wrong}.`;
  if ('wrong' in to) return `${to.wrong}.`;
  if (from.value === null && to.value === null) return null;
  const lo = from.value ?? all.lo;
  const hi = to.value ?? all.hi;
  if (lo >= hi) return `${axis}'s from is at or after its to: say a from before the to, or leave one empty for that end of it all.`;
  return { lo, hi };
}
