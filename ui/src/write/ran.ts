// Under each block of code that names its language, a place for its Run
// and its last run (`views/ranblock.tsx`), drawn by the page the editor is
// on. A block is known by its place among the page's blocks that name a
// language, as the daemon counts them in what the page keeps (`ran::blocks`).
//
// The place is a widget after the block: nothing of it is written into the
// file, and the block itself is written as it always is, so it can be
// changed and run again. What is drawn there reads the block's text as it is
// now each time the document changes (`changed`), and follows whether
// running blocks is on by itself: where it is off, it is nothing.

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { languageOf, testsOf } from '../coderunsaid.ts';

/** What draws a block's Run and its last run. */
export interface Running {
  /** The page the editor is of: `topic:<id>`, `file:<project>:<path>`. */
  page: string;
  /** Draws block `block` into `host`: its text as it is now is `code()`, read again as `changed` changes. What takes it away. */
  draw(host: HTMLElement, at: { block: number; language: string; tests: string | null; code: () => string; changed: Signal<number> }): () => void;
}

const key = new PluginKey<DecorationSet>('blocks run');
const drawnIn = new WeakMap<HTMLElement, () => void>();

/** Each block of `doc` that names its language, with its place among them, the hidden tests its fence names, and where it ends. */
export function blocksOf(doc: Doc): { block: number; language: string; tests: string | null; end: number }[] {
  const found: { block: number; language: string; tests: string | null; end: number }[] = [];
  doc.descendants((node, pos) => {
    if (node.type.name !== 'code_block') return true;
    const language = languageOf(node.attrs.params);
    if (language) found.push({ block: found.length, language, tests: testsOf(node.attrs.params), end: pos + node.nodeSize });
    return false;
  });
  return found;
}

export function blocksRun(running: Running): Plugin<DecorationSet> {
  // Told each time the document changes, so that what is drawn reads the block's text again.
  const changed = signal(0);
  const decorations = (doc: Doc): DecorationSet =>
    DecorationSet.create(
      doc,
      blocksOf(doc).map(({ block, language, tests, end }) =>
        Decoration.widget(
          end,
          (view: EditorView, getPos: () => number | undefined) => {
            const host = document.createElement('div');
            host.className = 'code-run-place';
            host.contentEditable = 'false';
            const code = () => {
              const at = getPos();
              const node = at === undefined ? null : view.state.doc.resolve(at).nodeBefore;
              return node?.type.name === 'code_block' ? node.textContent : '';
            };
            drawnIn.set(host, running.draw(host, { block, language, tests, code, changed }));
            return host;
          },
          {
            side: 1,
            key: `run:${block}:${language}:${tests ?? ''}`,
            ignoreSelection: true,
            // What is pressed and typed there is its own, not the editor's.
            stopEvent: () => true,
            destroy: (host: Node) => drawnIn.get(host as HTMLElement)?.(),
          },
        ),
      ),
    );
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => decorations(state.doc),
      apply: (tr, was, _old, state) => (tr.docChanged ? decorations(state.doc) : was),
    },
    props: { decorations: (state) => key.getState(state) ?? null },
    view: () => ({
      update: (view, before) => {
        if (!view.state.doc.eq(before.doc)) changed.value += 1;
      },
    }),
  });
}
