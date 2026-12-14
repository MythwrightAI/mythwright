// A row opened in place under the row it names (card 1185; the owner, of a product whose listings were each a name
// alone): which of its fields it shows and in what order, and what the reader has open, kept in their browser.
//
// What shows is what a view of its table shows: the view the table is first drawn with, as the reader has it (their
// own changes to it among it), unless the section it is listed in was set to another of its views. So a person says
// which fields show by changing that view, as anywhere, and nothing else keeps a list of them. The field by which it
// names the row it is under is left out: it would only say that row again.
//
// Functions of plain values, with their cases (`linkedopen.test.ts`).

import { asDrafted, isPrivate } from './drafts.ts';
import { banded } from './groups.ts';
import { columns, filled, knownFields, leftOut, offered, said, titleField } from './table.ts';
import type { Field, Group, Row, View } from './table.ts';

/** What of a table is read to open one of its rows in place. */
export interface Opening {
  name: string;
  fields: Field[];
  views: View[];
  drafts?: View[];
  order_chosen?: string[] | null;
  groups?: Group[] | null;
  store?: string;
}

/** A document's own words and where its file is are its page, not its properties (`docprops.ts`). */
const OF_THE_FILE = ['body', 'path'];

/**
 * The views of a table a section may show its rows by, as its page offers them: its own look first where it keeps no
 * view everybody sees, each as the reader changed it where they did.
 */
export function viewsOf(table: Opening): View[] {
  const own = table.views.some((one) => !isPrivate(one)) ? table.views : [{ name: table.name, kind: 'table', by: null }, ...table.views];
  return offered(asDrafted(own, table.drafts));
}

/** The view a section shows its rows by: the one the reader chose for it while it is there, else the table's first. */
export function viewOf(table: Opening, chosen: string | null | undefined): View {
  const all = viewsOf(table);
  return all.find((one) => one.name === chosen) ?? all[0]!;
}

/**
 * The fields a row opened in place shows, in the order `view` stands its columns: what it leaves out left out, what
 * its table keeps for itself, a document's text and place, and the field `by` it names the row it is under. What its
 * line says it by is said there already (card 1186), and a button, words written as a page, and what every row has
 * (when it was made, by whom) are its drawer's: none of them is shown in place.
 */
export function fieldsOf(table: Opening, view: View, by?: string): Field[] {
  const all = filled(columns(table.fields, table.order_chosen));
  const out = new Set(leftOut(view, all));
  const shown = all.filter((field) => !out.has(field.name) && field.name !== by && !(table.store === 'documents' && OF_THE_FILE.includes(field.name)));
  // Put in their order with what the row is known by among them, as its table stands them, and only then left out.
  const known = new Set(knownFields(table.fields));
  return banded(shown, table.groups, view.columns)
    .flatMap((band) => band.fields)
    .filter((field) => !known.has(field.name) && field.kind !== 'button' && field.kind !== 'document' && !field.stamp);
}

/**
 * What a closed line says of its row after what it is called (card 1186): its title, faint, where it has one that is
 * not what the line says already; its first line alone. Nothing otherwise.
 */
export function hintOf(row: Row, fields: Field[], words: string): string {
  const known = knownFields(fields);
  const title = fields.find((field) => field.name === 'title' && field.kind === 'text') ?? titleField(fields);
  if (!title || known.includes(title.name)) return '';
  const hint = said(row.data[title.name]).split('\n')[0]!.trim();
  return hint === '' || words.includes(hint) ? '' : hint;
}

/** Where what the reader has open in place is kept in their browser. */
export const OPEN_KEPT = 'client.within.opened';
/** How many are kept at most: the oldest opened is let go of first. */
export const MOST_OPEN = 400;

/** What one row opened in place is kept as: the row it is under, the section, the row. */
export function openKey(under: string, table: string, by: string, id: string): string {
  return `${under} ${table}.${by} ${id}`;
}

/** What was kept, as a list of keys: anything else kept there is nothing. */
export function openRead(saved: string | null | undefined): string[] {
  try {
    const read: unknown = JSON.parse(saved ?? '[]');
    return Array.isArray(read) ? read.filter((one): one is string => typeof one === 'string') : [];
  } catch {
    return [];
  }
}

/** The keys with `key` opened where it was not, closed where it was; the newest last, no more than `most`. */
export function openToggled(kept: readonly string[], key: string, most: number = MOST_OPEN): string[] {
  if (kept.includes(key)) return kept.filter((one) => one !== key);
  return [...kept, key].slice(-most);
}

/** Where the view a section shows its rows by is kept in the reader's browser: by the table and the field that names. */
export function viewKept(project: string, table: string, by: string): string {
  return `client.within.view.${project}.${table}.${by}`;
}
