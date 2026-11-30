// A table in a document being written is its text, edited as code is
// (`pipe_table` in `markdown.ts`): under it, a widget that is no part of
// the text offers the Chart button the page has on a table read, and
// draws the chart there for whoever presses it (`WrittenTable`). Nothing
// of it is written into the file. Each time the table's text changes the
// widget is made again from it, and what the reader chose is kept by the
// table's headings, so the chart stays as it was drawn.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';

/** What draws a table's chart into a widget under it, from the table's text; handed where to, it gives what takes it away. */
export type ChartsIn = (host: HTMLElement, text: string) => () => void;

const key = new PluginKey<DecorationSet>('charts under tables');

/** What takes each chart drawn away, by where it is drawn. */
const drawnIn = new WeakMap<HTMLElement, () => void>();

function found(doc: Doc, draw: ChartsIn): DecorationSet {
  const drawn: Decoration[] = [];
  doc.descendants((node, pos) => {
    if (node.type.name !== 'pipe_table') return true;
    const text = node.textContent;
    const toDOM = () => {
      const host = document.createElement('div');
      host.className = 'table-chart-widget';
      host.contentEditable = 'false';
      drawnIn.set(host, draw(host, text));
      return host;
    };
    drawn.push(Decoration.widget(pos + node.nodeSize, toDOM, { side: 1, key: `chart:${text}`, ignoreSelection: true, stopEvent: () => true, destroy: (host) => drawnIn.get(host as HTMLElement)?.() }));
    return false;
  });
  return DecorationSet.create(doc, drawn);
}

export function chartsUnder(draw: ChartsIn): Plugin<DecorationSet> {
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => found(state.doc, draw),
      apply: (tr, was) => (tr.docChanged ? found(tr.doc, draw) : was),
    },
    props: { decorations: (state) => key.getState(state) },
  });
}
