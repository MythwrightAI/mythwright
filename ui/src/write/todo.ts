// A to-do list in a document (card 924; the owner, 2026-12-04, as Notion's
// to-do block): items of a list with a box each, ticked by a press on the box
// or Ctrl and Enter, a ticked item's words drawn struck and faint. An item is
// one by its `checked` (`markdown.ts`), which is kept as a task list of
// Markdown is written, so ticking is a change to the document like any other: saved, and sent
// to whoever writes the page with you. A reader who may not change it sees the
// boxes and cannot tick them.

import { chainCommands } from 'prosemirror-commands';
import { InputRule } from 'prosemirror-inputrules';
import type { Node } from 'prosemirror-model';
import { liftListItem, splitListItem, wrapInList } from 'prosemirror-schema-list';
import type { Command, EditorState, Transaction } from 'prosemirror-state';
import { findWrapping } from 'prosemirror-transform';
import type { EditorView, NodeView } from 'prosemirror-view';
import { schema } from './markdown.ts';

const { nodes } = schema;

/** Whether an item of a list is a thing to do. */
export const isTodo = (node: Node | null | undefined): boolean => node?.type === nodes.list_item && node.attrs.checked !== null;

/** The items of lists whose first line the selection touches, with where each begins: an item it is only inside (round a nested list) is passed by. */
function itemsTouched(state: EditorState): { node: Node; pos: number }[] {
  const { from, to } = state.selection;
  const found: { node: Node; pos: number }[] = [];
  state.doc.nodesBetween(from, to, (node, pos) => {
    if (node.type !== nodes.list_item) return true;
    const line = node.firstChild;
    if (line && pos + 1 <= to && pos + 1 + line.nodeSize >= from) found.push({ node, pos });
    return true;
  });
  return found;
}

/** Ticks the things to do the selection touches, or unticks them where every one is ticked. */
export const toggleTodo: Command = (state, dispatch) => {
  const items = itemsTouched(state).filter(({ node }) => isTodo(node));
  if (items.length === 0) return false;
  const tick = !items.every(({ node }) => node.attrs.checked === true);
  if (dispatch) {
    const tr = state.tr;
    for (const { node, pos } of items) tr.setNodeMarkup(pos, null, { ...node.attrs, checked: tick });
    dispatch(tr);
  }
  return true;
};

/** Makes the items of lists the selection touches things to do (`checked` false), or plain items again (`null`). */
function setTodo(checked: boolean | null): Command {
  return (state, dispatch) => {
    const items = itemsTouched(state);
    if (items.length === 0) return false;
    if (dispatch) {
      const tr = state.tr;
      for (const { node, pos } of items) if ((node.attrs.checked === null) !== (checked === null)) tr.setNodeMarkup(pos, null, { ...node.attrs, checked });
      dispatch(tr);
    }
    return true;
  };
}

/** The list, if any, the selection is in, and how deep. */
function listAround(state: EditorState): { node: Node; depth: number } | null {
  const { $from } = state.selection;
  for (let depth = $from.depth; depth > 0; depth--) {
    const node = $from.node(depth);
    if (node.type === nodes.bullet_list || node.type === nodes.ordered_list) return { node, depth };
  }
  return null;
}

/**
 * The tool To-do list: the lines become a to-do list; in a list already, its items touched become things to do (a
 * numbered list a bulleted one); where they are things to do already, they leave the list and are text again.
 */
export const todoList: Command = (state, dispatch) => {
  const around = listAround(state);
  if (!around) {
    if (!wrapInList(nodes.bullet_list, { tight: true })(state)) return false;
    if (!dispatch) return true;
    let made: Transaction | null = null;
    wrapInList(nodes.bullet_list, { tight: true })(state, (tr) => (made = tr));
    const tr = made as unknown as Transaction;
    const next = state.apply(tr);
    setTodo(false)(next, (more) => more.steps.forEach((step) => tr.step(step)));
    dispatch(tr.scrollIntoView());
    return true;
  }
  const items = itemsTouched(state);
  if (items.length > 0 && items.every(({ node }) => isTodo(node))) return liftListItem(nodes.list_item)(state, dispatch);
  if (!dispatch) return true;
  const tr = state.tr;
  if (around.node.type === nodes.ordered_list) tr.setNodeMarkup(state.selection.$from.before(around.depth), nodes.bullet_list, { tight: around.node.attrs.tight });
  setTodo(false)(state.apply(tr), (more) => more.steps.forEach((step) => tr.step(step)));
  dispatch(tr.scrollIntoView());
  return true;
};

/** A bulleted or numbered list chosen on things to do: the items stay in the list, plain again. Nothing where none is one. */
export const untodo: Command = (state, dispatch) => {
  if (!itemsTouched(state).some(({ node }) => isTodo(node))) return false;
  return setTodo(null)(state, dispatch);
};

