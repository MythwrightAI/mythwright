// A drawer's tabs, and a Tools panel's, give way to one another softly (card 871, the owner: "fade in and out very
// softly and subtly"): what the tab chosen shows fades in while a still copy of what showed before (`still.ts`) fades
// out over it, opacity alone, `PANE_FADE` long. Neither moves anything: the content is laid out at once as it always
// was (its height never jumps, card 815), and the copy lies over it, fixed, cut to where the old content was seen.
//
// It is a tab pressed (a click, or a key on a tab) that fades: what is drawn for any other reason, a drawer opening or
// given back to its tab at rest (card 856) and a drawer handed other contents among them, simply is there. Where less
// movement is asked for, nothing fades. What a tab row shows is what follows the row (`.view-tabs`, the Tools panel's
// `.context-tabs`) in its parent: every tab component of a drawer and a Tools panel lays out so.

import { goesOut, stillOf } from './still.ts';
import { still as lessMotion } from './tabheld.ts';

/** How long one tab's content takes to give way to another's, in milliseconds: the style sheet's `pane-leaving` too. */
export const PANE_FADE = 140;
/** What the copy of what showed before is called, which the style sheet fades out. */
export const PANE_LEAVING = 'pane-leaving';
/** Where tabs fade: the drawer and the Tools panels beside a channel and a table. */
const PANELS = '.main > .drawer, aside.context, .table-tools';
/** A row of tabs, which what it shows follows. */
const ROWS = '.view-tabs, .context-tabs';
/** The keys that may choose another tab. */
const KEYS = ['Enter', ' ', 'ArrowLeft', 'ArrowRight', 'Home', 'End'];
/** How long after a press what it chose may still be drawn, and fade, in milliseconds. */
const CHOOSING = 400;
/** Past this many elements, what showed before is not copied (it then leaves at once) and only what comes fades in. */
const MOST = 3000;

/** What a tab list's tabs show: the elements after its row, drawn. */
export function contentOf(list: Element): HTMLElement[] {
  const parts: HTMLElement[] = [];
  for (let at = (list.closest(ROWS) ?? list).nextElementSibling; at; at = at.nextElementSibling) {
    if (at instanceof HTMLElement && !at.hidden && at.getClientRects().length > 0) parts.push(at);
  }
  return parts;
}

/** Where `part` is seen: its box, cut by every box above it that cuts what it holds. */
function seenOf(part: HTMLElement, within: Element): { left: number; top: number; right: number; bottom: number } {
  const box = part.getBoundingClientRect();
  let { left, top, right, bottom } = box;
  for (let at = part.parentElement; at && at !== document.body; at = at.parentElement) {
    if (getComputedStyle(at).overflow !== 'visible') {
      const cut = at.getBoundingClientRect();
      [left, top, right, bottom] = [Math.max(left, cut.left), Math.max(top, cut.top), Math.min(right, cut.right), Math.min(bottom, cut.bottom)];
    }
    if (at === within) break;
  }
  return { left, top, right, bottom };
}

/** A still copy of `parts` where they are seen, for the body; nothing where there is nothing to see or too much to copy. */
function copied(parts: HTMLElement[], within: Element): HTMLElement | null {
  if (parts.length === 0 || parts.reduce((all, part) => all + part.getElementsByTagName('*').length, 0) > MOST) return null;
  const seen = parts.map((part) => seenOf(part, within));
  const left = Math.min(...seen.map((one) => one.left));
  const top = Math.min(...seen.map((one) => one.top));
  const right = Math.max(...seen.map((one) => one.right));
  const bottom = Math.max(...seen.map((one) => one.bottom));
  if (right <= left || bottom <= top) return null;
  const [first, ...more] = parts;
  const copy = stillOf(first!, { called: PANE_LEAVING, whole: true, more, placed: { left, top } });
  Object.assign(copy.style, { left: `${left}px`, top: `${top}px`, width: `${right - left}px`, height: `${bottom - top}px` });
  return copy;
}

/** A tab pressed, until what it chose is drawn or nothing came of it: its list, and the copy of what showed before. */
let pressed: { list: Element; copy: HTMLElement | null } | null = null;

/** Notes a tab of a drawer or a Tools panel pressed, before anything of it is drawn, with a copy of what shows now. */
function onPress(event: Event): void {
  if (lessMotion() || !(event.target instanceof Element)) return;
  if (event instanceof KeyboardEvent && !KEYS.includes(event.key)) return;
  const tab = event.target.closest('[role="tab"]');
  const list = tab?.closest('[role="tablist"]');
  const within = list?.closest(PANELS);
  if (!tab || !list || !within) return;
  if (event.type === 'click' && tab.getAttribute('aria-selected') === 'true') return;
  const mine = { list, copy: copied(contentOf(list), within) };
  pressed = mine;
  // What the press chooses is drawn within a frame or two (some panes are read before they are drawn), or it chose
  // nothing; a tab chosen afterwards by anything else is simply there.
  setTimeout(() => {
    if (pressed === mine) pressed = null;
  }, CHOOSING);
}

/** A tab chosen by the press noted: what it shows fades in, and the copy of what showed before fades out over it. */
function onChosen(changes: MutationRecord[]): void {
  const was = pressed;
  if (!was) return;
  const chosen = changes.some((one) => one.target instanceof Element && one.target.getAttribute('aria-selected') === 'true' && one.target.closest('[role="tablist"]') === was.list);
  if (!chosen) return;
  pressed = null;
  for (const part of contentOf(was.list)) part.animate([{ opacity: 0 }, { opacity: 1 }], { duration: PANE_FADE, easing: 'ease-out' });
  if (was.copy) {
    document.body.append(was.copy);
    goesOut(was.copy);
  }
}

if (typeof document !== 'undefined' && typeof MutationObserver !== 'undefined') {
  document.addEventListener('click', onPress, true);
  document.addEventListener('keydown', onPress, true);
  new MutationObserver(onChosen).observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ['aria-selected'] });
}
