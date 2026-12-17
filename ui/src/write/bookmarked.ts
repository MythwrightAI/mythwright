// A page's bookmarks in the document being written (card 967): a paragraph at the top that is nothing but a link
// outside is drawn as its card wherever the caret is not in it (`drawn.ts`, the kind `bookmark`), as the page read
// draws it (`bookmarks.ts`). Its line stays the link: Edit as text shows it, to be changed as words are. So is one at
// the top of what a layout block holds: a tab of a tabs block, a section, a column or a card (`holdsWords`).
//
// A run of them is a feed: one column, or two where what holds it (the page, or the tab, section, column or card) is
// wide. Each is a block of its own in the editor, so the feed is laid out by its cards' boxes, every second one of a
// run marked to stand on the right (`bookmarks.css`), and the two of a line made as tall as each other (card 1213), as
// a grid's row would make them.

import { Plugin, PluginKey } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import type { Node as Doc } from 'prosemirror-model';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { isBookmark } from './bookmarknodes.ts';

/** What the plugin keeps: whether the page is wide enough for two columns, which parts of layout blocks are, and its marks. */
interface Fed {
  wide: boolean;
  parts: number[];
  set: DecorationSet;
}

/** What the page's sizes, measured, tell the plugin. */
interface Told {
  wide: boolean;
  parts: number[];
}

const key = new PluginKey<Fed>('bookmark feeds');

/** How wide the page, or what holds a feed in it, is at the least for its feeds to be two columns. */
const WIDE = 640;

/** Each holder of the page's words: the document, and each part of a layout block in it, where it begins (`null` for the document). */
function holders(doc: Doc): { holder: Doc; at: number | null }[] {
  const all: { holder: Doc; at: number | null }[] = [{ holder: doc, at: null }];
  const within = (holder: Doc, start: number) =>
    holder.forEach((node, offset) => {
      if (node.type.name !== 'layout_block') return;
      node.forEach((part, partOffset) => {
        const at = start + offset + 1 + partOffset;
        all.push({ holder: part, at });
        within(part, at + 1);
      });
    });
  within(doc, 0);
  return all;
}

/** Whether a holder has a bookmark at its top. */
const feeds = (holder: Doc): boolean => {
  let found = false;
  holder.forEach((node) => (found ||= isBookmark(node, true)));
  return found;
};

/** Every second bookmark of each run at the top of each holder marked to stand on the right, and the parts wide enough marked so. */
function marksOf(doc: Doc, parts: readonly number[]): DecorationSet {
  const marked: Decoration[] = [];
  for (const { holder, at } of holders(doc)) {
    const start = at === null ? 0 : at + 1;
    let run = 0;
    holder.forEach((node, offset) => {
      run = isBookmark(node, true) ? run + 1 : 0;
      if (run > 0 && run % 2 === 0) marked.push(Decoration.node(start + offset, start + offset + node.nodeSize, { class: 'bookmark-right' }));
    });
  }
  for (const at of parts) {
    const part = doc.nodeAt(at);
    if (part?.type.name === 'layout_part') marked.push(Decoration.node(at, at + part.nodeSize, { class: 'bookmarks-wide' }));
  }
  return DecorationSet.create(doc, marked);
}

/** Whether an element is a bookmark's card as the editor draws it (`drawn.ts`), not its text shown to be written. */
const isCard = (one: Element | null): one is HTMLElement => one instanceof HTMLElement && one.matches('.writer-drawn[data-drawn="bookmark"]:not(.under)');

/** The element a part of a layout block holds its words in, where it is drawn. */
function wordsOf(view: EditorView, at: number): HTMLElement | null {
  try {
    const { node } = view.domAtPos(at + 1);
    return node instanceof HTMLElement ? node : null;
  } catch {
    return null;
  }
}

/** The element each holder of a feed is drawn as, the document's first, and whether it is wide. */
function heldIn(view: EditorView, fed: Fed | undefined): { dom: HTMLElement; wide: boolean }[] {
  const all = [{ dom: view.dom, wide: fed?.wide ?? false }];
  for (const { holder, at } of holders(view.state.doc)) {
    if (at === null || !feeds(holder)) continue;
    const dom = wordsOf(view, at);
    if (dom) all.push({ dom, wide: fed?.parts.includes(at) ?? false });
  }
  return all;
}

