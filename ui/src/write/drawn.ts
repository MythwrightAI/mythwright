// What the page read draws of a block in place of its text (a table, with
// its Chart button; a `mermaid` diagram; an info box, a series or a note),
// drawn so in the editor too, as Notion and Obsidian's live preview do: a
// page that is always written (a topic's) is read as it would be read. The
// block is still its text (`pipe_table`, `code_block` in `markdown.ts`): its
// text is put out of sight by a decoration, and a widget before it draws it
// from that text.
//
// Its text is shown only when asked for (the owner's word, card 696: a press
// that turned a table into its text was a surprise). Edit as text, at the
// drawing's top right where it is pointed at or chosen, asks; so does Enter
// on a drawing chosen, and the command `block.text` (Ctrl, Shift and E) for
// the drawing the caret is at. Its text is then shown, written as code is,
// with Done over it; Done, Escape, or the caret leaving it draws it again,
// and so does the editor losing the keyboard, until the keyboard comes back
// with the caret still in it. A diagram is drawn under its text while it is
// written, again as it is typed.
//
// A press on a drawing chooses it whole, outlined, and writes nothing; words
// dragged over in it stay chosen, to be commented on as the part of the page
// they are (`views/pagewords.tsx`), and its links and buttons do what they
// do. The arrows go onto a drawing beside the caret the same way, chosen
// whole, and on past it: nothing opens by being arrived at. A letter typed
// with a drawing chosen is dropped, rather than written over it; Delete and
// Backspace take it away as they would a picture.
//
// Nothing of any of it is written into the file, and nothing of the document
// is changed by opening or closing, so undo, writing with others and
// comments on words go on as they did, and what is saved is the text byte
// for byte.

import type { Node as Doc } from 'prosemirror-model';
import { NodeSelection, Plugin, PluginKey, Selection, TextSelection } from 'prosemirror-state';
import type { EditorState, Transaction } from 'prosemirror-state';
import { Mapping } from 'prosemirror-transform';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { notDrawnSaid } from '../diagrams.ts';
import { REWRITE } from '../drawnwords.ts';
import { cellStart } from '../tables.ts';

/**
 * Whether what a node holds stands as the document's top does: the document, and a part of a layout block typed in
 * place (a tab, a section, a column or a card: `layout_part`), whose words are the page's (`bookmarks.ts`).
 */
export const holdsWords = (node: Doc | null | undefined): boolean => node?.type.name === 'doc' || node?.type.name === 'layout_part';

/** What draws a block of the document as the page read draws it. */
export interface Drawing {
  /**
   * What a block is drawn as: `table`, the language of a block of code drawn as something else, or `bookmark`; nothing
   * for a block that is its text. `top`: whether it stands at the top of the document or of what a layout block holds
   * (a tab, a section, a column or a card: `holdsWords`), in nothing else.
   */
  kindOf(node: Doc, top: boolean): string | null;
  /**
   * What a block of a kind is drawn from, where it is not its words (a bookmark's link, `write/bookmarked.ts`; a
   * question's block with its question and id, which the document round it says, `decide.ts`), the block at `pos` of
   * `doc`.
   */
  textOf?(node: Doc, kind: string, doc: Doc, pos: number): string;
  /**
   * Draws a block of that kind from its text into `host`, under that text where it is being written, with the document
   * it is in (`page`) for what it takes of the page round it; what takes it away.
   */
  draw(host: HTMLElement, kind: string, text: string, written: boolean, page: Doc): () => void;
  /** What a block's drawing takes of the page round it (a table's: its markers' numbers and sources), which changing has it drawn again. */
  around(page: Doc, kind: string, text: string): string;
  /** Whether its drawing stays under its text while it is written (a diagram, drawn again as it is typed). */
  under(kind: string): boolean;
}

/** What the plugin keeps: whether the editor has the keyboard, which block's text was asked for, and what it draws. */
interface Drawn {
  focused: boolean;
  /** Where the block whose text was asked for begins: kept through changes, let go as the selection leaves it. */
  open: number | null;
  set: DecorationSet;
  /** Which block is written: what, changing, has them drawn anew. */
  sign: string;
}

/** What a transaction tells the plugin. */
interface Said {
  focused?: boolean;
  open?: number | null;
}

const key = new PluginKey<Drawn>('drawn as read');

