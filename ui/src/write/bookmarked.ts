// A page's bookmarks in the document being written (card 967): a paragraph at the top that is nothing but a link
// outside is drawn as its card wherever the caret is not in it (`drawn.ts`, the kind `bookmark`), as the page read
// draws it (`bookmarks.ts`). Its line stays the link: Edit as text shows it, to be changed as words are.
//
// A run of them is a feed: one column, or two where the page is wide. Each is a block of its own in the editor, so
// the feed is laid out by its cards' boxes, every second one of a run marked to stand on the right (`bookmarks.css`),
// and the two of a line made as tall as each other (card 1213), as a grid's row would make them.

import { Plugin, PluginKey } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import { isBookmark } from './bookmarknodes.ts';

/** What the plugin keeps: whether the page is wide enough for two columns, and which cards stand on the right. */
interface Fed {
  wide: boolean;
  set: DecorationSet;
}

const key = new PluginKey<Fed>('bookmark feeds');

/** How wide the page is, at the least, for its feeds to be two columns. */
const WIDE = 640;

/** Every second bookmark of each run at the top of the document, marked to stand on the right. */
function rightOf(state: EditorState): DecorationSet {
  const marked: Decoration[] = [];
  let run = 0;
  state.doc.forEach((node, offset) => {
    run = isBookmark(node, true) ? run + 1 : 0;
    if (run > 0 && run % 2 === 0) marked.push(Decoration.node(offset, offset + node.nodeSize, { class: 'bookmark-right' }));
  });
  return DecorationSet.create(state.doc, marked);
}

/** Whether an element is a bookmark's card as the editor draws it (`drawn.ts`), not its text shown to be written. */
const isCard = (one: Element | null): one is HTMLElement => one instanceof HTMLElement && one.matches('.writer-drawn[data-drawn="bookmark"]:not(.under)');

/**
 * The two cards of each line of a feed made as tall as the taller (card 1213), so that their footers (the site and
 * the day) stand on one line across it and their pictures are as tall as each other, as a grid's row would make them:
 * each card is a block of its own in the editor, side by side as two boxes of a line, which a line does not stretch.
 * Measured as they are, then each pair given the taller's height as its least; nothing where the feed is one column.
 * The cards are widgets, whose changes of style the editor does not read as the document's.
 */
function evened(dom: HTMLElement, wide: boolean): HTMLElement[] {
  const cards = [...dom.children].filter(isCard);
  for (const card of cards) card.style.minHeight = '';
  if (!wide) return cards;
  const pairs: [HTMLElement, HTMLElement][] = [];
  for (const right of cards) {
    if (!right.nextElementSibling?.classList.contains('bookmark-right')) continue;
    // The card before it is the one before its line's hidden text: the left of the two.
    const left = right.previousElementSibling?.previousElementSibling ?? null;
    if (isCard(left)) pairs.push([left, right]);
  }
  // Every height read before any is written, so that the page is laid out once for them all.
  const tall = pairs.map((pair) => Math.max(...pair.map((card) => card.getBoundingClientRect().height)));
  pairs.forEach((pair, at) => pair.forEach((card) => (card.style.minHeight = `${tall[at]}px`)));
  return cards;
}

/** Lays a run of bookmarks out as a feed, in two columns while the editor is at least `WIDE` across. */
export function bookmarkFeeds(): Plugin<Fed> {
  return new Plugin<Fed>({
    key,
    state: {
      init: (_config, state) => ({ wide: false, set: rightOf(state) }),
      apply: (tr, was, _old, state) => {
        const wide = (tr.getMeta(key) as boolean | undefined) ?? was.wide;
        if (!tr.docChanged && wide === was.wide) return was;
        return { wide, set: tr.docChanged ? rightOf(state) : was.set };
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
        for (const card of evened(view.dom, key.getState(view.state)?.wide ?? false)) cardsSized.observe(card);
      };
      // Told as it is resized, never asked: a page made wider or narrower lays its feeds out again.
      const watched = new ResizeObserver(() => {
        const wide = view.dom.clientWidth >= WIDE;
        if (!view.isDestroyed && wide !== key.getState(view.state)?.wide) view.dispatch(view.state.tr.setMeta(key, wide).setMeta('addToHistory', false));
      });
      // A browser that will not watch the page's size leaves its feeds laid out as they were first: never the page
      // unbuilt, as a throw here would leave it, with what other parts began for it still listening (drawnwrite.mjs).
      try {
        watched.observe(view.dom);
      } catch {
        watched.disconnect();
      }
      even();
      return {
        update: even,
        destroy: () => {
          watched.disconnect();
          cardsSized.disconnect();
        },
      };
    },
  });
}
