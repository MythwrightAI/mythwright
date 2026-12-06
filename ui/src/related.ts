// Tables that hang under one another in the side panel, by what their
// records name.
//
// A table says nothing of what is inside its rows. Another table does, by
// a field that names one of them (`record`, or `records` for several): a
// quarter names its year, a task its milestone. That is all there is to
// it: the side panel draws such tables as one tree, under the table at its
// top, a row opened into the rows of the tables that name it, as a row is
// opened in the table view (`within.tsx`). Nothing is declared for it but
// the fields that name, and no file moves for it.
//
// Which table a table hangs under is its first field that names another
// table the side panel lists (`upOf`). So each table is in one place in the
// tree: a day that names its week and its month by two fields is under the
// week. A table naming the board, or mockups, or one that sits beside
// another (`sits.ts`), is not under it: those are drawn their own way.
// This holds nothing of the page, so that its tests can read it.

import { folderOf } from './library.ts';
import type { Field } from './table.ts';
import { titled } from './table.ts';

/** As much of a table as this goes by. */
export interface Linked {
  name: string;
  store: string;
  at?: string | null;
  fields: Field[];
}

/** The table a table hangs under, and the field of its own that names that table's records. */
export interface Up {
  table: string;
  field: string;
}

/** A field that names one record, or several, of another table. */
const naming = (field: Field): boolean => (field.kind === 'record' || field.kind === 'records') && typeof field.of[0] === 'string';

/** The first field of `one` that names records of another table among `listed`, where any does. */
function firstUp(one: Linked, listed: Linked[]): Up | null {
  for (const field of one.fields) {
    if (!naming(field)) continue;
    const of = field.of[0]!;
    if (of !== one.name && listed.some((other) => other.name === of)) return { table: of, field: field.name };
  }
  return null;
}

/**
 * The table `one` hangs under, among the tables the side panel lists
 * (`listed`), and by which field: nothing where it names none of them. Nor
 * where following what each hangs under comes round to it again: tables
 * that name each other would each be inside the other, so neither is taken
 * to be inside anything, and a table that names one of them is under it.
 */
export function upOf(one: Linked, listed: Linked[]): Up | null {
  const first = firstUp(one, listed);
  if (!first) return null;
  // Up and up until a table under nothing, or one passed already: back at this one is a ring it is part of.
  const passed = new Set<string>();
  for (let at: Up | null = first; at && !passed.has(at.table); ) {
    if (at.table === one.name) return null;
    passed.add(at.table);
    const table = listed.find((other) => other.name === at!.table);
    at = table ? firstUp(table, listed) : null;
  }
  return first;
}

/** The tables that hang under the table `name`, each with the field it names that table's records by, by name. */
export function underOf(name: string, listed: Linked[]): (Up & { of: string })[] {
  return listed
    .map((one) => ({ one, up: upOf(one, listed) }))
    .filter(({ up }) => up?.table === name)
    .map(({ one, up }) => ({ table: one.name, field: up!.field, of: name }))
    .sort((a, b) => a.table.localeCompare(b.table));
}

/**
 * Whether `name` hangs beside the table the tree goes down by: under a table that hangs more than one, and hanging
 * nothing itself (a month's goals beside its weeks). Such a table is linked to the tree rather than a level of it: it is
 * a line of its own under each row it names (`Beside`, `views/relatedtree.tsx`), and said "(linked)" among the tree's
 * tables (the owner, 2026-12-06, card 1021).
 */
export function isBeside(name: string, listed: Linked[]): boolean {
  const one = listed.find((each) => each.name === name);
  const up = one ? upOf(one, listed) : null;
  return up !== null && underOf(up.table, listed).length > 1 && underOf(name, listed).length === 0;
}

/** Whether a table hangs under another, and so is no line of its own at the top of its project. */
export function isUnder(one: Linked, listed: Linked[]): boolean {
  return upOf(one, listed) !== null;
}

/** Every table of the tree whose top is `top`: it first, then each under it, depth first. */
export function treeOf(top: string, listed: Linked[]): string[] {
  const all = [top];
  for (let at = 0; at < all.length; at++) {
    for (const under of underOf(all[at]!, listed)) if (!all.includes(under.table)) all.push(under.table);
  }
  return all;
}

/**
 * What a tree is called in the side panel: the folder its tables' files
 * are kept in together, where each of them is kept in a folder of its own
 * inside one folder (`notes/years`, `notes/days`: Notes); otherwise
 * nothing, and the line says what its top table is called. A table alone,
 * with nothing under it, is no tree. A table linked beside the levels (a
 * month's goals) is left out of it: the tree is still called Notes.
 */
export function treeCalled(top: string, listed: Linked[]): string | null {
  // A table linked beside the levels (`isBeside`) is not one of them, and says nothing of where they are kept.
  const names = treeOf(top, listed).filter((name) => name === top || !isBeside(name, listed));
  if (names.length < 2) return null;
  const folders = names.map((name) => {
    const table = listed.find((one) => one.name === name);
    if (!table) return null;
    if (table.store === 'documents' || table.store === 'mockups') return folderOf(table);
    return table.store === 'files' ? table.name : null;
  });
  if (folders.some((folder) => !folder)) return null;
  const within = folders.map((folder) => folder!.split('/').filter(Boolean).slice(0, -1));
  const shared: string[] = [];
  for (let at = 0; within.every((parts) => at < parts.length && parts[at] === within[0]![at]); at++) shared.push(within[0]![at]!);
  const last = shared.at(-1);
  return last ? titled(last) : null;
}

/** What one record of a table is called, for **+ New**: `quarter`, of `quarters`. */
export function oneCalled(name: string): string {
  return name.endsWith('s') && name.length > 1 ? name.slice(0, -1) : `one of ${name}`;
}

/** The fold a node of a project's tree is kept under: the tree itself (`id` nothing), or one of its records. */
export function nodeFold(project: string, top: string, id?: string): string {
  return id ? `related:${project}:${top}:${id}` : `related:${project}:${top}`;
}
