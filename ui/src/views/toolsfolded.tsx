// A page's editing tools on one row (the owner: they never wrap): what does not fit goes under "…" at the row's end,
// in the order things drop (`toolsfold.ts`), Comment last. Measured and folded as every such row is (`foldrow.tsx`);
// "…" offers the kind of line's menu as each kind.

import type { ComponentChildren } from 'preact';
import { useRef } from 'preact/hooks';
import type { Tool } from '../format.ts';
import { droppable, droppedOf, moreOf } from '../toolsfold.ts';
import { FoldMenu, useFolding } from './foldrow.tsx';
import { Formatting, toolSaid } from './formatting.tsx';

/** The row's things in its own order, as `toolsfold.ts` names them. */
const ORDER = ['bold', 'italic', 'underline', 'strike', 'lines', 'numbers', 'bullets', 'todo', 'quote', 'code', 'block', 'comment'];
/** The kinds the kind of line's menu offers, said one by one under "…". */
const KINDS = ['text', 'h1', 'h2', 'h3'];

/** The tools `offers` (and Comment, `comment`, where it is offered), on one row with "…" for what does not fit. */
export function FoldedTools({ offers, apply, comment, commentMark }: { offers: Tool[]; apply: (tool: Tool) => void; comment?: () => void; commentMark: ComponentChildren }) {
  const has = ORDER.filter((one) => (one === 'comment' ? comment !== undefined : one === 'lines' ? KINDS.some((kind) => offers.includes(kind as Tool)) : offers.includes(one as Tool)));
  const row = useRef<HTMLDivElement>(null);
  const count = useFolding(row, () => row.current?.parentElement ?? row.current, droppable(has));
  const dropped = droppedOf(count, has);
  const offered = moreOf(dropped, ORDER, KINDS.filter((kind) => offers.includes(kind as Tool))).map((one) => ({
    key: one,
    ...(one === 'comment' ? { name: 'Comment', keys: 'Ctrl+Alt+M' } : toolSaid(one as Tool)),
  }));
  const press = (one: string) => (one === 'comment' ? comment?.() : apply(one as Tool));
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
      {dropped.length > 0 && <FoldMenu offered={offered} press={press} />}
    </div>
  );
}
