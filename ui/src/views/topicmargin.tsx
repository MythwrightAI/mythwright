// The comments on a topic's article's words in the page's right margin, as
// Google Docs has them: a card beside each stretch of words commented on,
// at the height of its words, so that it follows them as the page scrolls
// and as the text above changes. Where two would overlap, the later stands
// under the earlier (`stacked` in `anchored.ts`). The article's boxes at
// its right (`boxes.css`) are never stood over: a card that would meet one
// stands under it. Only the card being
// written in has a box to answer in; a press on another, or on its mark,
// makes it that one. Escape, or a press anywhere but a card or a mark,
// puts that one back among the others.
//
// The layer is a child of the article (`.topic-article`), which is what
// places it, and it measures where it is: where the right of the article
// has no room for a card beside the text (a phone, a narrow page), or the
// page's drawer lies over it, there are no cards there, and a card opens in
// the drawer's Comments instead (`topicwords.tsx`).

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { CARD, keyOf, STACK_GAP, stacked } from '../anchored.ts';
import type { OnWords, Thread } from '../anchored.ts';
import { classes } from '../util.ts';
import { ThreadCard } from './anchored.tsx';
import { ELSEWHERE, elsewhere } from './pagewords.tsx';

/** The card being written in: its comments, and where its words are in the layer where they are not marked yet (a comment begun). */
export interface Active {
  thread: Thread;
  top: number | null;
}

/** What the margin is handed by the page (`useTopicWords`). */
export interface MarginOf {
  record: string;
  marked: OnWords[];
  active: Active | null;
  setActive: (active: Active | null) => void;
  /** How many times a card was asked for, which puts the cursor in its box. */
  asked: number;
  /** Told whether there is room for cards beside the text, as it changes. */
  setRoom: (room: boolean) => void;
  /** The layer, where there is one: where a comment begun is placed from. */
  layer: { current: HTMLElement | null };
}

/** A stretch of words commented on, as the editor marks it: the comments it stands for (`data-comments`). */
interface Stretch {
  key: string;
  seqs: number[];
}

