// A thread of comments drawn folded where it is long (`threadfold.ts`):
// its first comment, how many more as a line that unfolds it, and its
// newest and any naming whoever reads; unfolded, all of it and a line to
// fold it again. A long comment is its first lines and Show more. Each is
// turned for whoever turned it (`threadfoldkept.ts`), by a press or by the
// command `comment.fold` on the thread that has the keyboard. Drawn in a
// card of a page's margin and in the panel beside a document
// (`ThreadCard`), and, through `Clamped` and `ChainFold`, in a topic's
// Comments (`replies.tsx`).

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Comment } from '../journey.ts';
import { handleOf } from '../mentions.ts';
import { me } from '../store.ts';
import { folds, isLong, moreSaid, shownOf, startsFolded, startsShort, threadKey, wordsKey } from '../threadfold.ts';
import { isFolded, sawOpen, turnFold } from '../threadfoldkept.ts';
import { classes } from '../util.ts';
import { CommentLine } from './comments.tsx';

/**
 * A press on what folds is for the fold alone: a card in a page's margin is not made the one written in by it, which
 * would place the cards again under the pointer before the press is done.
 */
const stay = (event: MouseEvent) => event.stopPropagation();

/** The word whoever is signed in is named by, as `@` and it. */
export function myHandle(): string | null {
  const name = me.value?.account?.name;
  return name ? handleOf(name) : null;
}

/**
 * Words that may be long: where `fold` is given and they are folded, their
 * first lines, and Show more where more is cut off; unfolded, Show less.
 */
export function Clamped({ fold, class: called, children }: { fold: { key: string; usual: boolean } | null; class: string; children: ComponentChildren }) {
  const short = fold !== null && isFolded(fold.key, fold.usual);
  const box = useRef<HTMLDivElement>(null);
  // Whether anything is cut off: words that fit in their first lines are drawn whole, with nothing to show more of.
  const [cut, setCut] = useState(true);
  useLayoutEffect(() => {
    const words = box.current;
    if (!words || !short) return;
    const now = words.scrollHeight > words.clientHeight + 1;
    if (now !== cut) setCut(now);
  });
  return (
    <>
      <div ref={box} class={classes(called, short && 'clamped', short && cut && 'cut')}>
        {children}
      </div>
      {fold && (!short || cut) && (
        <button type="button" class="ghost link comment-more-words" aria-expanded={!short} onMouseDown={stay} onClick={() => turnFold(fold.key, fold.usual)}>
          {short ? 'Show more' : 'Show less'}
        </button>
      )}
    </>
  );
}

/** How a long comment folds: nothing where it is not long. */
export function wordsFold(record: string, seq: number, words: string, handle: string | null): { key: string; usual: boolean } | null {
  return isLong(words) ? { key: wordsKey(record, seq), usual: startsShort(words, handle) } : null;
}

/** A thread's comments, folded where it is long. */
/** `coming`: those on their way to it, drawn after the rest, faint, and folded with none (`comingOf`). */
export function FoldedComments({ list, record, coming = [] }: { list: Comment[]; record: string; coming?: Comment[] }) {
  const handle = myHandle();
  const folding = list.map((one) => ({ seq: one.line.seq, words: one.said.words, one }));
  const key = threadKey(record, list[0]!.line.seq);
  const usual = startsFolded(folding);
  const offers = folds(folding, handle);
  const folded = offers && isFolded(key, usual);
  useLayoutEffect(() => {
    if (!folded) sawOpen(key);
  }, [key, folded]);
  return (
    <div class="thread-folded" data-fold-key={offers ? key : undefined} data-fold-usual={String(usual)} data-folded={String(folded)}>
      <ol class="comment-list">
        {shownOf(folding, folded, handle).map((shown) =>
          'more' in shown ? (
            <li key={`more:${shown.more}`} class="comment-folded">
              <button type="button" class="ghost thread-more" aria-expanded="false" onMouseDown={stay} onClick={() => turnFold(key, usual)}>
                {moreSaid(shown.more)}
              </button>
            </li>
          ) : (
            <CommentLine
              key={shown.comment.seq}
              comment={shown.comment.one}
              record={record}
              words={(drawn) => (
                <Clamped class="comment-words" fold={wordsFold(record, shown.comment.seq, shown.comment.words, handle)}>
                  {drawn}
                </Clamped>
              )}
            />
          ),
        )}
        {coming.map((one) => (
          <CommentLine key={one.line.seq} comment={one} />
        ))}
      </ol>
      {offers && !folded && (
        <button type="button" class="ghost thread-fold" aria-expanded="true" onMouseDown={stay} onClick={() => turnFold(key, usual)}>
          Fold
        </button>
      )}
    </div>
  );
}

/** What a chain of a topic's Comments begun on words folds to: its first reply, how many more, and those kept in sight. */
export function ChainFold({ more, onUnfold }: { more: number; onUnfold: () => void }) {
  return (
    <li class="topic-reply-folded">
      <button type="button" class="ghost thread-more" aria-expanded="false" onClick={onUnfold}>
        {moreSaid(more)}
      </button>
    </li>
  );
}
