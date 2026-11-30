// The bar over words chosen in a topic's article while it is read, for
// whoever may change it: the same bar the block editor shows
// (`write/barbuilt.ts`), so that formatting is one step. Anything pressed
// on it opens the document to be written with those words chosen and that
// done to them (`chosen` of `Editing`, taken up by `DocField` through the
// editor's `choose` and `act`), the words found again in the editor by what
// they say and what is either side of them, as a comment's are
// (`anchors.ts`).
//
// Words across more than one block are not offered it: what they are
// would not be found again as one stretch.

import { useEffect, useRef } from 'preact/hooks';
import type { RefObject } from 'preact';
import { BESIDE } from '../anchors.ts';
import type { Anchor } from '../anchors.ts';
import { inkOf } from '../inks.ts';
import { makeBar, placeBar } from '../write/barbuilt.ts';
import type { Act, Shown } from '../write/barbuilt.ts';

/** What a block of words is, as `Prose` draws it: a paragraph, a heading, a quotation, an item's words, a cell. */
const BLOCK = '.prose-text, .prose-heading, .prose-quote, .prose-item > span:last-child, td, th';

const elementOf = (node: Node): Element | null => (node.nodeType === Node.ELEMENT_NODE ? (node as Element) : node.parentElement);

/** The words a range chooses in `host`, as an anchor, where they are words within one block of it. */
export function anchorOfRange(host: Element, range: Range): Anchor | null {
  const start = elementOf(range.startContainer)?.closest(BLOCK);
  const end = elementOf(range.endContainer)?.closest(BLOCK);
  if (!start || start !== end || !host.contains(start)) return null;
  const before = document.createRange();
  before.setStart(start, 0);
  before.setEnd(range.startContainer, range.startOffset);
  const text = start.textContent ?? '';
  let from = before.toString().length;
  let to = from + range.toString().length;
  while (from < to && /\s/.test(text[from]!)) from++;
  while (to > from && /\s/.test(text[to - 1]!)) to--;
  const quote = text.slice(from, to);
  if (!quote.trim()) return null;
  const anchor: Anchor = { quote };
  const said = text.slice(Math.max(0, from - BESIDE), from);
  const after = text.slice(to, to + BESIDE);
  if (said) anchor.before = said;
  if (after) anchor.after = after;
  return anchor;
}

/** What the words a range chooses are, as the bar shows it: what all of them are inside. */
function shownOfRange(range: Range): Shown {
  const round = elementOf(range.commonAncestorContainer);
  const inside = (selector: string) => round?.closest(selector) !== null && round?.closest(selector) !== undefined;
  return {
    pressed: { bold: inside('strong, b'), italic: inside('em, i'), underline: inside('u'), strike: inside('s, del'), code: inside('code'), link: inside('a') },
    color: inkOf(round?.closest('.ink[data-color]')?.getAttribute('data-color')),
    bg: inkOf(round?.closest('.ink-ground[data-bg]')?.getAttribute('data-bg')),
    line: null,
    comment: false,
  };
}

/**
 * Draws the bar over words chosen in what `host` holds while `on` is
 * given, which is told the words and what was pressed.
 */
export function useReadBar(host: RefObject<HTMLElement | null>, on: ((anchor: Anchor, act: Act) => void) | null, drawn: unknown): void {
  const live = on !== null;
  const latest = useRef(on);
  latest.current = on;
  useEffect(() => {
    const at = host.current;
    if (!at || !live) return;
    let held = false;
    const chosenRange = (): Range | null => {
      const selection = document.getSelection();
      if (!selection || selection.isCollapsed || selection.rangeCount === 0) return null;
      const range = selection.getRangeAt(0);
      return at.contains(range.commonAncestorContainer) && !bar.el.contains(range.commonAncestorContainer) ? range : null;
    };
    const bar = makeBar(
      (act) => {
        const range = chosenRange();
        const anchor = range && anchorOfRange(at, range);
        bar.hide();
        if (!anchor) return;
        document.getSelection()?.removeAllRanges();
        latest.current?.(anchor, act);
      },
      () => {},
      () => {},
    );
    // On the page's body, fixed to the window: no part of the words read, and cut off by nothing that scrolls.
    document.body.append(bar.el);
    let frame = 0;
    const draw = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const range = held ? null : chosenRange();
        if (!range || !anchorOfRange(at, range)) return bar.hide();
        bar.show(shownOfRange(range));
        const rects = [...range.getClientRects()].filter((one) => one.width > 0 && one.height > 0);
        const first = rects[0] ?? range.getBoundingClientRect();
        const last = rects.at(-1) ?? first;
        placeBar(bar.el, at, { top: first.top, bottom: last.bottom, left: first.left, right: last.right });
      });
    };
    const down = (event: PointerEvent) => {
      if (bar.el.contains(event.target as Node | null)) return;
      held = true;
      bar.hide();
    };
    const up = () => {
      if (!held) return;
      held = false;
      draw();
    };
    // Escape puts the bar away, its menu first; the words stay chosen.
    const escape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || !bar.isShown()) return;
      event.preventDefault();
      event.stopPropagation();
      if (!bar.putAway()) bar.hide();
    };
    at.addEventListener('pointerdown', down);
    window.addEventListener('pointerup', up);
    document.addEventListener('selectionchange', draw);
    window.addEventListener('keydown', escape, true);
    // Fixed to the window: placed again as whatever is round the words scrolls.
    const scrolled = () => bar.isShown() && draw();
    window.addEventListener('scroll', scrolled, true);
    return () => {
      cancelAnimationFrame(frame);
      at.removeEventListener('pointerdown', down);
      window.removeEventListener('pointerup', up);
      document.removeEventListener('selectionchange', draw);
      window.removeEventListener('keydown', escape, true);
      window.removeEventListener('scroll', scrolled, true);
      bar.el.remove();
    };
  }, [live, drawn]);
}