/**
 * The two cards of each line of a feed made as tall as the taller (card 1213), so that their footers (the site and
 * the day) stand on one line across it and their pictures are as tall as each other, as a grid's row would make them:
 * each card is a block of its own in the editor, side by side as two boxes of a line, which a line does not stretch.
 * Measured as they are, then each pair given the taller's height as its least; nothing where the feed is one column.
 * The cards are widgets, whose changes of style the editor does not read as the document's.
 */
function evened(held: { dom: HTMLElement; wide: boolean }[]): HTMLElement[] {
  const all: HTMLElement[] = [];
  const pairs: [HTMLElement, HTMLElement][] = [];
  for (const { dom, wide } of held) {
    const cards = [...dom.children].filter(isCard);
    for (const card of cards) card.style.minHeight = '';
    all.push(...cards);
    if (!wide) continue;
    for (const right of cards) {
      if (!right.nextElementSibling?.classList.contains('bookmark-right')) continue;
      // The card before it is the one before its line's hidden text: the left of the two.
      const left = right.previousElementSibling?.previousElementSibling ?? null;
      if (isCard(left)) pairs.push([left, right]);
    }
  }
  // Every height read before any is written, so that the page is laid out once for them all.
  const tall = pairs.map((pair) => Math.max(...pair.map((card) => card.getBoundingClientRect().height)));
  pairs.forEach((pair, at) => pair.forEach((card) => (card.style.minHeight = `${tall[at]}px`)));
  return all;
}

/** Lays each run of bookmarks out as a feed, in two columns while what holds it is at least `WIDE` across. */
export function bookmarkFeeds(): Plugin<Fed> {
  return new Plugin<Fed>({
    key,
    state: {
      init: (_config, state) => ({ wide: false, parts: [], set: marksOf(state.doc, []) }),
      apply: (tr, was, _old, state: EditorState) => {
        const told = tr.getMeta(key) as Told | undefined;
        if (!tr.docChanged && !told) return was;
        const parts = told?.parts ?? was.parts.flatMap((at) => {
          const mapped = tr.mapping.mapResult(at, 1);
          return mapped.deleted ? [] : [mapped.pos];
        });
        const wide = told?.wide ?? was.wide;
        const same = !tr.docChanged && wide === was.wide && parts.length === was.parts.length && parts.every((at, nth) => at === was.parts[nth]);
        return same ? was : { wide, parts, set: marksOf(state.doc, parts) };
      },
    },
    props: {
      decorations: (state) => key.getState(state)?.set ?? null,
      attributes: (state): Record<string, string> => (key.getState(state)?.wide ? { class: 'bookmarks-wide' } : {}),
    },
    view: (view) => {
      // Each card watched as it is drawn, its picture or a font coming in, or its words changed, making it another height;
      // what is done for it changes no size it is told of once more, so that it is told once.
      const cardsSized = new ResizeObserver(() => !view.isDestroyed && even());
      const even = () => {
        for (const card of evened(heldIn(view, key.getState(view.state)))) cardsSized.observe(card);
      };
      // Told as it is resized, never asked: a page, a tab shown or a column made wider or narrower lays its feeds out again.
      const measured = () => {
        if (view.isDestroyed) return;
        const fed = key.getState(view.state);
        const wide = view.dom.clientWidth >= WIDE;
        const parts: number[] = [];
        for (const { holder, at } of holders(view.state.doc)) {
          if (at !== null && feeds(holder) && (wordsOf(view, at)?.clientWidth ?? 0) >= WIDE) parts.push(at);
        }
        const same = wide === fed?.wide && parts.length === fed.parts.length && parts.every((at, nth) => at === fed.parts[nth]);
        if (!same) view.dispatch(view.state.tr.setMeta(key, { wide, parts } satisfies Told).setMeta('addToHistory', false));
      };
      const watched = new ResizeObserver(measured);
      // Each part of a layout block that holds a feed watched as it comes to hold one; watched again, it is told nothing more.
      const watch = () => {
        for (const { holder, at } of holders(view.state.doc)) {
          const dom = at !== null && feeds(holder) ? wordsOf(view, at) : null;
          if (dom) watched.observe(dom);
        }
      };
      // A browser that will not watch the page's size leaves its feeds laid out as they were first: never the page
      // unbuilt, as a throw here would leave it, with what other parts began for it still listening (drawnwrite.mjs).
      try {
        watched.observe(view.dom);
        watch();
      } catch {
        watched.disconnect();
      }
      even();
      return {
        update: () => {
          try {
            watch();
          } catch {
            // As above: laid out as it was.
          }
          even();
        },
        destroy: () => {
          watched.disconnect();
          cardsSized.disconnect();
        },
      };
    },
  });
}