/** What takes each drawing away, by where it is drawn. */
const drawnIn = new WeakMap<HTMLElement, () => void>();
/** Where each drawing's block begins, as the editor has it now. */
const placed = new WeakMap<HTMLElement, () => number | undefined>();

/** Where the block drawn at `host` (a drawing, `.writer-drawn`) begins in its editor now; nothing for no drawing. */
export const drawingAt = (host: HTMLElement): number | undefined => placed.get(host)?.();

/** The cell of a table pressed last, where its text begins in the table's: where the caret goes as its text is shown. */
let pressedLast: { host: HTMLElement; inside: number } | null = null;

/** Where a press on a drawing is in its block's text: a table's cell where that cell's words begin, anything else its start. */
function placeOf(target: Element | null, kind: string, text: string): number {
  if (kind !== 'table') return 0;
  const cell = target?.closest('td, th');
  const row = cell?.closest('tr');
  if (!cell || !row) return 0;
  const column = [...row.children].indexOf(cell);
  const line = cell.tagName === 'TH' ? 0 : [...(row.parentElement?.children ?? [])].indexOf(row) + 2;
  return cellStart(text, line, column);
}

/** Whether the selection is in the block at `pos` or takes some of it in. */
function touches(state: EditorState, pos: number, node: Doc): boolean {
  const { from, to } = state.selection;
  return to > pos && from < pos + node.nodeSize;
}

/** Where the drawn block the selection chooses whole begins, where it chooses one. */
function chosenAt(state: EditorState, drawing: Drawing): number | null {
  const { selection } = state;
  return selection instanceof NodeSelection && selection.node.isTextblock && drawing.kindOf(selection.node, holdsWords(selection.$from.parent)) ? selection.from : null;
}

/** Whether the block at `pos` is being written: its text was asked for, the editor has the keyboard, and the selection is in it. */
function writing(state: EditorState, was: { focused: boolean; open: number | null }, pos: number, node: Doc): boolean {
  return was.focused && was.open === pos && touches(state, pos, node);
}

/** What the decorations stand for besides the document: the block being written. */
function signOf(state: EditorState, focused: boolean, open: number | null): string {
  const node = open === null ? null : state.doc.nodeAt(open);
  return node && writing(state, { focused, open }, open!, node) ? String(open) : '';
}

/** A small quiet button of a drawing, which takes no keyboard from the editor as it is pressed. */
function buttonOf(className: string, label: string, title: string, icon: string | null, press: () => void): HTMLButtonElement {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = className;
  button.title = title;
  if (icon) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('width', '14');
    svg.setAttribute('height', '14');
    svg.setAttribute('viewBox', '0 0 14 14');
    svg.setAttribute('aria-hidden', 'true');
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', icon);
    path.setAttribute('fill', 'none');
    path.setAttribute('stroke', 'currentColor');
    path.setAttribute('stroke-width', '1.5');
    path.setAttribute('stroke-linecap', 'round');
    path.setAttribute('stroke-linejoin', 'round');
    svg.append(path);
    button.append(svg);
  }
  button.append(label);
  button.addEventListener('mousedown', (event) => event.preventDefault());
  button.addEventListener('click', (event) => {
    event.preventDefault();
    press();
  });
  return button;
}

/** Puts a drawing's Edit as text under anything of the drawing's own at its top right (a table's Chart, where it stands there). */
function placeEdit(host: HTMLElement): void {
  const edit = host.querySelector<HTMLElement>(':scope > .writer-drawn-edit');
  if (!edit) return;
  edit.style.top = '';
  const own = host.querySelector('.chart-toggle')?.getBoundingClientRect();
  if (!own) return;
  const at = edit.getBoundingClientRect();
  if (at.left < own.right && own.left < at.right && at.top < own.bottom && own.top < at.bottom) edit.style.top = `${Math.round(own.bottom - host.getBoundingClientRect().top + 4)}px`;
}

/**
 * Draws a block, or, where what draws it throws as it is drawn, its text with a line saying why it was not drawn (as
 * `views/heldapart.tsx` does for a throw after). A throw out of a widget stops the editor drawing the whole document.
 */
