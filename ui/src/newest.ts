// A pin of the newest row of a table by one of its dates (card 1017): the
// daily note pinned once, and then whichever day is the latest, with nothing
// kept again as days are added. What it is and how it is said, with nothing
// of the page in it; what reads its row and opens it is `newestread.ts`.
//
// It is kept with the account's other pins, as an address that names the
// table and the date (`/newest/<project>/<table>/<field>`, `tab.ts`), so an
// arrangement kept before reads as it did and the daemon checks it as the
// text it checks every pin as. Which row it is, is read and never kept: the
// one row of the table sorted by that date, latest first (rows that say no
// date are last either way), as the reader may read it.

import type { Collection } from './api.ts';
import { tableCalled } from './called.ts';
import { calledOf } from './cardtabs.ts';
import { titleOf } from './library.ts';
import type { Asked } from './rowsapi.ts';
import type { Row } from './table.ts';
import { knownBy } from './table.ts';
import type { Tab } from './tab.ts';

export type Newest = Extract<Tab, { kind: 'newest' }>;

/** What a table is called beside its name, where it is. */
type Named = { title?: string | null; title_chosen?: string | null };

/** Which row a pin of the newest is, as far as was read: the row, none where the table has none yet, or that its rows may not be read. */
export type Found = { row: Row | null } | 'refused';

/** The tables a pin of the newest may be of: a library of documents, or any other table but a board and mockups. */
export const canPinNewest = (table: Pick<Collection, 'name' | 'store'>): boolean => table.name !== 'board' && table.store !== 'mockups';

/** The fields of `table` a pin of its newest row may go by: its dates, in the order it declares them. */
export function datesOf(table: Pick<Collection, 'fields' | 'name' | 'store'>): string[] {
  return canPinNewest(table) ? table.fields.filter((field) => field.kind === 'date').map((field) => field.name) : [];
}

/** The pin of the newest row of `table` of `project` by `by`. */
export const newestOf = (project: string, table: string, by: string): Newest => ({ kind: 'newest', project, name: table, by });

/** What a table's page is asked for the newest row: one row, by the date, latest first. */
export const askedFor = (pin: Newest): Asked => ({ sort: { field: pin.by, down: true }, limit: 1 });

/** What its page's menu calls the line that pins its newest row by `by`, or takes that pin away; the date is said where it has more than one. */
export function pinNewestLabel(table: Pick<Collection, 'fields'>, by: string, pinned: boolean, several: boolean): string {
  const field = table.fields.find((one) => one.name === by);
  const said = several ? ` by ${field ? calledOf(field) : by}` : '';
  return `${pinned ? 'Unpin' : 'Pin'} the newest${said}`;
}

/** What a row of `table` is called on the pin's line: a document by its title, any other row as its table knows it. */
export function rowTitle(table: Pick<Collection, 'fields' | 'store'>, row: Row): string {
  return table.store === 'documents' ? titleOf(row) : knownBy(row, table.fields);
}

/** What the pin's line says: the newest row's title; before it is read, or where the table has none yet, what it is the newest of. */
export function newestTitle(pin: Newest, table: (Pick<Collection, 'fields' | 'store' | 'name'> & Named) | undefined, found: Found | undefined): string {
  const called = tableCalled(table ?? { name: pin.name });
  if (found && found !== 'refused' && found.row && table) return rowTitle(table, found.row);
  if (found && found !== 'refused' && !found.row) return `${called}: none yet`;
  return `Newest of ${called}`;
}

/** What is said of the pin to whoever points at its line. */
export function newestSaid(pin: Newest, table: (Pick<Collection, 'fields' | 'name'> & Named) | undefined): string {
  const field = table?.fields.find((one) => one.name === pin.by);
  return `The newest of ${tableCalled(table ?? { name: pin.name })} by ${field ? calledOf(field) : pin.by}: it moves to a later one as it is added`;
}

/** What may have changed which row is a table's newest: a row added, changed or taken away, and a library's files written. */
export const CHANGES = ['record.created', 'record.updated', 'record.removed', 'collection.ensured', 'collection.fields', 'project.file.changed', 'project.rescanned'];

/** Whether an event of `topic` saying `data` may have changed which row is `pin`'s: one of its table, or of its project that names no table. */
export function touches(pin: Newest, topic: string, data: { project?: unknown; collection?: unknown; name?: unknown } | null | undefined): boolean {
  if (!CHANGES.includes(topic) || data?.project !== pin.project) return false;
  // A row's event names its table as `collection`, a table's own as `name`.
  const of = typeof data.collection === 'string' ? data.collection : topic.startsWith('collection.') && typeof data.name === 'string' ? data.name : null;
  return of !== null ? of === pin.name : topic.startsWith('project.');
}
