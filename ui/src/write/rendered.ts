// A block of code in a language the page draws as something else (a
// `mermaid` diagram: `RENDERERS` in `views/codeblock.tsx`), in a
// document being written, is its text, edited as code is; under it, a
// widget that is no part of the text draws it as the page read does, so that
// a page that is always written (a topic's) still shows its diagrams. It is
// drawn again from the block's text each time that changes. Nothing of it is
// written into the file.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';

/** What draws a block of code into a widget under it: whether a language is one it draws, and, handed where to, what takes it away. */
export interface DrawnIn {
  draws(lang: string): boolean;
  draw(host: HTMLElement, lang: string, text: string): () => void;
}

const key = new PluginKey<DecorationSet>('drawings under code');

/** What takes each drawing away, by where it is drawn. */
const drawnIn = new WeakMap<HTMLElement, () => void>();

/** The language a block of code says it is written in, as its first word after the fence. */
const langOf = (params: unknown) => (typeof params === 'string' ? (params.trim().split(/\s+/)[0] ?? '') : '');

function found(doc: Doc, drawing: DrawnIn): DecorationSet {
  const drawn: Decoration[] = [];
  doc.descendants((node, pos) => {
    if (node.type.name !== 'code_block') return true;
    const lang = langOf(node.attrs.params);
    if (!lang || !drawing.draws(lang)) return false;
    const text = node.textContent;
    const toDOM = () => {
      const host = document.createElement('div');
      host.className = 'code-drawn-widget';
      host.contentEditable = 'false';
      drawnIn.set(host, drawing.draw(host, lang, text));
      return host;
    };
    drawn.push(Decoration.widget(pos + node.nodeSize, toDOM, { side: 1, key: `drawn:${lang}:${text}`, ignoreSelection: true, stopEvent: () => true, destroy: (host) => drawnIn.get(host as HTMLElement)?.() }));
    return false;
  });
  return DecorationSet.create(doc, drawn);
}

export function drawnUnder(drawing: DrawnIn): Plugin<DecorationSet> {
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => found(state.doc, drawing),
      apply: (tr, was) => (tr.docChanged ? found(tr.doc, drawing) : was),
    },
    props: { decorations: (state) => key.getState(state) },
  });
}
