// What a carried tab reads of the rows of tabs on the page, and how the tabs
// settle once it is let go (card 772). The plain parts are `tabdrag.ts`.
//
// A row is read from where its tabs are laid out (`offsetLeft`), which
// moving them aside with a transform does not change: the places are the
// same however far the tabs have been moved, and nothing is laid out again
// to read them.

import { SLIDE_EASE } from './slidemark.ts';

/** How long the tabs take to settle into their places once the held one is let go, in milliseconds. */
export const SETTLE_MS = 160;

/** Whether less motion is asked for: then the tabs move aside and settle at once, with no slide. */
export const still = (): boolean => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/** A row of tabs as a carried tab reads it, in the window's pixels as it is scrolled now. */
export interface Row {
  element: HTMLElement;
  /** Its tabs' keys, in their order. */
  keys: string[];
  /** Where its first place starts across the window, and how far apart its places are. */
  origin: number;
  pitch: number;
  /** How wide its tabs are. */
  width: number;
  /** Where its inside starts down the window, which a tab's `offsetTop` is from. */
  top: number;
  /** Where its tabs are in sight across the window: from its start to what stays at its end (the +, Help and the bell). */
  start: number;
  end: number;
}

/** The row of tabs of the group `group` in `area`, read as it is drawn now; or none, where it has no tab. */
export function readRow(area: HTMLElement, group: string): Row | null {
  const element = area.querySelector<HTMLElement>(`.tabs[data-group="${CSS.escape(group)}"]`);
  const tabs = element ? [...element.querySelectorAll<HTMLElement>(':scope > .tab[data-key]')] : [];
  const [first] = tabs;
  if (!element || !first) return null;
  const box = element.getBoundingClientRect();
  const pitch = pitchOf(element);
  const inside = box.left + element.clientLeft - element.scrollLeft;
  const kept = ['.tabs-new', '.tabs-tail'].reduce((sum, part) => sum + (element.querySelector<HTMLElement>(`:scope > ${part}`)?.offsetWidth ?? 0), 0);
  return {
    element,
    keys: tabs.map((tab) => tab.dataset.key!),
    origin: inside + first.offsetLeft,
    pitch,
    width: first.offsetWidth,
    top: box.top + element.clientTop,
    start: box.left + element.clientLeft,
    end: box.left + element.clientLeft + element.clientWidth - kept,
  };
}

/** How far apart a row's places are: from where its first two tabs are laid out, or one tab's width with its margins. */
function pitchOf(row: HTMLElement | null): number {
  const [first, second] = row ? row.querySelectorAll<HTMLElement>(':scope > .tab[data-key]') : [];
  if (!first) return 0;
  if (second) return second.offsetLeft - first.offsetLeft;
  const style = getComputedStyle(first);
  return first.offsetWidth + (parseFloat(style.marginLeft) || 0) + (parseFloat(style.marginRight) || 0);
}

/** Where every tab of `area` is drawn now, by its key, the held one where it is held (`.tab-held`). */
export function drawnTabs(area: HTMLElement | null, held: string): Map<string, DOMRect> {
  const drawn = new Map<string, DOMRect>();
  if (!area) return drawn;
  for (const tab of area.querySelectorAll<HTMLElement>('.tabs > .tab[data-key]')) drawn.set(tab.dataset.key!, tab.getBoundingClientRect());
  const carried = area.querySelector<HTMLElement>('.tab-held');
  if (carried) drawn.set(held, carried.getBoundingClientRect());
  return drawn;
}

/**
 * Once the tabs are in their new order on the page, each is drawn first where it was drawn while the tab was held and
 * slides from there to its place: the held one into the gap it was over, or back to where it was taken from, and the
 * others from where they had moved aside to (none of those move, in the row the held one was put down in). The page has
 * its new order by the next frame (Preact draws a change at the end of the task that made it), which is when this looks.
 */
export function settle(area: HTMLElement | null, drawn: Map<string, DOMRect>): void {
  if (!area || !drawn.size || still() || typeof requestAnimationFrame !== 'function') return;
  requestAnimationFrame(() => {
    for (const tab of area.querySelectorAll<HTMLElement>('.tabs > .tab[data-key]')) {
      const was = drawn.get(tab.dataset.key!);
      if (!was || typeof tab.animate !== 'function') continue;
      const now = tab.getBoundingClientRect();
      const [across, down] = [was.left - now.left, was.top - now.top];
      // One that comes from off its row (carried over a page, or from another group's row) is just there: its row cuts
      // off what is past its edges, so the way back would not be seen, and the row would be taller while it lasted.
      if (Math.abs(across) < 0.5 || Math.abs(down) >= 1) continue;
      tab.animate([{ transform: `translateX(${across}px)` }, { transform: 'none' }], { duration: SETTLE_MS, easing: SLIDE_EASE });
    }
  });
}