function drawnSafely(drawing: Drawing, host: HTMLElement, kind: string, text: string, written: boolean, page: Doc): () => void {
  try {
    return drawing.draw(host, kind, text, written, page);
  } catch (err) {
    console.warn('a block could not be drawn', err);
    const shown = document.createElement('div');
    shown.className = 'code-undrawn';
    shown.dataset.lang = kind;
    if (!written) {
      const box = document.createElement('div');
      box.className = 'code-box code-block';
      const pre = document.createElement('pre');
      pre.className = 'code-block-text';
      pre.textContent = text;
      box.append(pre);
      shown.append(box);
    }
    const said = document.createElement('p');
    said.className = 'faint code-undrawn-said';
    said.textContent = notDrawnSaid(err);
    shown.append(said);
    host.replaceChildren(shown);
    return () => host.replaceChildren();
  }
}

/** Text written as code: the icon of Edit as text. */
const TEXT_ICON = 'M4.5 3.5 1.5 7l3 3.5M9.5 3.5l3 3.5-3 3.5';

/** What a drawing of a kind is called on its buttons. */
function calledOf(kind: string): string {
  return kind === 'table' || kind === 'table-block' ? 'table' : kind === 'mermaid' ? 'diagram' : kind === 'bookmark' ? 'bookmark' : kind === 'diff' ? 'change' : 'box';
}

function found(state: EditorState, was: { focused: boolean; open: number | null }, drawing: Drawing): DecorationSet {
  const drawn: Decoration[] = [];
  state.doc.descendants((node, pos, parent) => {
    if (!node.isTextblock) return true;
    const kind = drawing.kindOf(node, holdsWords(parent));
    if (!kind) return false;
    const text = drawing.textOf?.(node, kind, state.doc, pos) ?? node.textContent;
    const written = writing(state, was, pos, node);
    const called = calledOf(kind);
    if (written) {
      // Over its text, the way back to its drawing.
      const head = (view: EditorView, getPos: () => number | undefined) => {
        const bar = document.createElement('div');
        bar.className = 'writer-drawn-head';
        bar.contentEditable = 'false';
        const said = document.createElement('span');
        said.className = 'faint';
        said.textContent = `The ${called}'s text`;
        const done = buttonOf('writer-drawn-done', 'Done', `Draw the ${called} again (Escape)`, null, () => {
          const at = getPos();
          if (at !== undefined) closeAt(view, at);
        });
        bar.append(said, done);
        return bar;
      };
      drawn.push(Decoration.widget(pos, head, { key: `head:${kind}`, side: -1, ignoreSelection: true, stopEvent: () => true }));
      if (!drawing.under(kind)) return false;
    }
    const toDOM = (view: EditorView, getPos: () => number | undefined) => {
      const host = document.createElement('div');
      host.className = written ? 'writer-drawn under' : 'writer-drawn';
      host.contentEditable = 'false';
      host.dataset.drawn = kind;
      // Its words may be chosen to be commented on (`views/pagewords.tsx`), as the part of the page they are in.
      host.dataset.part = kind === 'table' ? 'table' : kind === 'mermaid' ? 'diagram' : kind === 'bookmark' ? 'bookmark' : 'boxes';
      // The block begins where the drawing stands, or ends where it stands under the text.
      const blockAt = () => {
        const at = getPos();
        if (at === undefined || !written) return at;
        const before = view.state.doc.resolve(at).nodeBefore;
        return before ? at - before.nodeSize : undefined;
      };
      placed.set(host, blockAt);
      // A drawing that changes what it says (a Linked entries block's columns, `views/namedhere.tsx`) asks for its block's
      // text to be other words, written as any change of the page is, and so undone, saved and shared as one.
      host.addEventListener(REWRITE, (event) => {
        const at = blockAt();
        const node = at === undefined ? null : view.state.doc.nodeAt(at);
        const words = (event as CustomEvent<unknown>).detail;
        if (!view.editable || at === undefined || !node || typeof words !== 'string' || node.textContent === words) return;
        view.dispatch(view.state.tr.insertText(words, at + 1, at + node.nodeSize - 1));
      });
      drawnIn.set(host, drawnSafely(drawing, host, kind, text, written, state.doc));
      if (written) return host;
      host.append(buttonOf('writer-drawn-edit', 'Edit as text', `Show the ${called}'s text to change it`, TEXT_ICON, () => {
        const at = blockAt();
        if (at !== undefined) openAt(view, at);
      }));
      // Placed as it is about to show: pointed at, the keyboard in it, or chosen (`outline`).
      host.addEventListener('mouseenter', () => placeEdit(host));
      host.addEventListener('focusin', () => placeEdit(host));
      // Pressed, it is chosen whole: a link, a button (Chart, Table) or anything that takes the keyboard in it does what
      // it does, and words dragged over in it stay chosen (the selection the editor shows is hidden everywhere else).
      const pressedOn = (event: MouseEvent) => event.button === 0 && !(event.target as Element | null)?.closest('a, button, input, select, textarea, [role="slider"]');
      host.addEventListener('mousedown', (event) => {
        const at = blockAt();
        if (!pressedOn(event) || at === undefined || chosenAt(view.state, drawing) === at || !view.state.doc.nodeAt(at)) return;
        view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, at)));
      });
      // A press that chose no words gives the editor the keyboard, the drawing chosen.
      host.addEventListener('click', (event) => {
        const target = event.target as Element | null;
        if (!pressedOn(event) || !(document.getSelection()?.isCollapsed ?? true)) return;
        const at = blockAt();
        if (at === undefined || !view.state.doc.nodeAt(at)) return;
        event.preventDefault();
        pressedLast = { host, inside: placeOf(target, kind, text) };
        view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, at)));
        view.focus();
      });
      return host;
    };
    // Drawn anew where its text changes, or what it takes of the page round it; kept as it is through any other change.
    const spec = { key: `${written ? 'under' : 'drawn'}:${kind}:${text}:${drawing.around(state.doc, kind, text)}`, ignoreSelection: true, stopEvent: () => true, destroy: (host: Node) => drawnIn.get(host as HTMLElement)?.() };
    if (written) drawn.push(Decoration.widget(pos + node.nodeSize, toDOM, { ...spec, side: 1 }));
    else {
      drawn.push(Decoration.widget(pos, toDOM, { ...spec, side: -1 }));
      drawn.push(Decoration.node(pos, pos + node.nodeSize, { class: 'writer-drawn-away' }));
    }
    return false;
  });
  return DecorationSet.create(state.doc, drawn);
}

