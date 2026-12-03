// A column that is a button (`typed::button`): it keeps nothing, and is
// pressed from each row. A press opens something (the file a column of the
// row says, the row or page a column names, a web address made from the
// row's cells, or the row itself; in the drawer, in place of the page, or in
// a new tab) or does one of the things an automation does, for that row, as
// whoever pressed it and with what they may do (`/api/records/{id}/press`).
// What a press comes to, what a button is called and where its columns stand
// are here, as functions of plain values with their cases; the cells and the
// drawer are `views/pressed.tsx`, and what a press does is said in
// `views/buttonform.tsx`.

import { call } from './api.ts';
import type { Step } from './automations.ts';
import { opened } from './machinefile.ts';
import type { Tab } from './tab.ts';
import { heading } from './table.ts';
import type { Field } from './table.ts';

/** What a press opens. */
export type Opens = 'file' | 'record' | 'link' | 'row';
/** Where: the drawer, in place of the page, or a new tab. */
export type Within = 'drawer' | 'same' | 'new';

/** What a press does, as the daemon keeps it: what it opens and where, or what it does. */
export interface Button {
  label?: string;
  open?: Opens | string;
  field?: string;
  link?: string;
  in?: Within | string;
  do?: Step;
}

export const KIND = 'button';

/** What one with nothing said does: its row, in the drawer. */
export const USUAL: Button = { open: 'row', in: 'drawer' };

/** What each thing it opens is called, in the order it is offered, with what it needs said. */
export const OPENS: { open: Opens; says: string }[] = [
  { open: 'file', says: 'The file a column says' },
  { open: 'record', says: 'The row or page a column names' },
  { open: 'link', says: 'A web address' },
  { open: 'row', says: 'The row itself' },
];

/** Where each opens, in the order offered. A web page opens in a tab of the browser, never the drawer. */
export const WHERES: { in: Within; says: string }[] = [
  { in: 'drawer', says: 'In the drawer' },
  { in: 'same', says: 'In this tab' },
  { in: 'new', says: 'In a new tab' },
];

export const isButton = (field: { kind: string }) => field.kind === KIND;

/** What pressing a button does: as it says, else the usual. */
export const pressOf = (field: Field): Button => field.button ?? USUAL;

/** The words on a button: as it says, else its column's heading. */
export const buttonCalled = (field: Field): string => pressOf(field).label?.trim() || heading(field);

/** A table's columns as they are drawn: the buttons apart, after the rest, so that they stand at its right edge in that order. */
export function pinned<T extends { kind: string }>(fields: T[]): { rest: T[]; buttons: T[] } {
  return { rest: fields.filter((one) => !isButton(one)), buttons: fields.filter(isButton) };
}

/** The columns a button may open what is said in: words for a file, relations for a row or page. */
export function openedBy(open: Opens | string | undefined, fields: Field[]): Field[] {
  if (open === 'file') return fields.filter((one) => one.kind === 'text');
  if (open === 'record') return fields.filter((one) => one.kind === 'record' || one.kind === 'records');
  return [];
}

/** What one cell says as words, put into a web address. */
function worded(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (Array.isArray(value)) return value.map(worded).join(',');
  return String(value);
}

/**
 * A web address with the row's cells put in it by their headings (or names) in braces, each made safe to stand in an
 * address; a word that names no column is left as it was written.
 */
export function linkOf(link: string, data: Record<string, unknown>, fields: Field[]): string {
  return link.replace(/\{([^{}]+)\}/g, (whole, word: string) => {
    const said = word.trim().toLowerCase();
    const field = fields.find((one) => one.name.toLowerCase() === said || heading(one).toLowerCase() === said);
    return field ? encodeURIComponent(worded(data[field.name])) : whole;
  });
}

/** What a press of a button that opens something comes to, for one row, or why it opens nothing. */
export type Opening =
  | { open: 'machine'; path: string; in: Within }
  | { open: 'tab'; tab: Tab; in: Within }
  | { open: 'named'; ids: string[]; of: string; in: Within }
  | { open: 'row'; in: Within }
  | { open: 'link'; href: string; in: Within }
  | { open: 'nothing'; why: string };

/**
 * What pressing `field` opens for a row: a file of this machine (read as raw text, in the drawer where it is asked
 * there), a project's file, what a relation names, a web address, or the row. Nothing, with why, where the column it
 * goes by says nothing for this row or is gone.
 */
export function opening(field: Field, data: Record<string, unknown>, fields: Field[], project: string | undefined, projects: readonly { id: string; path: string }[]): Opening {
  const button = pressOf(field);
  const within = (button.in as Within) || (button.open === 'link' ? 'new' : 'drawer');
  if (button.open === 'link') {
    const href = linkOf(button.link ?? '', data, fields);
    return /^https?:\/\//.test(href) ? { open: 'link', href, in: within === 'drawer' ? 'new' : within } : { open: 'nothing', why: 'It opens no web address.' };
  }
  if (button.open === 'file' || button.open === 'record') {
    const by = fields.find((one) => one.name === button.field);
    if (!by) return { open: 'nothing', why: `The column it opens what is said in, ${button.field ?? ''}, is gone.` };
    const value = data[by.name];
    if (button.open === 'record') {
      const ids = (Array.isArray(value) ? value : [value]).filter((one): one is string => typeof one === 'string' && one !== '');
      return ids.length > 0 ? { open: 'named', ids, of: by.of[0] ?? '', in: within } : { open: 'nothing', why: `${heading(by)} names nothing for this row.` };
    }
    const words = typeof value === 'string' ? value.trim() : '';
    const tab = words ? opened(words, project, projects) : null;
    if (!tab) return { open: 'nothing', why: `${heading(by)} says no file for this row.` };
    // A file of this machine is read as it is written, raw, wherever it is opened.
    return tab.kind === 'machine' ? { open: 'machine', path: tab.path, in: within } : { open: 'tab', tab, in: within };
  }
  return { open: 'row', in: within };
}

/** Presses a button that does something, for a row: done as whoever presses it. */
export function press(record: string, field: string): Promise<{ record: string; field: string; did: Record<string, unknown> }> {
  return call('POST', `/records/${encodeURIComponent(record)}/press/${encodeURIComponent(field)}`, {});
}

/** What a press of one that does something said back, in a few words for a toast. */
export function doneSaid(button: Button, did: Record<string, unknown>, called: string): string {
  const step = button.do;
  if (!step) return `${called} done.`;
  if (step.do === 'set') return `${called}: set.`;
  if (step.do === 'tell' || step.do === 'ring') {
    const told = Array.isArray(did.told) ? did.told.length : 0;
    return told === 1 ? `${called}: told 1.` : `${called}: told ${told}.`;
  }
  if (step.do === 'ask') return `${called}: asked ${step.agent} in #${String(did.said ?? '')}.`;
  return `${called}: said in #${String(did.said ?? '')}.`;
}
