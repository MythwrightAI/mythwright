// A row of tools that never wraps: what does not fit drops off its end, in the order the row says
// (`toolsfold.ts`), and "…" offers what dropped. A page's tools (`toolsfolded.tsx`) and the composer's bar
// (`composerfold.tsx`) are both drawn so. The row is measured as it is laid out and again as the room it has
// changes: as long as it overflows, one more drops; given more room, all are tried again and drop as they must, in
// the one frame, so nothing is seen wrapped or cut. "…" opens a menu of what dropped, taken by the keys as the side
// panel's menus are (`menukeys.ts`).

import type { RefObject } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { useMenuKeys } from './menukeys.ts';
import { besideTool, Floating } from './offered.tsx';

/** Whether a row overflows the box it is: as wide as what is in it, which it is laid in. */
export const overflows = (row: HTMLElement): boolean => row.scrollWidth > row.clientWidth + 0.5;

/**
 * How many of the row's things are off it: one more each time it is laid out overflowing (`over`), up to `most`, and
 * none again as the room it is laid in (`room`) changes width, or `again` changes.
 */
export function useFolding(row: RefObject<HTMLElement | null>, room: () => HTMLElement | null, most: number, over: (row: HTMLElement) => boolean = overflows, again: unknown = null): number {
  const [count, setCount] = useState(0);
  const [tried, setTried] = useState(0);
  // As laid out: overflowing, one more drops, until it fits or nothing is left to drop. Measured at once where what
  // folds it changed (one more dropped, the room, `again`); drawn again for anything else (a key typed in the box beside
  // the composer's bar), it is measured once the frame is laid out, which asks for no layout of its own: measured at
  // every drawing, it laid out the page at every key (card 1277).
  const measured = useRef<unknown[] | null>(null);
  useLayoutEffect(() => {
    const at = row.current;
    if (!at || count >= most) return;
    const now = [count, tried, most, again];
    if (measured.current === null || now.some((one, nth) => one !== measured.current![nth])) {
      measured.current = now;
      if (over(at)) setCount(count + 1);
      return;
    }
    const frame = requestAnimationFrame(() => row.current && over(row.current) && setCount((was) => Math.min(was + 1, most)));
    return () => cancelAnimationFrame(frame);
  });
  // As the room changes, the row is measured again (`tried`), and where it grew all are tried again. The room is what
  // the row is laid in, not the row, which is only as wide as what is on it and so does not grow as the room does.
  // Only a room that grew lets all back: one that is as wide as what is in it (a flex item's least width) narrows as
  // things drop, and letting them all back then would never end.
  const anew = () => {
    setCount(0);
    setTried((was) => was + 1);
  };
  useLayoutEffect(() => {
    const at = room();
    if (!at || typeof ResizeObserver === 'undefined') return;
    let width = at.clientWidth;
    const changed = new ResizeObserver(() => {
      if (Math.abs(at.clientWidth - width) < 1) return;
      const grew = at.clientWidth > width;
      width = at.clientWidth;
      if (grew) anew();
      else setTried((was) => was + 1);
    });
    changed.observe(at);
    return () => changed.disconnect();
  }, []);
  const was = useRef(again);
  useLayoutEffect(() => {
    if (was.current === again) return;
    was.current = again;
    anew();
  }, [again]);
  return Math.min(count, most);
}

/** A thing "…" offers: its name in the row (`key`), what it is called and its keys. */
export interface Folded {
  key: string;
  name: string;
  keys?: string;
}

/**
 * "…" at a row's end, and the menu it opens of what is off the row (`offered`), in the row's order; `press` does one.
 * `button` is given "…" itself, for what a press opens beside it (the composer's emoji picker).
 */
export function FoldMenu({ offered, press, label = 'More tools', class: named, button }: { offered: Folded[]; press: (key: string) => void; label?: string; class?: string; button?: RefObject<HTMLButtonElement | null> }) {
  const [open, setOpen] = useState(false);
  const own = useRef<HTMLButtonElement>(null);
  const more = button ?? own;
  const menu = useRef<HTMLDivElement>(null);
  useMenuKeys(menu, open, () => setOpen(false), more);
  // A press anywhere else puts it away, as the kind of line's menu is.
  useEffect(() => {
    if (!open) return;
    const away = (event: Event) => !menu.current?.contains(event.target as Node) && !more.current?.contains(event.target as Node) && setOpen(false);
    window.addEventListener('pointerdown', away);
    return () => window.removeEventListener('pointerdown', away);
  }, [open]);
  // A press on one does not take the caret out of what is being written, which the tool works on.
  const stay = (event: Event) => event.preventDefault();
  return (
    <>
      <button ref={more} type="button" class={`ghost icon tools-more${named ? ` ${named}` : ''}`} aria-label={label} title={label} aria-haspopup="menu" aria-expanded={open} onMouseDown={stay} onClick={() => setOpen(!open)}>
        …
      </button>
      {open && (
        <Floating beside={() => besideTool(more.current)} own={menu} class="format-menu tools-more-menu" role="menu" label={label}>
          {offered.map((one) => (
            <button
              key={one.key}
              type="button"
              role="menuitem"
              class="ghost"
              data-tool={one.key}
              onMouseDown={stay}
              onClick={() => {
                setOpen(false);
                press(one.key);
              }}
            >
              <span class="grow">{one.name}</span>
              {one.keys && <span class="faint">{one.keys}</span>}
            </button>
          ))}
        </Floating>
      )}
    </>
  );
}
