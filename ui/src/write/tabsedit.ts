// What is done to the tabs of a tabs block typed in place from its row (card
// 1529): one called something else, one added, one moved and one taken away,
// each one change of the page, so undone, saved and sent to others as one.
// A tab's name is its heading line as the page writes it (`tab` of its part),
// so what is typed as a name is kept as the words typed, whatever marks they
// hold. No two tabs of a block are called the same: the tab chosen is known by
// its name, so the second of two would never be shown.

import type { Node } from 'prosemirror-model';
import type { Transaction } from 'prosemirror-state';
import { schema, serializer } from './markdown.ts';

/** What a new tab is called until it is called something. */
export const NEW_TAB = 'New tab';

/** A name as it is kept: in one line, and told from `others` by a number where one of them has it. */
export function nameOf(typed: string, others: readonly string[]): string {
  const name = typed.replace(/\s+/g, ' ').trim();
  if (!others.includes(name)) return name;
  let nth = 2;
  while (others.includes(`${name} ${nth}`)) nth += 1;
  return `${name} ${nth}`;
}

/** The heading line a tab called `name` is written under (`## Ideas`). */
export const headingOf = (name: string): string => serializer.serialize(schema.node('doc', null, [schema.nodes.heading.create({ level: 2 }, schema.text(name))])).trim();

/** Where the tab `nth` of the block at `at` begins, and it; nothing where there is none. */
function tabAt(doc: Node, at: number, nth: number): { from: number; tab: Node } | null {
  const tabs = doc.nodeAt(at);
  if (!tabs || nth < 0 || nth >= tabs.childCount) return null;
  let from = at + 1;
  for (let before = 0; before < nth; before += 1) from += tabs.child(before).nodeSize;
  return { from, tab: tabs.child(nth) };
}

/** Whether a tab holds anything to be asked of before it goes: words, or anything that is not an empty line. */
export function holdsWords(tabs: Node, nth: number): boolean {
  let holds = false;
  tabs.child(nth).forEach((block) => (holds ||= block.type !== schema.nodes.paragraph || block.content.size > 0));
  return holds;
}

/** The tab `nth` of the block at `at` called `name`. */
export function renamed(tr: Transaction, at: number, nth: number, name: string): Transaction {
  const found = tabAt(tr.doc, at, nth);
  return found ? tr.setNodeAttribute(found.from, 'tab', headingOf(name)) : tr;
}

/** A tab called `name` after the last of the block at `at`, with a line to write in. */
export function added(tr: Transaction, at: number, name: string): Transaction {
  const tabs = tr.doc.nodeAt(at);
  if (!tabs) return tr;
  const tab = schema.nodes.layout_part.create({ tab: headingOf(name) }, schema.nodes.paragraph.create());
  return tr.insert(at + tabs.nodeSize - 1, tab);
}

/** The tab `nth` of the block at `at` taken away with what it holds; never the last there is. */
export function removed(tr: Transaction, at: number, nth: number): Transaction {
  const found = tabAt(tr.doc, at, nth);
  if (!found || (tr.doc.nodeAt(at)?.childCount ?? 0) < 2) return tr;
  return tr.delete(found.from, found.from + found.tab.nodeSize);
}

/** The tab `nth` of the block at `at` put where it would be the tab `to`. */
export function movedTab(tr: Transaction, at: number, nth: number, to: number): Transaction {
  const found = tabAt(tr.doc, at, nth);
  const last = (tr.doc.nodeAt(at)?.childCount ?? 0) - 1;
  if (!found || to === nth || to < 0 || to > last) return tr;
  tr.delete(found.from, found.from + found.tab.nodeSize);
  // Among those that are left: before the one now at `to`, or after the last.
  const tabs = tr.doc.nodeAt(at)!;
  const into = tabAt(tr.doc, at, to)?.from ?? at + tabs.nodeSize - 1;
  return tr.insert(into, found.tab);
}

/** Which tab one let go at `x` would be, of tabs whose middles are at `middles`, carried from `nth`. */
export function landsAt(middles: readonly number[], nth: number, x: number): number {
  return middles.filter((middle, at) => at !== nth && middle < x).length;
}
