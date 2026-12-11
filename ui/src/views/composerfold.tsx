// The composer's bar on one line at any width (card 1071; the owner, of a phone's width: "make sure we make the
// composer bar responsive"): attaching, bold, the link, the bulleted list and Send always on it, and the rest dropping
// off as the room narrows into "…", which offers them in the bar's own order (`toolsfold.ts`), by the keys as by a
// press. Measured as every such row is (`foldrow.tsx`), by the bar's own parts: their tips, drawn over them, are no
// part of how wide it is.

import type { RefObject } from 'preact';
import { useRef, useState } from 'preact/hooks';
import type { Tool } from '../format.ts';
import { COMPOSER_DROPS, COMPOSER_ORDER, DISCUSS, droppable, droppedOf, moreOf } from '../toolsfold.ts';
import { FoldMenu, useFolding } from './foldrow.tsx';
import { EmojiPicker } from './emojipicker.tsx';
import { runTool, toolSaid } from './formatting.tsx';

/** The kinds the kind of line's menu offers in the composer, said one by one under "…". */
const KINDS = ['text', 'h1', 'h2', 'h3'];

/** Whether the bar's parts, laid on its one line, take more than the bar has: the tools inside its formatting row counted one by one, a row drawn as its parts (`display: contents`) having no box of its own. */
export function spills(bar: HTMLElement): boolean {
  let left = Infinity;
  let right = -Infinity;
  for (const part of bar.querySelectorAll<HTMLElement>(':scope > *, :scope > .format > *')) {
    const box = part.getBoundingClientRect();
    if (box.width === 0) continue;
    left = Math.min(left, box.left);
    right = Math.max(right, box.right);
  }
  return right - left > bar.clientWidth + 0.5;
}

/**
 * What is off the composer's bar `bar`, laid in `room`: widening (`widen`) among them where the bar has it, and Ask them
 * to discuss said short (`DISCUSS`) where the bar has it (`discuss`). `again` folds anew as it changes, and so does
 * Ask them to discuss coming or going.
 */
export function useComposerFold(bar: RefObject<HTMLElement | null>, room: RefObject<HTMLElement | null>, widen: boolean, again: unknown, discuss = false): string[] {
  const has = [...COMPOSER_ORDER.filter((one) => one !== 'widen' || widen), ...(discuss ? [DISCUSS] : [])];
  const count = useFolding(bar, () => room.current, droppable(has, COMPOSER_DROPS), spills, `${String(again)} ${discuss}`);
  return droppedOf(count, has, COMPOSER_DROPS);
}

/**
 * "…" on the composer's bar, offering what is off it (`dropped`): a tool used on the box `area`, the emoji picker, opened
 * beside "…" as it is beside its own button and putting what is chosen in with `onEmoji`, and moving the box into the
 * panel and back (`onWide`).
 */
export function ComposerMore({ dropped, area, wide, onWide, onEmoji }: { dropped: string[]; area: RefObject<HTMLTextAreaElement | null>; wide?: boolean; onWide?: () => void; onEmoji?: (emoji: string) => void }) {
  const more = useRef<HTMLButtonElement>(null);
  const [picking, setPicking] = useState(false);
  if (dropped.length === 0) return null;
  const offered = moreOf(dropped, COMPOSER_ORDER, KINDS).map((one) => ({
    key: one,
    ...(one === 'widen' ? { name: wide ? 'Write under the channel again' : 'Write in the panel' } : one === 'emoji' ? { name: 'Emoji' } : toolSaid(one as Tool)),
  }));
  const press = (one: string) => {
    if (one === 'widen') return onWide?.();
    if (one === 'emoji') return setPicking(true);
    if (area.current) runTool(area.current, one as Tool);
  };
  return (
    <>
      <FoldMenu offered={offered} press={press} class="composer-more" button={more} />
      {picking && (
        <EmojiPicker
          opener={more}
          label="Emoji"
          onChoose={(emoji) => {
            setPicking(false);
            onEmoji?.(emoji);
          }}
          onClose={() => setPicking(false)}
        />
      )}
    </>
  );
}
