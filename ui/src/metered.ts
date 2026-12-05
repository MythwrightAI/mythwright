// What the frame meter makes of what it measured (card 960), as plain functions with their cases: which kind of
// moment a frame was drawn in, and the figures of a minute's gaps between frames.

/** The moment a frame was drawn in: the pointer moving over a table, nothing happening, or anything else. */
export type Kind = 'pointer' | 'rest' | 'other';

/** A frame is over a table while the pointer moved over one this long before it, in ms. */
export const POINTER_MS = 200;
/** Nothing happens once nothing was pressed, moved or scrolled for this long, in ms. */
export const REST_MS = 2000;

/** The kind of moment at `now`, the pointer last over a table at `table` and anything last done at `any`. */
export function kindNow(now: number, table: number, any: number): Kind {
  if (now - table <= POINTER_MS) return 'pointer';
  if (now - any >= REST_MS) return 'rest';
  return 'other';
}

/** A minute's gaps between frames, in ms: how many, the middle one, the 95th of a hundred and the slowest. */
export interface Figures {
  frames: number;
  middle: number;
  p95: number;
  slowest: number;
}

const tenth = (ms: number) => Math.round(ms * 10) / 10;

export function figuresOf(gaps: readonly number[]): Figures {
  if (gaps.length === 0) return { frames: 0, middle: 0, p95: 0, slowest: 0 };
  const sorted = [...gaps].sort((a, b) => a - b);
  const at = (part: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * part))]!;
  return { frames: sorted.length, middle: tenth(at(0.5)), p95: tenth(at(0.95)), slowest: tenth(sorted.at(-1)!) };
}
