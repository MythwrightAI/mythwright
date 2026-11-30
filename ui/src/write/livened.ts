// A project's page drawn among the words of a document being written: a
// line that is nothing but a link to a page (`livepage.ts`) has the page
// run under it, as it is read in a topic. The line stays the link, to be
// changed as words are; the page is drawn beside the text and is no part
// of it, so nothing of it is written into the file.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import { pageOfLink } from '../livepage.ts';
import type { Named, WrittenIn } from '../livepage.ts';

/** Where a document's links are written, and what draws a page among its words: handed where to, it gives what takes it away. */
export interface PagesIn extends WrittenIn {
  draw: (host: HTMLElement, page: Named) => () => void;
}

const key = new PluginKey<DecorationSet>('pages among words');

/** What takes each page drawn away, by where it is drawn: a widget kept as words around it change is the one it was made as. */
const drawnIn = new WeakMap<HTMLElement, () => void>();

/** The link a block is nothing but, where it is: every piece of its words under one link, and nothing else in it but space. */
export function onlyLink(block: Doc): string | null {
  if (!block.isTextblock || block.type.spec.code || block.childCount === 0) return null;
  let href: string | null = null;
  let linked = false;
  let alone = true;
  block.forEach((child) => {
    const link = child.marks.find((mark) => mark.type.name === 'link');
    if (child.isText && !link && !(child.text ?? '').trim()) return;
    const to = link ? String(link.attrs.href ?? '') : null;
    if (!child.isText || to === null || (href !== null && to !== href)) alone = false;
    else {
      href = to;
      linked = true;
    }
  });
  return alone && linked ? href : null;
}

function found(doc: Doc, pages: PagesIn): DecorationSet {
  const drawn: Decoration[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    const href = onlyLink(node);
    const page = href ? pageOfLink(href, pages, location.origin) : null;
    if (!page) return false;
    const toDOM = () => {
      const host = document.createElement('div');
      host.className = 'live-widget';
      drawnIn.set(host, pages.draw(host, page));
      return host;
    };
    // Known by what it shows, so that the page is not started again as words elsewhere are written.
    drawn.push(Decoration.widget(pos + node.nodeSize, toDOM, { side: 1, key: `page:${page.project}:${page.path}:${page.height ?? ''}`, ignoreSelection: true, stopEvent: () => true, destroy: (host) => drawnIn.get(host as HTMLElement)?.() }));
    return false;
  });
  return DecorationSet.create(doc, drawn);
}

export function pagesAmong(pages: PagesIn): Plugin<DecorationSet> {
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => found(state.doc, pages),
      apply: (tr, was) => (tr.docChanged ? found(tr.doc, pages) : was),
    },
    props: { decorations: (state) => key.getState(state) },
  });
}
