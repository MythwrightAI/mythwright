// The one mark of a row of tabs, or of the rail, that slides to the tab
// chosen next (the owner, 2026-12-01: the underline goes to the tab
// pressed rather than going out under one and coming on under another).
//
// It is one element at the end of the row, placed by its transform alone:
// the row is never drawn again to move it, nothing is laid out again as
// it goes, and it can only ever be in one place. It is told, not looking:
// what the row says is chosen (`aria-selected`, `aria-pressed`) changing,
// tabs coming and going, and any tab or the row changing size (a count
// that came, the window or the text made larger) move it, and nothing on
// a timer does. Whatever chooses the tab, a pointer or the keys, it moves
// the same way. The plain parts are `slidemark.ts`.

import { useLayoutEffect, useRef } from 'preact/hooks';
import { SLIDE_EASE, SLIDE_MS, inRow, markAt, slides } from '../slidemark.ts';
import type { Axis } from '../slidemark.ts';

const stillAsked = (): boolean => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/**
 * The mark of the row it is drawn in, last in it: under the tab `chosen` finds there across (`x`), beside it down
 * (`y`). The row is what it is placed in (`position: relative`, `slidemark.css`).
 */
export function SlideMark({ axis = 'x', chosen = '[aria-selected="true"]' }: { axis?: Axis; chosen?: string }) {
  const mark = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const at = mark.current;
    const row = at?.parentElement;
    if (!at || !row) return;
    return follow(row, at, axis, chosen);
  }, [axis, chosen]);
  return <span class={`slide-mark slide-mark-${axis}`} aria-hidden="true" ref={mark} />;
}

/** Keeps `mark` at the tab of `row` that `chosen` finds, until what this answers is called. */
function follow(row: HTMLElement, mark: HTMLElement, axis: Axis, chosen: string): () => void {
  let under: Element | null = null;
  let moving: Animation | null = null;
  const place = () => {
    const tab = row.querySelector(chosen);
    if (!tab) {
      moving?.cancel();
      moving = null;
      under = null;
      mark.style.display = '';
      return;
    }
    const box = tab.getBoundingClientRect();
    const frame = row.getBoundingClientRect();
    const drawn = box.width > 0 && box.height > 0;
    const to = markAt(axis, inRow(box, { left: frame.left, top: frame.top, width: frame.width, height: frame.height, clientLeft: row.clientLeft, clientTop: row.clientTop, scrollLeft: row.scrollLeft, scrollTop: row.scrollTop }), window.devicePixelRatio || 1);
    const shown = mark.style.display === 'block';
    const other = tab !== under;
    under = drawn ? tab : null;
    if (shown && !other && to === mark.style.transform) return;
    const slide = slides({ was: shown, other, drawn, moving: moving !== null, still: stillAsked() }) && typeof mark.animate === 'function';
    // Where it is drawn now, part of the way along where it is sliding: the next slide goes on from there.
    const from = moving ? getComputedStyle(mark).transform : mark.style.transform;
    moving?.cancel();
    moving = null;
    mark.style.transform = to;
    mark.style.display = drawn ? 'block' : '';
    if (!slide || from === to) return;
    const going = mark.animate([{ transform: from }, { transform: to }], { duration: SLIDE_MS, easing: SLIDE_EASE });
    moving = going;
    going.onfinish = () => {
      if (moving === going) moving = null;
    };
  };
  const sizes = new ResizeObserver(() => place());
  const watched = new WeakSet<Element>();
  const watch = () => {
    for (const one of [row, ...row.children]) {
      if (one === mark || watched.has(one)) continue;
      watched.add(one);
      sizes.observe(one);
    }
  };
  watch();
  const changes = new MutationObserver((records) => {
    for (const record of records) {
      // A tab taken away is no longer followed: the row may live long, with many tabs come and gone.
      for (const gone of record.target === row ? record.removedNodes : []) if (gone instanceof Element && watched.delete(gone)) sizes.unobserve(gone);
    }
    if (records.some((record) => record.target === row && record.type === 'childList')) watch();
    place();
  });
  changes.observe(row, { subtree: true, childList: true, attributes: true, attributeFilter: ['aria-selected', 'aria-pressed'] });
  place();
  return () => {
    sizes.disconnect();
    changes.disconnect();
    moving?.cancel();
  };
}