/** Shows the text of the block at `pos`, the caret at its start (where a cell of it was pressed, that cell's words), the keyboard in the editor. */
function openAt(view: EditorView, pos: number): void {
  const node = view.state.doc.nodeAt(pos);
  if (!node) return;
  const inside = pressedLast && pressedLast.host.isConnected && placed.get(pressedLast.host)?.() === pos ? pressedLast.inside : 0;
  pressedLast = null;
  const at = pos + 1 + Math.min(inside, node.content.size);
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, at)).setMeta(key, { open: pos } satisfies Said).scrollIntoView());
  view.focus();
}

/** Draws again the block at `pos`, chosen whole, so that the keyboard is where it was. */
function closeAt(view: EditorView, pos: number): void {
  const node = view.state.doc.nodeAt(pos);
  if (!node) return;
  view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, pos)).setMeta(key, { open: null } satisfies Said).scrollIntoView());
  view.focus();
}

/** The drawn block a textblock's edge is beside, the way the arrow goes: where it begins. */
function besideAt(state: EditorState, edge: number, by: 1 | -1, drawing: Drawing): number | null {
  const $edge = state.doc.resolve(edge);
  const next = by > 0 ? $edge.nodeAfter : $edge.nodeBefore;
  if (!next?.isTextblock || !drawing.kindOf(next, holdsWords($edge.parent))) return null;
  return by > 0 ? edge : edge - next.nodeSize;
}

/** Where the selection goes from the block at `from`..`to` the way `by` goes: a drawn block beside chosen whole, else into the next text. */
function past(state: EditorState, from: number, to: number, by: 1 | -1, drawing: Drawing): Selection | null {
  const edge = by > 0 ? to : from;
  const beside = besideAt(state, edge, by, drawing);
  if (beside !== null) return NodeSelection.create(state.doc, beside);
  const next = Selection.findFrom(state.doc.resolve(edge), by, true);
  if (!next) return null;
  // Into the text of a drawn block deeper down (a list's item): chosen whole too.
  const $at = next.$head;
  if ($at.parent.isTextblock && drawing.kindOf($at.parent, holdsWords($at.node($at.depth - 1)))) return NodeSelection.create(state.doc, $at.before());
  return next;
}

/**
 * The drawn block the command acts on, where the selection is: the one chosen whole, or the one being written, or the
 * one the caret is in, else the one beside the caret's block, after it first. Where it begins, and whether it is open.
 */
