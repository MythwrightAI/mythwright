// The mark under the tab that is chosen in a row of tabs, and beside the
// place chosen on the rail: one to a row, which slides to the one chosen
// next rather than going out under one and coming on under another
// (`views/slidemark.tsx` keeps it there). These are the plain parts:
// where it is drawn for a tab, and whether it slides there or is put
// there at once.

/** Which way a row runs: across, as a row of tabs does, or down, as the rail does. */
export type Axis = 'x' | 'y';

/** A box, in pixels. */
export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** A row's box as a mark inside it reckons from: where it is drawn, its border, and how far it is scrolled. */
export interface RowBox extends Box {
  clientLeft: number;
  clientTop: number;
  scrollLeft: number;
  scrollTop: number;
}

/** How long a slide takes, in milliseconds: long enough to be seen going, short enough not to be waited for. */
export const SLIDE_MS = 180;

/** How a slide goes: quickly away, slowing as it comes to the tab. */
export const SLIDE_EASE = 'cubic-bezier(0.2, 0, 0, 1)';

/**
 * How wide the mark across is drawn before it is stretched to a tab (`slidemark.css`). It is stretched rather than
 * given the tab's width, so that a slide changes nothing but how it is drawn, and lays nothing out again.
 */
export const BASE = 100;

/**
 * Where a tab is in its row, as a mark inside the row is placed: from the row's padding edge, scrolled with what the
 * row holds. Both are read as drawn on the page, so whatever moves the two together (a drawer coming in) moves nothing.
 */
export function inRow(tab: Box, row: RowBox): Box {
  return {
    left: tab.left - row.left - row.clientLeft + row.scrollLeft,
    top: tab.top - row.top - row.clientTop + row.scrollTop,
    width: tab.width,
    height: tab.height,
  };
}

/** Rounded to a hundredth of a pixel, so that the same place is written the same way and is seen as no move. */
const near = (value: number): number => Math.round(value * 100) / 100;

/**
 * How the mark is drawn for a tab at `at` in its row. Across, it lies along the tab's foot as wide as the tab (it is
 * drawn upward from its top by its own height, `slidemark.css`); down, beside the place, as tall as the style sheet
 * makes it.
 */
export function markAt(axis: Axis, at: Box): string {
  if (axis === 'y') return `translate(${near(at.left)}px, ${near(at.top)}px)`;
  return `translate(${near(at.left)}px, ${near(at.top + at.height)}px) scaleX(${near((at.width / BASE) * 100) / 100})`;
}

/** What is known as the mark is placed again. */
export interface Placing {
  /** It was under a tab that was drawn: there is a place to slide from. */
  was: boolean;
  /** The tab chosen now is another than the one it was under. */
  other: boolean;
  /** The tab chosen now is drawn: its row is on the page and has a size. */
  drawn: boolean;
  /** It is sliding now, to where it was going before this. */
  moving: boolean;
  /** Less motion is asked for. */
  still: boolean;
}

/**
 * Whether the mark slides to where it is to be, or is put there at once. It slides from one tab chosen to another,
 * and goes on sliding where it was already, to wherever the tab it is going to now is (a tab made wider as it is
 * chosen). Drawn the first time, coming from no tab, following a tab that changed width or moved, or where less motion
 * is asked for, it is put there.
 */
export function slides({ was, other, drawn, moving, still }: Placing): boolean {
  return !still && drawn && (moving || (was && other));
}
