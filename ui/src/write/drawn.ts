// What the page read draws of a block in place of its text (a table, with
// its Chart button; a `mermaid` diagram; an info box, a series or a note),
// drawn so in the editor too wherever the caret is not in it, as Notion and
// Obsidian's live preview do: a page that is always written (a topic's) is
// read as it would be read. A press on it (one that chooses no words: words
// chosen in it are commented on as the part of the page it is) writes it. The block is still its text (`pipe_table`,
// `code_block` in `markdown.ts`): its text is put out of sight by a
// decoration, and a widget before it draws it from that text. The caret
// coming into it (a press on the drawing, which puts the caret where the
// words pressed are written; arrowing in; anything that chooses inside it)
// shows its text, written as code is; leaving it, it is drawn again. A
// diagram is drawn under its text while it is written, again as it is
// typed. Nothing of any of it is written into the file, and nothing of the
// document is changed, so undo, writing with others and comments on words
// go on as they did, and what is saved is the text byte for byte.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey, TextSelection } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { cellStart } from '../tables.ts';

/** What draws a block of the document as the page read draws it. */
export interface Drawing {
  /** What a block is drawn as: `table`, or the language of a block of code drawn as something else; nothing for a block that is its text. */
  kindOf(node: Doc): string | null;
  /** Draws a block of that kind from its text into `host`; what takes it away. */
  draw(host: HTMLElement, kind: string, text: string): () => void;
  /** Whether its drawing stays under its text while it is written (a diagram, drawn again as it is typed). */
  under(kind: string): boolean;
}

/** What the plugin keeps: whether the editor has the keyboard (a block is written only then), and what it draws. */
interface Drawn {
  focused: boolean;
  set: DecorationSet;
}

const key = new PluginKey<Drawn>('drawn as read');

/** What takes each drawing away, by where it is drawn. */
const drawnIn = new WeakMap<HTMLElement, () => void>();

/** Whether the block at `pos` is being written: the editor has the keyboard, and the selection is in it or takes it in. */
function within(state: EditorState, focused: boolean, pos: number, node: Doc): boolean {
  const { from, to } = state.selection;
  return focused && to > pos && from < pos + node.nodeSize;
}

/** Where a press on a drawing puts the caret in its block's text: a table's cell where that cell's words begin, anything else its start. */
function placeOf(target: Element | null, kind: string, text: string): number {
  if (kind !== 'table') return 0;
  const cell = target?.closest('td, th');
  const row = cell?.closest('tr');
  if (!cell || !row) return 0;
  const column = [...row.children].indexOf(cell);
  const line = cell.tagName === 'TH' ? 0 : [...(row.parentElement?.children ?? [])].indexOf(row) + 2;
  return cellStart(text, line, column);
}

function found(state: EditorState, focused: boolean, drawing: Drawing): DecorationSet {
  const drawn: Decoration[] = [];
  state.doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    const kind = drawing.kindOf(node);
    if (!kind) return false;
    const text = node.textContent;
    const writing = within(state, focused, pos, node);
    if (writing && !drawing.under(kind)) return false;
    const toDOM = (view: EditorView, getPos: () => number | undefined) => {
      const host = document.createElement('div');
      host.className = writing ? 'writer-drawn under' : 'writer-drawn';
      host.contentEditable = 'false';
      host.dataset.drawn = kind;
      // Pressed, the caret goes into its text where the words pressed are written: a link, a button (Chart, Table)
      // or anything that takes the keyboard in it does what it does.
      // Its words may be chosen to be commented on (`views/pagewords.tsx`), as the part of the page they are in.
      host.dataset.part = kind === 'table' ? 'table' : kind === 'mermaid' ? 'diagram' : 'boxes';
      // A press that chose no words, that is: a drag that chose some leaves them chosen.
      host.addEventListener('click', (event) => {
        const target = event.target as Element | null;
        if (writing || event.button !== 0 || target?.closest('a, button, input, select, textarea, [role="slider"]')) return;
        if (!(document.getSelection()?.isCollapsed ?? true)) return;
        // The drawing stands where its block begins.
        const at = getPos();
        const block = at === undefined ? null : view.state.doc.nodeAt(at);
        if (at === undefined || !block) return;
        event.preventDefault();
        const inside = Math.min(placeOf(target, kind, block.textContent), block.content.size);
        view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, at + 1 + inside)).scrollIntoView());
        view.focus();
      });
      drawnIn.set(host, drawing.draw(host, kind, text));
      return host;
    };
    const spec = { key: `${writing ? 'under' : 'drawn'}:${kind}:${text}`, ignoreSelection: true, stopEvent: () => true, destroy: (host: Node) => drawnIn.get(host as HTMLElement)?.() };
    if (writing) drawn.push(Decoration.widget(pos + node.nodeSize, toDOM, { ...spec, side: 1 }));
    else {
      drawn.push(Decoration.widget(pos, toDOM, { ...spec, side: -1 }));
      drawn.push(Decoration.node(pos, pos + node.nodeSize, { class: 'writer-drawn-away' }));
    }
    return false;
  });
  return DecorationSet.create(state.doc, drawn);
}