function aimedAt(state: EditorState, drawing: Drawing): { pos: number; open: boolean } | null {
  const plugin = key.getState(state);
  if (!plugin) return null;
  const chosen = chosenAt(state, drawing);
  if (chosen !== null) return { pos: chosen, open: false };
  const { $head } = state.selection;
  if (!$head.parent.isTextblock) return null;
  const own = $head.before();
  if (drawing.kindOf($head.parent, holdsWords($head.node($head.depth - 1)))) return { pos: own, open: plugin.open === own };
  const after = besideAt(state, $head.after(), 1, drawing);
  if (after !== null) return { pos: after, open: false };
  const before = besideAt(state, own, -1, drawing);
  return before === null ? null : { pos: before, open: false };
}

/** Shows the text of the drawn block the selection is at, or draws again the one being written: whether there was one. */
export function turnDrawn(view: EditorView): boolean {
  const plugin = key.get(view.state);
  const drawing = plugin && drawingOf.get(plugin);
  if (!drawing) return false;
  const aim = aimedAt(view.state, drawing);
  if (!aim) return false;
  if (aim.open) closeAt(view, aim.pos);
  else openAt(view, aim.pos);
  return true;
}

/** What shows the text of the block at `pos`, to change it, where that is drawn and its text not shown; nothing else. */
export function drawnTextAt(view: EditorView, pos: number): (() => void) | null {
  const plugin = key.get(view.state);
  const drawing = plugin && drawingOf.get(plugin);
  const node = view.state.doc.nodeAt(pos);
  if (!drawing || !node?.isTextblock || key.getState(view.state)?.open === pos) return null;
  return drawing.kindOf(node, holdsWords(view.state.doc.resolve(pos).parent)) ? () => openAt(view, pos) : null;
}

/** The arrows, by which way they go, and towards the start (-1) or the end (1). */
const ARROWS: Record<string, { way: 'up' | 'down' | 'left' | 'right'; by: 1 | -1 }> = {
  ArrowDown: { way: 'down', by: 1 },
  ArrowRight: { way: 'right', by: 1 },
  ArrowUp: { way: 'up', by: -1 },
  ArrowLeft: { way: 'left', by: -1 },
};

/** What each plugin draws with, for the command to find. */
const drawingOf = new WeakMap<Plugin<Drawn>, Drawing>();

