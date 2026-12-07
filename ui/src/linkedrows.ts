// The rows a link of a page is (card 1048): asked of the daemon (`GET /api/pages/{id}/rowed`), which answers only rows
// of tables the reader may read whose text is the link word for word, and what the drawer shows of them, decided
// without drawing anything (`views/linkedrow.tsx` draws it), so that its cases can read it (`linkedrows.test.ts`).

import { call } from './api.ts';
import type { Field, Row } from './table.ts';

/** One row a link is: its table, and the text of it that holds the address. */
export interface Linked {
  table: string;
  field: string;
  row: Row;
}

/** What the daemon answers: the page's project, the rows, and whether there are more than it answered. */
export interface LinkedRows {
  project: string | null;
  url: string;
  rows: Linked[];
  more: boolean;
}

/** The rows the link `url` of the page `page` is, as the reader may read them. */
export function linkedRows(page: string, url: string): Promise<LinkedRows> {
  return call<LinkedRows>('GET', `/pages/${encodeURIComponent(page)}/rowed?url=${encodeURIComponent(url)}`);
}

/**
 * What the drawer shows: nothing where the link is no row's; the row's fields where it is one row's; and where it is
 * several rows', of one table or more, only that it is, each named, and none of their fields, so that nothing is set on
 * a row chosen for the reader.
 */
export function linkedShown(found: LinkedRows | null): 'none' | 'one' | 'several' {
  if (!found || found.rows.length === 0) return 'none';
  return found.rows.length === 1 && !found.more ? 'one' : 'several';
}

/** What is said where a link is several rows'. */
export function severalSaid(found: LinkedRows): string {
  const tables = new Set(found.rows.map((one) => one.table)).size;
  const count = `${found.rows.length}${found.more ? ' or more' : ''}`;
  return `This link is in ${count} rows${tables > 1 ? ` of ${tables} tables` : ''}. Open the one to change.`;
}

/** The fields shown of the row the link is: all but the text that is the link, what is called the row's name, and what holds nothing or is written as a page. */
export function shownFields(fields: Field[], linked: Pick<Linked, 'field'>, title: string | null): Field[] {
  return fields.filter((field) => field.name !== linked.field && field.name !== title && field.kind !== 'button' && field.kind !== 'document' && !field.stamp);
}

/** Whether what was read again differs from what is shown: other rows, or one of them written since, which is drawn again from what is kept now. */
export function otherRows(was: LinkedRows | null, now: LinkedRows): boolean {
  const said = (found: LinkedRows | null) => (found?.rows ?? []).map((one) => `${one.table}:${one.row.id}:${one.row.updated}`).join(' ') + (found?.more ? ' more' : '');
  return said(was) !== said(now);
}
