// Where a menu that opens at the caret is put (card 1216; the `/` menu, the pages `[[` offers), as Notion puts one: under
// the line it opens at where it fits there, over the line where it does not, and where it fits on neither side, on the
// side with more room, held to that room and scrolling inside itself. The room is what shows of the window and of
// whatever scrolls the editor, under the bar fixed at the window's top: the page is never scrolled to make room. What
// goes over and under is `offeredAt` (`mentions.ts`), which the composer's and a comment box's lists are put by too.

import { offeredAt } from '../mentions.ts';

/** Between the line and the menu. */
const GAP = 6;

/** The part of the window a menu may lie in: what shows of it under its bar and of what scrolls the editor in `host`. */
function roomOf(host: HTMLElement): { width: number; height: number; top: number } {
  const root = document.documentElement;
  const bar = parseFloat(getComputedStyle(root).getPropertyValue('--bar')) || 0;
  let top = bar;
  let bottom = root.clientHeight;
  for (let at = host.parentElement; at; at = at.parentElement) {
    if (at.scrollHeight <= at.clientHeight || !/auto|scroll/.test(getComputedStyle(at).overflowY)) continue;
    const box = at.getBoundingClientRect();
    top = Math.max(top, box.top);
    bottom = Math.min(bottom, box.bottom);
    break;
  }
  return { width: root.clientWidth, height: bottom, top };
}

/**
 * Puts `box`, a menu placed inside `host` (`position: absolute`), at the line the caret is on (`caret`, its box on the
 * screen): its left at the caret's, under or over the line, and as tall as the room it has there.
 */
export function placeAtCaret(box: HTMLElement, host: HTMLElement, caret: { left: number; top: number; bottom: number }): void {
  // Measured with nothing held but what its style holds it to.
  box.style.maxHeight = '';
  const held = parseFloat(getComputedStyle(box).maxHeight) || Infinity;
  const tall = Math.min(box.scrollHeight + box.offsetHeight - box.clientHeight, held);
  const put = offeredAt({ left: caret.left, above: caret.top - GAP, below: caret.bottom + GAP, first: 'under' }, { width: box.offsetWidth, height: tall }, roomOf(host));
  const within = host.getBoundingClientRect();
  box.style.left = `${put.left - within.left + host.scrollLeft}px`;
  box.style.top = `${put.top - within.top + host.scrollTop}px`;
  box.style.maxHeight = put.most === null ? '' : `${put.most}px`;
}
