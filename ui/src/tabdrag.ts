// A tab carried along a row of tabs, as a browser's own row draws it (card
// 772): the tab is held under the pointer, and the other tabs move aside
// for it, so the row shows the order it will have before it is let go.
// These are the plain parts: where among a row's tabs the held one would be
// put down, how far each of the others moves to open the gap for it, and
// how fast a row that scrolls is scrolled while the pointer is held near
// one of its ends. What draws them is `workbench.tsx` and `tabheld.ts`.
//
// Every tab of a row is as wide as every other (`style.css`), so a row is a
// line of places a pitch apart: where a tab is put down is a place, and a
// tab moved aside is moved by whole places. The order of the tabs is not
// changed until the tab is let go, so nothing in the panes is drawn again
// while it is carried; the tabs are only moved where they are drawn.

/**
 * How many places each of a row's tabs is moved while `held` is carried, keyed by the tab; those not moved are not in
 * it. `gap` is the place among the row's other tabs (all but `held`, in their order) where the held one would go, or
 * null where it is not to go into this row. A row it is in closes up behind it where it would go elsewhere; a row it is
 * not in opens a place for it where it would come.
 */
export function shifted(keys: readonly string[], held: string, gap: number | null): Map<string, number> {
  const inRow = keys.includes(held);
  const moved = new Map<string, number>();
  let i = 0;
  keys.forEach((key, was) => {
    if (key === held) return;
    const now = gap === null ? (inRow ? i : was) : i < gap ? i : i + 1;
    if (now !== was) moved.set(key, now - was);
    i += 1;
  });
  return moved;
}

/**
 * The place a held tab whose left edge is at `left` would be put down at, among `count` other tabs of a row whose
 * first place starts at `origin` and whose places are `pitch` apart: the nearest, so that it takes a neighbour's place
 * once it is more than half over it, as a browser's does; never before the first or after the last.
 */
export function slotAt(left: number, origin: number, pitch: number, count: number): number {
  if (!(pitch > 0)) return count;
  return Math.min(count, Math.max(0, Math.round((left - origin) / pitch)));
}

/** How near either end of a row's room the pointer is to scroll it, in pixels. */
export const NEAR_END = 40;
/** The most a row is scrolled in one frame, with the pointer at its very end. */
export const FASTEST = 14;

/**
 * How far a row whose tabs are in sight from `start` to `end` across the window, scrolled `scroll` of `most`, is
 * scrolled in a frame with the pointer at `x`: towards the end it is near, the faster the nearer, and not past
 * either end of the row; nothing where the pointer is not near one.
 */
export function rolled(x: number, start: number, end: number, scroll: number, most: number): number {
  if (end - start < NEAR_END * 3) return 0;
  const before = start + NEAR_END - x;
  const after = x - (end - NEAR_END);
  if (before > 0 && scroll > 0) return -Math.min(scroll, Math.ceil((FASTEST * Math.min(before, NEAR_END)) / NEAR_END));
  if (after > 0 && scroll < most) return Math.min(most - scroll, Math.ceil((FASTEST * Math.min(after, NEAR_END)) / NEAR_END));
  return 0;
}
