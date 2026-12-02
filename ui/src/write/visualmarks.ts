// The play marks beside the passages of a page that have a visual, in the
// block editor (a `DecorationSet` worked out again whenever the document or
// the visuals change, by looking for each one's words as a comment's are
// looked for: nothing is kept in the file). A mark is a small button after
// the words: pressed, or Enter on it, it opens the drawer's Visual at that
// visual (`simframes.ts`, `openStop`), and `] v` and `[ v` stop at it.

import { Plugin, PluginKey } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import type { Node } from 'prosemirror-model';
import { found, spanOf } from '../anchors.ts';
import type { Anchor } from '../anchors.ts';
import { openStop } from '../simframes.ts';
import { blocksOfDoc } from './selected.ts';

/** A visual of the page that a passage has: its id, the words it is of, and a line of what it is of. */
export interface VisualMark {
  id: string;
  anchor: Anchor;
  line: string;
}

interface Marks {
  visuals: VisualMark[];
  set: DecorationSet;
}

const marksKey = new PluginKey<Marks>('visualmarks');

function markOf(visual: VisualMark): HTMLElement {
  const mark = document.createElement('button');
  mark.type = 'button';
  mark.className = 'visual-mark';
  mark.contentEditable = 'false';
  mark.dataset.visual = visual.id;
  // Its own keys (Enter), not Vim's of the box it is in.
  mark.setAttribute('data-keys-apart', '');
  mark.setAttribute('aria-label', `Play the visual of “${visual.line}”`);
  mark.title = `Play the visual of “${visual.line}”`;
  mark.textContent = '▶';
  mark.addEventListener('click', (event) => {
    event.preventDefault();
    openStop(mark);
  });
  return mark;
}

function marked(doc: Node, visuals: VisualMark[]): Marks {
  const blocks = blocksOfDoc(doc);
  const widgets = visuals.flatMap((visual) => {
    const at = found(visual.anchor, blocks);
    if (!at) return [];
    const { to } = spanOf(blocks[at.block]!, at.from, at.to);
    return [Decoration.widget(to, () => markOf(visual), { side: 1, key: `visual:${visual.id}:${visual.line}`, ignoreSelection: true, stopEvent: () => true })];
  });
  return { visuals, set: DecorationSet.create(doc, widgets) };
}

/** Tells the editor which visuals its passages have. */
export function markVisuals(view: EditorView, visuals: VisualMark[]): void {
  view.dispatch(view.state.tr.setMeta(marksKey, visuals));
}

/** The play marks beside the passages that have a visual. */
export function visualMarks(): Plugin<Marks> {
  return new Plugin<Marks>({
    key: marksKey,
    state: {
      init: (_config, state) => marked(state.doc, []),
      apply(tr, was, _old, state) {
        const visuals = tr.getMeta(marksKey) as VisualMark[] | undefined;
        if (visuals) return marked(state.doc, visuals);
        return tr.docChanged ? marked(state.doc, was.visuals) : was;
      },
    },
    props: { decorations: (state) => marksKey.getState(state)?.set },
  });
}