/** Which blocks the selection is in, of those drawn: what, changing, has them drawn anew. */
function writingIn(state: EditorState, focused: boolean, drawing: Drawing): string {
  const at: number[] = [];
  state.doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    if (drawing.kindOf(node) && within(state, focused, pos, node)) at.push(pos);
    return false;
  });
  return at.join(',');
}

/** The arrows, by which way they go, and towards the start (-1) or the end (1). */
const ARROWS: Record<string, { way: 'up' | 'down' | 'left' | 'right'; by: 1 | -1 }> = {
  ArrowDown: { way: 'down', by: 1 },
  ArrowRight: { way: 'right', by: 1 },
  ArrowUp: { way: 'up', by: -1 },
  ArrowLeft: { way: 'left', by: -1 },
};

export function drawnAsRead(drawing: Drawing): Plugin<Drawn> {
  const told = (view: EditorView, focused: boolean) => {
    if (key.getState(view.state)?.focused !== focused) view.dispatch(view.state.tr.setMeta(key, focused).setMeta('addToHistory', false));
    return false;
  };
  return new Plugin<Drawn>({
    key,
    state: {
      init: (_config, state) => ({ focused: false, set: found(state, false, drawing) }),
      apply: (tr, was, old, state) => {
        const said = tr.getMeta(key) as boolean | undefined;
        const focused = said ?? was.focused;
        const again = tr.docChanged || writingIn(old, was.focused, drawing) !== writingIn(state, focused, drawing);
        return again ? { focused, set: found(state, focused, drawing) } : focused === was.focused ? was : { ...was, focused };
      },
    },
    props: {
      decorations: (state) => key.getState(state)?.set ?? null,
      // A block is written only while the editor has the keyboard: one the caret rests in as the page opens is drawn.
      handleDOMEvents: { focus: (view) => told(view, true), blur: (view) => told(view, false) },
      // An arrow at the edge of a block, towards a drawn one beside it, goes into its text, as it would into any
      // block's: the browser's own caret cannot go into what is out of sight, and would pass it by.
      handleKeyDown: (view, event) => {
        const dir = ARROWS[event.key];
        const { selection } = view.state;
        if (!dir || event.shiftKey || event.altKey || event.ctrlKey || event.metaKey || !(selection instanceof TextSelection)) return false;
        if (!view.endOfTextblock(dir.way)) return false;
        const $head = selection.$head;
        const edge = dir.by > 0 ? $head.after($head.depth) : $head.before($head.depth);
        const $edge = view.state.doc.resolve(edge);
        const next = dir.by > 0 ? $edge.nodeAfter : $edge.nodeBefore;
        if (!next?.isTextblock || !drawing.kindOf(next)) return false;
        const at = dir.by > 0 ? edge + 1 : edge - 1;
        view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, at)).scrollIntoView());
        return true;
      },
    },
  });
}
