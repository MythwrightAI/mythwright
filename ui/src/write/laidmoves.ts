// Where a block of a page may be moved to by its grip, now that a section's,
// a column's and a card's words are blocks of the editor (card 1221, the page
// builder: blocks into and out of sections): the places between the blocks of
// the page and between the blocks of each part of a layout block, in the order
// they are read, and the move itself as one change. The grip carried (`handle.ts`)
// lets a block go at the place under the pointer; its menu's Move up and Move down
// (and so the keyboard, Ctrl and / then the arrows) take it to the place before or
// after it, which may be inside a section or a column, or out of one.
//
// A part is never left empty: the last block taken out of one leaves an empty line
// to type in, as a document's last block does. A block is never put inside itself.

import type { Node } from 'prosemirror-model';
import { Selection } from 'prosemirror-state';
import type { Transaction } from 'prosemirror-state';
import { schema } from './markdown.ts';

/** A place a block may be put: where it would begin, what holds it (a part, by where it begins; nothing: the page), and which it would be there. */
export interface Gap {
  at: number;
  holder: number | null;
  index: number;
}

/** A block that may be moved: where it begins, what it is, and what holds it (a part, by where it begins; nothing: the page). */
export interface Movable {
  pos: number;
  node: Node;
  holder: number | null;
}

const PART = 'layout_part';
const LAID = 'layout_block';

/** The parts of the layout block that begins at `pos`, each by where it begins. */
function partsAt(node: Node, pos: number): number[] {
  const parts: number[] = [];
  node.forEach((_part, offset) => parts.push(pos + 1 + offset));
  return parts;
}

/** Every place a block may be put, in the order they are read: before each block, inside each part of a layout block, and after the last. */
export function gapsOf(doc: Node): Gap[] {
  const gaps: Gap[] = [];
  const walk = (holderNode: Node, inside: number, holder: number | null) => {
    holderNode.forEach((child, offset, index) => {
      gaps.push({ at: inside + offset, holder, index });
      if (child.type.name === LAID) for (const part of partsAt(child, inside + offset)) walk(doc.nodeAt(part)!, part + 1, part);
    });
    gaps.push({ at: inside + holderNode.content.size, holder, index: holderNode.childCount });
  };
  walk(doc, 0, null);
  return gaps;
}

/** Every block that may be moved, in the order they are read: the page's, and each part's of a layout block. */
export function movablesOf(doc: Node): Movable[] {
  const found: Movable[] = [];
  const walk = (holderNode: Node, inside: number, holder: number | null) => {
    holderNode.forEach((child, offset) => {
      found.push({ pos: inside + offset, node: child, holder });
      if (child.type.name === LAID) for (const part of partsAt(child, inside + offset)) walk(doc.nodeAt(part)!, part + 1, part);
    });
  };
  walk(doc, 0, null);
  return found;
}

/** The block a place in the document is in that may be moved: the innermost whose holder is the page or a part; nothing for none. */
export function movableAt(doc: Node, pos: number): number | null {
  const $pos = doc.resolve(Math.min(Math.max(pos, 0), doc.content.size));
  let found: number | null = null;
  for (let depth = 1; depth <= $pos.depth; depth++) {
    const holder = $pos.node(depth - 1);
    if (depth === 1 || holder.type.name === PART) found = $pos.before(depth);
  }
  if (found === null && $pos.nodeAfter) found = $pos.pos;
  return found;
}

/** Whether the block at `from` would move if put at `gap`: not where it is (just before or after itself), and never inside itself. */
export function fits(doc: Node, from: number, gap: Gap): boolean {
  const node = doc.nodeAt(from);
  if (!node) return false;
  return gap.at < from || gap.at > from + node.nodeSize;
}

/** The place Move up (`by` -1) or Move down (+1) takes the block at `from` to: the next place it fits, as they are read; nothing at either end. */
export function stepped(doc: Node, from: number, by: -1 | 1): Gap | null {
  const gaps = gapsOf(doc);
  const own = gaps.findIndex((gap) => gap.at === from);
  if (own < 0) return null;
  for (let at = own + by; at >= 0 && at < gaps.length; at += by) if (fits(doc, from, gaps[at]!)) return gaps[at]!;
  return null;
}

/**
 * The block at `from` taken from where it is and put at `gap`, as one change, the cursor at its start; a part it was
 * the last block of left with an empty line. Nothing is done where it would not move.
 */
export function moveTo(tr: Transaction, from: number, gap: Gap): Transaction {
  const node = tr.doc.nodeAt(from);
  if (!node || !fits(tr.doc, from, gap)) return tr;
  const size = node.nodeSize;
  const left = tr.doc.resolve(from).parent;
  tr.insert(gap.at, node);
  const steps = tr.steps.length;
  const was = tr.mapping.slice(steps - 1).map(from, 1);
  // The last block of a part leaves a line to type in, as a part holds one at least.
  if (left.type.name === PART && left.childCount === 1) tr.replaceWith(was, was + size, schema.nodes.paragraph.create());
  else tr.delete(was, was + size);
  const now = tr.mapping.slice(steps).map(gap.at, -1);
  return tr.setSelection(Selection.near(tr.doc.resolve(Math.min(now + 1, tr.doc.content.size))));
}

/** Whether the block at `from` can be moved up or down, as its menu offers Move up and Move down. */
export function movesOf(doc: Node, from: number): { up: boolean; down: boolean } {
  return { up: stepped(doc, from, -1) !== null, down: stepped(doc, from, 1) !== null };
}
