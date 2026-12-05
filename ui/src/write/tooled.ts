// The composer's tools (`format.ts`) as they work in a box written in as a
// document is (`boxed.ts`): the same tools, the same keys, each changing
// the blocks and marks there as it changes the marks of a box of text.
// Underline and strikethrough have no Markdown the box keeps, and are not
// among them.

import { lift, setBlockType, toggleMark, wrapIn } from 'prosemirror-commands';
import type { Mark, NodeType } from 'prosemirror-model';
import { liftListItem, wrapInList } from 'prosemirror-schema-list';
import type { Command, EditorState, Transaction } from 'prosemirror-state';
import type { Tool } from '../format.ts';
import { schema } from './markdown.ts';
import { todoList, untodo } from './todo.ts';

const { nodes, marks } = schema;

/** The tools a box written as a document offers, in the composer's order. */
export const BOX_TOOLS: Tool[] = ['bold', 'italic', 'link', 'numbers', 'bullets', 'quote', 'code', 'block', 'text', 'h1', 'h2', 'h3'];

/** The nearest list or quote the selection is in, and how deep it stands. */
function around(state: EditorState, types: NodeType[]): { type: NodeType; depth: number } | null {
  const { $from } = state.selection;
  for (let depth = $from.depth; depth > 0; depth--) {
    const type = $from.node(depth).type;
    if (types.includes(type)) return { type, depth };
  }
  return null;
}

/**
 * What `first` does, where it can, and then what `then` does to what that came to, as one change: undone at once.
 * Where `first` cannot, `then` alone; where `then` cannot, nothing.
 */
function andThen(first: Command, then: Command): Command {
  return (state, dispatch) => {
    let tr: Transaction | null = null;
    first(state, (made) => (tr = made));
    const now = tr ? state.apply(tr) : state;
    let next: Transaction | null = null;
    then(now, (made) => (next = made));
    if (!next) return false;
    if (!tr) {
      dispatch?.((next as Transaction).scrollIntoView());
      return true;
    }
    const all = tr as Transaction;
    for (const step of (next as Transaction).steps) all.step(step);
    all.setSelection((next as Transaction).selection.map(all.doc, all.mapping.slice(all.mapping.maps.length)));
    dispatch?.(all.scrollIntoView());
    return true;
  };
}

/** Takes the lines out of the list or quote they are in, and of the one that is in, and so on. */
const unwrapped: Command = (state, dispatch) => {
  const at = around(state, [nodes.bullet_list, nodes.ordered_list, nodes.blockquote]);
  if (!at) return false;
  const step = at.type === nodes.blockquote ? lift : liftListItem(nodes.list_item);
  if (!step(state)) return false;
  return andThen(step, (now, more) => unwrapped(now, more) || (more?.(now.tr), true))(state, dispatch);
};

/** A list of this kind: begun, taken away where the lines are one already, or the other kind made this one. */
function listOf(type: NodeType): Command {
  return (state, dispatch) => {
    const at = around(state, [nodes.bullet_list, nodes.ordered_list]);
    // Things to do in a bulleted list are made plain items of it.
    if (at?.type === type) return untodo(state, dispatch) || liftListItem(nodes.list_item)(state, dispatch);
    if (at) {
      const pos = state.selection.$from.before(at.depth);
      dispatch?.(state.tr.setNodeMarkup(pos, type, { ...state.doc.nodeAt(pos)!.attrs, tight: true }));
      return true;
    }
    return wrapInList(type, { tight: true })(state, dispatch);
  };
}

/** A kind of line, out of any list or quote it is in; chosen again, it is plain text. */
function lineOf(type: NodeType, attrs?: { level: number }): Command {
  return (state, dispatch) => {
    const { $from } = state.selection;
    const same = $from.parent.type === type && (!attrs || $from.parent.attrs.level === attrs.level);
    const set = same ? setBlockType(nodes.paragraph) : setBlockType(type, attrs);
    // As in the composer, a heading or code is not an item of a list or a quote: the line leaves them first.
    return andThen(unwrapped, set)(state, dispatch);
  };
}

const quote: Command = (state, dispatch) => (around(state, [nodes.blockquote]) ? lift(state, dispatch) : wrapIn(nodes.blockquote)(state, dispatch));

/** Plain text: out of any list or quote, and a paragraph. */
const plain: Command = (state, dispatch) => andThen(unwrapped, (now, more) => setBlockType(nodes.paragraph)(now, more) || (now !== state && (more?.(now.tr), true)))(state, dispatch);

/** The link the selection is in, or that is over all of it: where it leads and the words it is on. */
export function linkAt(state: EditorState): { href: string; from: number; to: number } | null {
  const { $from, from, to, empty } = state.selection;
  const has = (found: readonly Mark[]) => found.find((mark) => mark.type === marks.link);
  const here = has(empty ? (state.storedMarks ?? $from.marks()) : $from.marksAcross(state.doc.resolve(to)) ?? []);
  if (!here) return null;
  // Where the link begins and ends round the selection, in the line it is in.
  const line = $from.parent;
  const start = $from.start();
  let begin = from - start;
  let end = to - start;
  const marked = (at: number) => at >= 0 && at < line.content.size && here.isInSet(line.nodeAt(at)?.marks ?? []) !== false;
  while (begin > 0 && marked(begin - 1)) begin--;
  while (end < line.content.size && marked(end)) end++;
  return { href: here.attrs.href as string, from: start + begin, to: start + end };
}

/**
 * A link: on the words chosen, to `href`; taken away where `href` is empty.
 * With nothing chosen, `href` is written as its own words and linked.
 */
export function linkTo(href: string): Command {
  return (state, dispatch) => {
    const there = linkAt(state);
    const { from, to, empty } = there ? { from: there.from, to: there.to, empty: false } : state.selection;
    const tr = state.tr;
    if (href.trim() === '') {
      if (!there) return false;
      dispatch?.(tr.removeMark(from, to, marks.link));
      return true;
    }
    const mark = marks.link.create({ href: href.trim(), title: null });
    if (empty) tr.insert(from, schema.text(href.trim(), [mark]));
    else tr.removeMark(from, to, marks.link).addMark(from, to, mark);
    dispatch?.(tr.scrollIntoView());
    return true;
  };
}

/** What a tool does to the box, all but a link, which asks where it leads first (`linkTo`). */
export function commandOf(tool: Tool): Command | null {
  switch (tool) {
    case 'bold':
      return toggleMark(marks.strong);
    case 'italic':
      return toggleMark(marks.em);
    case 'code':
      return toggleMark(marks.code);
    case 'underline':
      return toggleMark(marks.underline);
    case 'strike':
      return toggleMark(marks.strike);
    case 'bullets':
      return listOf(nodes.bullet_list);
    case 'numbers':
      return listOf(nodes.ordered_list);
    case 'todo':
      return todoList;
    case 'quote':
      return quote;
    case 'block':
      return lineOf(nodes.code_block);
    case 'h1':
      return lineOf(nodes.heading, { level: 1 });
    case 'h2':
      return lineOf(nodes.heading, { level: 2 });
    case 'h3':
      return lineOf(nodes.heading, { level: 3 });
    case 'text':
      return plain;
    default:
      return null;
  }
}
