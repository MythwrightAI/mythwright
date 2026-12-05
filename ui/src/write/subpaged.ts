// A page's sub-pages' blocks drawn in the document being written (card 905, B1): a paragraph at the top level that is
// nothing but a link to one of the page's sub-pages (`pageblocks.ts` reads the same of the text) is drawn as that
// page's block, by its title as it is now, whatever its words say. The paragraph stays the link: what is drawn over
// it is no part of the text, so nothing of it is written into the page.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import { onlyLink } from './livened.ts';

/** The page's sub-pages, by their ids as they are now, and what draws one's block where it is handed where to: it gives what takes it away. */
export interface SubPaged {
  pages: () => string[];
  draw: (host: HTMLElement, page: string) => () => void;
  /** Tells `redraw` whenever the page's sub-pages may have changed: it gives what stops telling. */
  listen: (redraw: () => void) => () => void;
}

const key = new PluginKey<DecorationSet>('sub-page blocks');

const drawnIn = new WeakMap<HTMLElement, () => void>();

function found(state: EditorState, sub: SubPaged): DecorationSet {
  const doc: Doc = state.doc;
  const subs = new Set(sub.pages());
  const seen = new Set<string>();
  const drawn: Decoration[] = [];
  const { from, to } = state.selection;
  doc.forEach((node, offset) => {
    if (node.type.name !== 'paragraph') return;
    const href = onlyLink(node);
    const page = href?.startsWith('topic:') ? href.slice('topic:'.length) : null;
    // The first paragraph for a page is its block; a later one is a link.
    if (!page || !subs.has(page) || seen.has(page)) return;
    seen.add(page);
    // Chosen where the caret or what is chosen is in it, which is drawn, its words being drawn over.
    const chosen = from <= offset + node.nodeSize - 1 && to >= offset + 1;
    drawn.push(Decoration.node(offset, offset + node.nodeSize, { class: chosen ? 'page-block-held chosen' : 'page-block-held', 'data-page-block': page }));
    const toDOM = () => {
      const host = document.createElement('span');
      host.className = 'page-block-drawn';
      host.contentEditable = 'false';
      drawnIn.set(host, sub.draw(host, page));
      return host;
    };
    drawn.push(Decoration.widget(offset + 1, toDOM, { side: -1, key: `block:${page}`, ignoreSelection: true, destroy: (host) => drawnIn.get(host as HTMLElement)?.() }));
  });
  return DecorationSet.create(doc, drawn);
}

export function subPagesHeld(sub: SubPaged): Plugin<DecorationSet> {
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => found(state, sub),
      // Read again as the text or what is chosen changes, and as the page's sub-pages do (`listen`).
      apply: (tr, was, _old, state) => (tr.docChanged || tr.selectionSet || tr.getMeta(key) ? found(state, sub) : was),
    },
    props: {
      decorations: (state) => key.getState(state),
      // The caret in a block (it is drawn chosen) takes it out whole by Backspace or Delete, as a block is, and not a
      // letter at a time of words that are not drawn.
      handleKeyDown: (view, event) => {
        if (event.key !== 'Backspace' && event.key !== 'Delete') return false;
        if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return false;
        const { $from, $to } = view.state.selection;
        if ($from.depth !== 1 || $from.parent !== $to.parent) return false;
        const at = $from.before(1);
        const held = key.getState(view.state)?.find(at, at + $from.parent.nodeSize, (spec) => spec.key === undefined) ?? [];
        if (!held.some((one) => one.from === at)) return false;
        view.dispatch(view.state.tr.delete(at, at + $from.parent.nodeSize).scrollIntoView());
        return true;
      },
    },
    view: (view) => ({ destroy: sub.listen(() => view.isDestroyed || view.dispatch(view.state.tr.setMeta(key, true))) }),
  });
}