export function drawnAsRead(drawing: Drawing): Plugin<Drawn> {
  const told = (view: EditorView, focused: boolean) => {
    if (key.getState(view.state)?.focused !== focused) view.dispatch(view.state.tr.setMeta(key, { focused } satisfies Said).setMeta('addToHistory', false));
    // Come back with the caret in the hidden text of a block nobody opened (the page opens with a table first, and Tab
    // comes into it): the block is chosen whole, once a press has put the caret where it pressed.
    if (focused) requestAnimationFrame(() => !view.isDestroyed && view.hasFocus() && chooseHidden(view));
    return false;
  };
  /**
   * Where the caret is in the hidden text of a drawn block nobody opened: the block chosen whole, or, where what put it
   * there changed that block's text (it was just made from the `/` menu, pasted, or a change in it undone), its text shown.
   */
  const hiddenIn = (state: EditorState, was?: { doc: Doc; mapping: Mapping }): Transaction | null => {
    const plugin = key.getState(state);
    const { selection } = state;
    if (!plugin?.focused || selection instanceof NodeSelection) return null;
    const { $from, $to } = selection;
    if ($from.parent !== $to.parent || !$from.parent.isTextblock || !drawing.kindOf($from.parent, holdsWords($from.node($from.depth - 1)))) return null;
    const pos = $from.before();
    if (plugin.open === pos) return null;
    const back = was?.mapping.invert().mapResult(pos, 1);
    const before = back && !back.deleted ? was!.doc.nodeAt(back.pos) : null;
    if (was && !before?.eq($from.parent)) return state.tr.setMeta(key, { open: pos } satisfies Said).setMeta('addToHistory', false);
    return state.tr.setSelection(NodeSelection.create(state.doc, pos));
  };
  const chooseHidden = (view: EditorView) => {
    const tr = hiddenIn(view.state);
    if (tr) view.dispatch(tr);
  };
  const plugin: Plugin<Drawn> = new Plugin<Drawn>({
    key,
    state: {
      init: (_config, state) => ({ focused: false, open: null, set: found(state, { focused: false, open: null }, drawing), sign: signOf(state, false, null) }),
      apply: (tr, was, _old, state) => {
        const said = tr.getMeta(key) as Said | undefined;
        const focused = said?.focused ?? was.focused;
        let open = was.open;
        if (said && 'open' in said) open = said.open ?? null;
        else if (open !== null) {
          const mapped = tr.mapping.mapResult(open, 1);
          open = mapped.deleted ? null : mapped.pos;
        }
        // Let go as the selection leaves it, or chooses it whole.
        const node = open === null ? null : state.doc.nodeAt(open);
        if (open !== null && (!node?.isTextblock || !touches(state, open, node) || chosenAt(state, drawing) === open)) open = null;
        const sign = signOf(state, focused, open);
        if (tr.docChanged || sign !== was.sign) return { focused, open, sign, set: found(state, { focused, open }, drawing) };
        return focused === was.focused && open === was.open ? was : { ...was, focused, open };
      },
    },
    // A selection set by anything else (undo, Vim, a menu) into the hidden text of a drawn block (`hiddenIn`).
    appendTransaction: (trs, old, state) => {
      if (!trs.some((tr) => tr.selectionSet || tr.docChanged) || trs.some((tr) => tr.getMeta(key))) return null;
      if (!trs.some((tr) => tr.docChanged)) return hiddenIn(state);
      const mapping = new Mapping();
      for (const tr of trs) mapping.appendMapping(tr.mapping);
      return hiddenIn(state, { doc: old.doc, mapping });
    },
    view: (editor) => {
      // The drawing chosen whole wears the ring while the editor has the keyboard (`prosetables.css`); its class is
      // changed in place, so that it is not drawn anew.
      const outline = (view: EditorView) => {
        const chosen = chosenAt(view.state, drawing);
        for (const host of view.dom.querySelectorAll<HTMLElement>('.writer-drawn:not(.under)')) {
          const now = chosen !== null && placed.get(host)?.() === chosen;
          if (now && !host.classList.contains('chosen')) placeEdit(host);
          host.classList.toggle('chosen', now);
        }
      };
      outline(editor);
      return { update: outline };
    },
    props: {
      decorations: (state) => key.getState(state)?.set ?? null,
      // A block is written only while the editor has the keyboard: one the caret rests in as the page opens is drawn.
      handleDOMEvents: { focus: (view) => told(view, true), blur: (view) => told(view, false) },
      handleKeyDown: (view, event) => {
        const { state } = view;
        const plain = !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey;
        const chosen = chosenAt(state, drawing);
        // A drawing chosen whole: Enter shows its text, and the arrows go on past it.
        if (chosen !== null && plain) {
          if (event.key === 'Enter') {
            openAt(view, chosen);
            return true;
          }
          const dir = ARROWS[event.key];
          if (!dir) return false;
          const next = past(state, state.selection.from, state.selection.to, dir.by, drawing);
          if (next) view.dispatch(state.tr.setSelection(next).scrollIntoView());
          return true;
        }
        const own = key.getState(state)?.open ?? null;
        // Escape draws again the block being written, chosen whole.
        if (event.key === 'Escape' && plain && own !== null && state.selection.empty) {
          closeAt(view, own);
          event.stopPropagation();
          return true;
        }
        // An arrow at the edge of a block, towards a drawn one beside it, chooses that one whole: the browser's own caret
        // cannot go into what is out of sight, and would pass it by.
        const dir = ARROWS[event.key];
        const { selection } = state;
        if (!dir || !plain || !(selection instanceof TextSelection)) return false;
        if (!view.endOfTextblock(dir.way)) return false;
        const $head = selection.$head;
        const edge = dir.by > 0 ? $head.after($head.depth) : $head.before($head.depth);
        const beside = besideAt(state, edge, dir.by, drawing);
        if (beside === null) return false;
        view.dispatch(state.tr.setSelection(NodeSelection.create(state.doc, beside)).scrollIntoView());
        return true;
      },
      // A letter typed with a drawing chosen whole is dropped, and not written in its place.
      handleKeyPress: (view) => chosenAt(view.state, drawing) !== null,
    },
  });
  drawingOf.set(plugin, drawing);
  return plugin;
}
