// A page's editing tools on one row (the owner: they never wrap): what does not fit goes under "…" at the row's end,
// in the order things drop (`toolsfold.ts`), Comment last. The row is measured as it is laid out and again as the room
// it has changes: as long as it overflows, one more drops; given more room, all are tried again and drop as they must,
// in the one frame, so nothing is seen wrapped or cut. "…" opens a menu of what dropped, the kind of line's menu as
// each kind, taken by the keys as the side panel's menus are (`menukeys.ts`).

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Tool } from '../format.ts';
import { droppedOf, moreOf } from '../toolsfold.ts';
import { Formatting, toolSaid } from './formatting.tsx';
import { useMenuKeys } from './menukeys.ts';
import { besideTool, Floating } from './offered.tsx';

/** The row's things in its own order, as `toolsfold.ts` names them. */
const ORDER = ['bold', 'italic', 'underline', 'strike', 'lines', 'numbers', 'bullets', 'todo', 'quote', 'code', 'block', 'comment'];
/** The kinds the kind of line's menu offers, said one by one under "…". */
const KINDS = ['text', 'h1', 'h2', 'h3'];

/** The tools `offers` (and Comment, `comment`, where it is offered), on one row with "…" for what does not fit. */
export function FoldedTools({ offers, apply, comment, commentMark }: { offers: Tool[]; apply: (tool: Tool) => void; comment?: () => void; commentMark: ComponentChildren }) {
  const has = ORDER.filter((one) => (one === 'comment' ? comment !== undefined : one === 'lines' ? KINDS.some((kind) => offers.includes(kind as Tool)) : offers.includes(one as Tool)));
  const [count, setCount] = useState(0);
  const [open, setOpen] = useState(false);
  const row = useRef<HTMLDivElement>(null);
  const more = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  const dropped = droppedOf(count, has);
  // As laid out: overflowing, one more drops, until it fits or nothing is left to drop.
  useLayoutEffect(() => {
    const at = row.current;
    if (at && at.scrollWidth > at.clientWidth + 0.5 && count < has.length) setCount(count + 1);
  });
  // As the room changes, all are tried again. The room is what the row is laid in: the row itself is only as wide as
  // what is on it (its line under it no wider), so it does not grow as the room does. Tried again even where nothing had
  // dropped (`tried`), since a narrower room may now take something off.
  const [, setTried] = useState(0);
  useLayoutEffect(() => {
    const room = row.current?.parentElement ?? row.current;
    if (!room || typeof ResizeObserver === 'undefined') return;
    let width = room.clientWidth;
    const changed = new ResizeObserver(() => {
      if (Math.abs(room.clientWidth - width) < 1) return;
      width = room.clientWidth;
      setCount(0);
      setTried((was) => was + 1);
    });
    changed.observe(room);
    return () => changed.disconnect();
  }, []);
  useMenuKeys(menu, open, () => setOpen(false), more);
  // A press anywhere else puts it away, as the kind of line's menu is.
  useEffect(() => {
    if (!open) return;
    const away = (event: Event) => !menu.current?.contains(event.target as Node) && !more.current?.contains(event.target as Node) && setOpen(false);
    window.addEventListener('pointerdown', away);
    return () => window.removeEventListener('pointerdown', away);
  }, [open]);
  const offered = moreOf(dropped, ORDER, KINDS.filter((kind) => offers.includes(kind as Tool)));
  const press = (one: string) => {
    setOpen(false);
    if (one === 'comment') comment?.();
    else apply(one as Tool);
  };
  return (
    <div ref={row} class="tools-folded" data-dropped={dropped.length}>
      <Formatting apply={apply} offers={offers} hide={dropped} />
      {comment && !dropped.includes('comment') && (
        <>
          <span class="format-rule" aria-hidden="true" />
          <button type="button" class="ghost topic-comment-tool" title="Comment on the words chosen (Ctrl+Alt+M), or on the page" onMouseDown={(event) => event.preventDefault()} onClick={comment}>
            {commentMark}
            Comment
          </button>
        </>
      )}
      {dropped.length > 0 && (
        <button ref={more} type="button" class="ghost icon tools-more" aria-label="More tools" title="More tools" aria-haspopup="menu" aria-expanded={open} onMouseDown={(event) => event.preventDefault()} onClick={() => setOpen(!open)}>
          …
        </button>
      )}
      {open && dropped.length > 0 && (
        <Floating beside={() => besideTool(more.current)} own={menu} class="format-menu tools-more-menu" role="menu" label="More tools">
          {offered.map((one) => {
            const said = one === 'comment' ? { name: 'Comment', keys: 'Ctrl+Alt+M' } : toolSaid(one as Tool);
            return (
              <button key={one} type="button" role="menuitem" class="ghost" data-tool={one} onMouseDown={(event) => event.preventDefault()} onClick={() => press(one)}>
                <span class="grow">{said.name}</span>
                {said.keys && <span class="faint">{said.keys}</span>}
              </button>
            );
          })}
        </Floating>
      )}
    </div>
  );
}
