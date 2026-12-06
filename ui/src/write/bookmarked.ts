// A page's bookmarks in the document being written (card 967): a paragraph at the top that is nothing but a link
// outside is drawn as its card wherever the caret is not in it (`drawn.ts`, the kind `bookmark`), as the page read
// draws it (`bookmarks.ts`). Its line stays the link: Edit as text shows it, to be changed as words are.
//
// A run of them is a feed: one column, or two where the page is wide. Each is a block of its own in the editor, so
// the feed is laid out by its cards' boxes, every second one of a run marked to stand on the right (`bookmarks.css`).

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
      return { destroy: () => watched.disconnect() };
    },
  });
}
