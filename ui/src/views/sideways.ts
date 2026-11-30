// A row of tabs with more in it than fits is moved along by the wheel, which
// on most mice only turns up and down, and brings the tab that is showing
// into sight when another is chosen.

/** Turns the wheel sideways over a row that has more than fits. Where the row fits, or the wheel is already going sideways, it is left alone. */
export function sideways(event: WheelEvent): void {
  const row = event.currentTarget as HTMLElement;
  if (row.scrollWidth <= row.clientWidth || Math.abs(event.deltaX) >= Math.abs(event.deltaY)) return;
  // A wheel that counts in lines, not in dots, turns a line's worth each.
  row.scrollLeft += event.deltaMode === 1 ? event.deltaY * 16 : event.deltaY;
  event.preventDefault();
}

/**
 * Where a row that scrolls sideways is cut, as its fade says: at its start where it has been moved along, at its end
 * where more is past it, both, or neither where all of it is in sight. Within a pixel is no cut.
 */
export function cutOf(at: number, shown: number, whole: number): '' | 'start' | 'end' | 'both' {
  const start = at > 1;
  const end = at + shown < whole - 1;
  return start && end ? 'both' : start ? 'start' : end ? 'end' : '';
}

/** Where a tab and its row are drawn, across. */
export interface Across {
  left: number;
  right: number;
}

/**
 * How far a row is to be moved to have `tab` whole in sight within `frame`: back where it begins before the row's
 * start, on where it ends past the row's end, nothing where it is in sight. By whole pixels past that, so that a tab
 * that begins between two pixels is whole in sight and not short of its edge by part of one.
 */
export function shownBy(tab: Across, frame: Across): number {
  if (tab.left < frame.left) return -Math.ceil(frame.left - tab.left);
  if (tab.right > frame.right) return Math.ceil(tab.right - frame.right);
  return 0;
}

const stillAsked = (): boolean => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/**
 * Brings the tab that is showing into sight in its row, if the row has been moved off it or it was added past the
 * end. Measured by where each is drawn. Only the row is moved, never the page or what holds the row. `smoothly`
 * glides it there where motion is not asked to be less, for a tab chosen or added while the row is in sight; it is
 * at once otherwise, and where the row is first drawn or changes width.
 */
export function reveal(row: HTMLElement | null, { smoothly = false }: { smoothly?: boolean } = {}): void {
  const chosen = row?.querySelector<HTMLElement>('[aria-selected="true"]');
  if (!row || !chosen) return;
  const by = shownBy(chosen.getBoundingClientRect(), row.getBoundingClientRect());
  if (by === 0) return;
  if (smoothly && !stillAsked()) row.scrollTo({ left: row.scrollLeft + by, behavior: 'smooth' });
  else row.scrollLeft += by;
}
