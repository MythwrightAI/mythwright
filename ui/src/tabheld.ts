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

/**
 * Draws a tab let go going from where it was held (`held`, `.tab-held`) to its place, and says when it is there. Only
 * this picture of it moves, and it takes no pointer: the tabs themselves are in their places at once, so a press is on
 * the tab that is there, and nothing slides under the pointer. Slid there themselves, a press straight after a drop
 * came down on the cross of a tab on its way past, and took up nothing. The page has its new order by the next frame
 * (Preact draws a change at the end of the task that made it), which is when this looks. Answers what stops it.
 */
export function settle(area: HTMLElement | null, held: HTMLElement | null, key: string, there: () => void): () => void {
  let going: Animation | null = null;
  const frame = requestAnimationFrame(() => {
    const place = area?.querySelector<HTMLElement>(`.tabs > .tab[data-key="${CSS.escape(key)}"]`)?.getBoundingClientRect();
    if (!held || !place || typeof held.animate !== 'function') return there();
    going = held.animate([{ transform: `translate(${place.left}px, ${place.top}px)`, width: `${place.width}px` }], { duration: SETTLE_MS, easing: SLIDE_EASE, fill: 'forwards' });
    going.onfinish = there;
  });
  return () => {
    cancelAnimationFrame(frame);
    if (going) going.onfinish = null;
    going?.cancel();
  };
}
