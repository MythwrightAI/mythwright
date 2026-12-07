// What a document's properties are, at the top of its page in Write, as
// Notion has a page's: decided without drawing anything (`views/docprops.tsx`
// draws them). Which fields are properties, what a list of tags offers to
// choose from, whether one is empty, and why the reader may not change one.

import type { Collection } from './api.ts';
import { covers } from './holds.ts';
import type { Field, Row } from './table.ts';

/** The fields that are the file itself, and so no property of it. */
export const OF_THE_FILE = ['title', 'body', 'path'];

/** The fields a document of `library` shows as its properties, in the order they are declared. */
export function propsOf(fields: Field[]): Field[] {
  return fields.filter((field) => !OF_THE_FILE.includes(field.name) && !field.hidden);
}

/** Whether a property says nothing: what is drawn as Empty. */
export function isEmpty(value: unknown): boolean {
  return value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0);
}

/**
 * What a list or a choice offers to choose from: what it declares, then
 * everything the library's documents hold there already (its tags), each
 * once and in the order of the words. A choice offers only what it declares.
 */
export function offeredFor(field: Field, rows: Row[]): string[] {
  if (field.kind !== 'list') return field.of;
  const held = rows.flatMap((row) => {
    const value = row.data[field.name];
    return Array.isArray(value) ? value.map(String) : [];
  });
  const more = [...new Set(held)].filter((one) => !field.of.includes(one)).sort((a, b) => a.localeCompare(b, undefined, { numeric: true }));
  return [...field.of, ...more];
}

/**
 * Why the reader may not change a document's properties, or `null` where
 * they may: changing a record takes `records:write`, and what the library
 * takes beside it; and nothing is changed while the page has changes
 * nobody saved, which the file would be written under.
 */
export function closedWhy(scopes: string[], library: Pick<Collection, 'takes'>, dirty: boolean, noun: 'document' | 'row' = 'document'): string | null {
  if (!covers(scopes, 'records:write')) return `Changing a ${noun} takes records:write, which you do not hold.`;
  if (library.takes && !covers(scopes, library.takes)) return `Changing a ${noun} of this ${noun === 'row' ? 'table' : 'library'} takes ${library.takes}, which you do not hold.`;
  if (dirty) return 'Save the document first: this may be written into its file, under what is not saved yet.';
  return null;
}

/** What a property is said to be kept by, for whoever points at it. */
export function keptWhere(field: Field, library: Pick<Collection, 'fields_kept'>): string {
  if (field.name === 'public' && field.kind === 'flag') return 'Said by the file: a first line <!-- public -->, which a repository does not show.';
  return library.fields_kept === 'beside' ? 'Kept beside the file, in the factory: nothing is written into the file for it.' : 'Kept in the settings at the head of the file.';
}