/** Enter in an item: the next item, a thing to do not yet done where this one is a thing to do. On an empty one the list ends, as any list's does. */
export const splitItem: Command = (state, dispatch) => {
  const { $from } = state.selection;
  const item = $from.depth >= 2 ? $from.node(-1) : null;
  if (!isTodo(item)) return splitListItem(nodes.list_item)(state, dispatch);
  return splitListItem(nodes.list_item, { checked: false })(
    state,
    dispatch &&
      ((tr) => {
        // Split in the middle of its words the new item is a copy of this one, and taken out of a nested list it is made
        // afresh: either way a thing to do not yet done.
        const $at = tr.selection.$from;
        const made = $at.depth >= 2 ? $at.node(-1) : null;
        if (made?.type === nodes.list_item && made.attrs.checked !== false) tr.setNodeMarkup($at.before(-1), null, { ...made.attrs, checked: false });
        dispatch(tr);
      }),
  );
};

/** Backspace at the very start of a thing to do: a plain item again, its box gone, as Notion's to-do turns to text. */
export const backToItem: Command = (state, dispatch) => {
  const { $from, empty } = state.selection;
  if (!empty || $from.parentOffset > 0 || $from.depth < 2 || $from.index(-1) !== 0) return false;
  const item = $from.node(-1);
  if (!isTodo(item)) return false;
  dispatch?.(state.tr.setNodeMarkup($from.before(-1), null, { ...item.attrs, checked: null }));
  return true;
};

/** Ctrl and Enter (⌘ on a Mac): the box ticked, where the keyboard is in a thing to do; elsewhere what it did before. */
export const tickOr = (otherwise: Command): Command => chainCommands(toggleTodo, otherwise);

/**
 * `[] ` or `[ ] ` typed at a line's start: a thing to do. In an item of a list (`- ` was typed first, so `- [ ] `
 * comes here), the item is made one; anywhere else, the line becomes a to-do list.
 */
export const todoRule = new InputRule(/^\[ ?\]\s$/, (state, _match, start, end) => {
  const $start = state.doc.resolve(start);
  if ($start.parent.type !== nodes.paragraph) return null;
  const tr = state.tr.delete(start, end);
  const item = $start.depth >= 2 ? $start.node(-1) : null;
  if (item?.type === nodes.list_item && $start.index(-1) === 0) {
    if (item.attrs.checked !== null) return null;
    return tr.setNodeMarkup($start.before(-1), null, { ...item.attrs, checked: false });
  }
  const $line = tr.doc.resolve(tr.mapping.map(start));
  const range = $line.blockRange();
  const wrapping = range && findWrapping(range, nodes.bullet_list, { tight: true });
  if (!range || !wrapping) return null;
  tr.wrap(range, wrapping.map((wrap) => (wrap.type === nodes.list_item ? { type: wrap.type, attrs: { checked: false } } : wrap)));
  return tr;
});

/**
 * An item of a list drawn: a thing to do with its box before its words, ticked by a press where the document may be
 * changed; any other item as the schema draws one.
 */
export function itemView(node: Node, view: EditorView, getPos: () => number | undefined): NodeView {
  const li = document.createElement('li');
  if (node.attrs.checked === null) return { dom: li, contentDOM: li, update: (next) => next.type === node.type && next.attrs.checked === null };
  li.className = 'todo-item';
  const box = document.createElement('span');
  box.className = 'todo-box';
  box.contentEditable = 'false';
  const tick = document.createElement('input');
  tick.type = 'checkbox';
  tick.tabIndex = -1;
  tick.setAttribute('aria-label', 'Done');
  tick.disabled = !view.editable;
  box.append(tick);
  const words = document.createElement('div');
  words.className = 'todo-words';
  li.append(box, words);
  let now = node;
  const show = () => {
    li.dataset.checked = String(now.attrs.checked);
    tick.checked = now.attrs.checked === true;
  };
  show();
  // The box is never the editor's: a press on it is a tick, and keeps the cursor where it was.
  box.addEventListener('mousedown', (event) => event.preventDefault());
  // The browser ticks the box itself, and the document says so as it changes: what is drawn is what the document says.
  tick.addEventListener('click', (event) => {
    const pos = getPos();
    if (!view.editable || pos === undefined) return event.preventDefault();
    view.dispatch(view.state.tr.setNodeMarkup(pos, null, { ...now.attrs, checked: now.attrs.checked !== true }));
  });
  return {
    dom: li,
    contentDOM: words,
    update: (next) => {
      if (next.type !== now.type || next.attrs.checked === null) return false;
      now = next;
      show();
      return true;
    },
    stopEvent: (event) => box.contains(event.target as globalThis.Node),
    ignoreMutation: (mutation) => mutation.type !== 'selection' && box.contains(mutation.target),
  };
}