/** `covered`: whether the page's drawer is open, which lies over its right: there is no room beside the text then. */
export function TopicMargin({ of, covered }: { of: MarginOf; covered: boolean }) {
  const layer = useRef<HTMLDivElement>(null);
  const [stretches, setStretches] = useState<Stretch[]>([]);
  const [room, setRoomHere] = useState<{ left: number; width: number } | null>(null);
  const latest = useRef(of);
  latest.current = of;
  // Read by what lays the cards out whenever it is asked, the drawer opened or put away since included.
  const coveredNow = useRef(covered);
  coveredNow.current = covered;

  // Where the cards stand: measured from the words' marks and the boxes, and set on each card as it is.
  const lay = () => {
    const here = layer.current;
    const article = here?.parentElement;
    const main = article?.querySelector('.topic-article-main');
    if (!here || !article || !main) return;
    const box = here.getBoundingClientRect();
    const text = main.getBoundingClientRect();
    const scroller = here.closest('.topic-page')?.getBoundingClientRect();
    const right = Math.min(box.right, scroller?.right ?? box.right, window.innerWidth) - CARD.edge;
    const left = text.right - box.left + CARD.gap;
    const width = Math.min(CARD.most, right - box.left - left);
    const fits = width >= CARD.least && !coveredNow.current ? { left, width } : null;
    setRoomHere((was) => (was?.left === fits?.left && was?.width === fits?.width ? was : fits));
    latest.current.setRoom(fits !== null);
    if (!fits) {
      article.style.minHeight = '';
      return;
    }
    const editors = [...main.querySelectorAll('.ProseMirror')];
    const tops = new Map<string, number>();
    for (const mark of editors.flatMap((editor) => [...editor.querySelectorAll<HTMLElement>('.commented[data-comments]')])) {
      const key = mark.dataset.comments!;
      const top = mark.getBoundingClientRect().top - box.top;
      tops.set(key, Math.min(tops.get(key) ?? top, top));
    }
    // And what was said on words of the page that are not written in an editor (its References, a table drawn).
    for (const [key, range] of elsewhere) {
      const rect = range.getBoundingClientRect();
      if (rect.height > 0) tops.set(key, rect.top - box.top);
    }
    const found = [...tops.keys()];
    setStretches((was) => (was.map((one) => one.key).join('|') === found.join('|') ? was : found.map((key) => ({ key, seqs: key.split(' ').map(Number) }))));
    // Clear of the boxes beside the text where a card would meet them across.
    const boxes = [...article.querySelectorAll(':scope > .topic-article-boxes > *')]
      .map((one) => one.getBoundingClientRect())
      .filter((one) => one.right > box.left + fits.left && one.left < box.left + fits.left + fits.width)
      .map((one) => ({ top: one.top - box.top, bottom: one.bottom - box.top }));
    const cards = [...here.querySelectorAll<HTMLElement>(':scope > .topic-margin-card')];
    // A card growing (a comment being written) moves those under it.
    for (const card of cards) sizes.current?.observe(card);
    const wants = cards.map((card) => (card.dataset.key === 'begun' ? (latest.current.active?.top ?? 0) : (tops.get(card.dataset.key!) ?? 0)));
    const order = cards.map((_, at) => at).sort((one, other) => wants[one]! - wants[other]!);
    const placed = stacked(
      order.map((at) => wants[at]!),
      order.map((at) => cards[at]!.offsetHeight),
      boxes,
    );
    order.forEach((at, nth) => {
      const card = cards[at]!;
      card.style.top = `${Math.round(placed[nth]!)}px`;
      card.style.visibility = 'visible';
    });
    // The article as tall as its lowest card at least, so that a card beside a short one is not cut off at its foot.
    const lowest = Math.max(0, ...order.map((at, nth) => placed[nth]! + cards[at]!.offsetHeight));
    const tall = lowest > 0 ? `${Math.ceil(lowest + STACK_GAP)}px` : '';
    if (article.style.minHeight !== tall) article.style.minHeight = tall;
  };
  const frame = useRef(0);
  const sizes = useRef<ResizeObserver | null>(null);
  const soon = () => {
    cancelAnimationFrame(frame.current);
    frame.current = requestAnimationFrame(lay);
  };
  useLayoutEffect(lay);
  useEffect(() => {
    const here = layer.current;
    const article = here?.parentElement;
    if (!here || !article) return;
    of.layer.current = here;
    const sized = new ResizeObserver(soon);
    sizes.current = sized;
    sized.observe(article);
    const scroller = here.closest('.topic-page');
    if (scroller) sized.observe(scroller);
    // What is written changing moves the words, and the marks coming and going the cards; where a card stands (its
    // `style`) is no change, so that standing it there asks nothing again.
    const written = new MutationObserver(soon);
    written.observe(article, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['class', 'data-comments'] });
    window.addEventListener('resize', soon);
    window.addEventListener(ELSEWHERE, soon);
    return () => {
      window.removeEventListener(ELSEWHERE, soon);
      of.layer.current = null;
      latest.current.setRoom(false);
      cancelAnimationFrame(frame.current);
      sized.disconnect();
      sizes.current = null;
      written.disconnect();
      window.removeEventListener('resize', soon);
    };
  }, []);

  // The card being written in is put back among the others by Escape, or by a press anywhere but on a card or a mark.
  const writing = of.active !== null;
  useEffect(() => {
    if (!writing) return;
    const away = (event: Event) => {
      const on = event.target as Element | null;
      if (on?.closest?.('.topic-margin-card, .commented, .select-bar, .row-menu, .format-menu, [data-part]')) return;
      latest.current.setActive(null);
    };
    const escape = (event: KeyboardEvent) => {
      // A list of names offered in its box is put away first, by the box (`TagBox`).
      if (event.key !== 'Escape' || document.querySelector('.tag-offered, .comment-changing, .row-menu')) return;
      event.stopPropagation();
      latest.current.setActive(null);
    };
    document.addEventListener('mousedown', away, true);
    window.addEventListener('keydown', escape, true);
    return () => {
      document.removeEventListener('mousedown', away, true);
      window.removeEventListener('keydown', escape, true);
    };
  }, [writing]);

  const anchorOf = (seqs: number[]) => of.marked.find((one) => seqs.includes(one.seq))?.anchor;
  const active = of.active;
  const isActive = (stretch: Stretch) =>
    active !== null && (stretch.seqs.some((seq) => active.thread.seqs.includes(seq)) || (anchorOf(stretch.seqs) !== undefined && keyOf(anchorOf(stretch.seqs)!) === keyOf(active.thread.anchor)));
  const shown = stretches.flatMap((stretch) => {
    const anchor = anchorOf(stretch.seqs);
    return anchor ? [{ key: stretch.key, thread: { anchor, seqs: stretch.seqs }, active: isActive(stretch) }] : [];
  });
  // A comment begun on words not marked yet stands at its words until what is said there marks them.
  if (active && !shown.some((one) => one.active)) shown.push({ key: 'begun', thread: active.thread, active: true });
  // The card being written in is one element from when it is begun until it is put back, its words marked meanwhile
  // included: drawn after the others and known by the words it is on, and not by what was said on them. Known by
  // those, it was drawn anew as its words were marked, and whoever was answering in its box lost the keyboard and
  // the names offered there, and Escape then put the card away.
  const writingIn = shown.find((one) => one.active);
  const drawn = writingIn ? [...shown.filter((one) => one !== writingIn), writingIn] : shown;
  return (
    <div class="topic-margin" ref={layer}>
      {room &&
        drawn.map((card) => (
          <div
            key={card === writingIn && active ? `writing ${keyOf(active.thread.anchor)}` : card.key}
            class={classes('topic-margin-card', card.active && 'active')}
            data-key={card.key}
            style={{ left: `${room.left}px`, width: `${room.width}px` }}
            onMouseDown={() => card.active || of.setActive({ thread: card.thread, top: null })}
          >
            <ThreadCard record={of.record} thread={card.thread} asked={card.active ? of.asked : 0} onClose={card.active ? () => of.setActive(null) : undefined} quiet={!card.active} />
          </div>
        ))}
    </div>
  );
}
