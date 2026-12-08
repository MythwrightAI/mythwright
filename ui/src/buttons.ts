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

/** How a button is drawn: its words, its icon alone (its words its tip and its name), or both. */
export type Shows = 'words' | 'icon' | 'both';

/** What a press does, as the daemon keeps it: what it opens and where, or what it does; and how it is drawn. */
export interface Button {
  label?: string;
  open?: Opens | string;
  field?: string;
  link?: string;
  in?: Within | string;
  do?: Step;
  /** The icon it is drawn with, by its name. */
  icon?: string;
  shows?: Shows | string;
  /** Its other face, on a row whose column `field` says one of `is`: other words and another icon (`typed::button::Face`). */
  face?: Face;
}

/** The other face of a button: shown on a row whose column `field` says one of `is`. */
export interface Face {
  field: string;
  is: string[];
  label: string;
  icon?: string;
}

/** How each is offered, in order (card 882: "icon buttons preferably but I guess we shouldn't force a user to pick that"). */
export const SHOWN: { shows: Shows; says: string }[] = [
  { shows: 'words', says: 'Words' },
  { shows: 'icon', says: 'Icon' },
  { shows: 'both', says: 'Both' },
];

/** The most buttons one column holds (`typed::button::MOST`). */
export const MOST = 6;

export const KIND = 'button';

/** The name of the client's own gear among a button's icons (`signs.gear`), which no icon of the set is called. */
export const GEAR = 'gear';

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

/** A column's buttons, in the order they stand in each cell: one or several, the usual where nothing is said. */
export function buttonsOf(field: Pick<Field, 'button'>): Button[] {
  const said = field.button;
  if (Array.isArray(said)) return said.length > 0 ? said : [USUAL];
  return [said ?? USUAL];
}

/** How a column's buttons are kept: one as itself, several as a list of them, as the daemon writes them. */
export const keptAs = (all: Button[]): Button | Button[] => (all.length === 1 ? all[0]! : all);

/** What pressing a button does (the first of its column's, or the `which`th counted from 1): as it says, else the usual. */
export const pressOf = (field: Field, which = 1): Button => buttonsOf(field)[which - 1] ?? USUAL;

/** The words on a button: as it says, else its column's heading. */
export const buttonCalled = (field: Field, which = 1): string => pressOf(field, which).label?.trim() || heading(field);

/**
 * The face a button shows for a row: its own, or its other one where the column the face goes by says one of what it
 * names (a list where any of its things does). What a press does is the same either way.
 */
export function facing(button: Button, data: Record<string, unknown>): Button {
  const face = button.face;
  if (!face) return button;
  const value = data[face.field];
  const said = (Array.isArray(value) ? value : [value]).filter((one) => one !== null && one !== undefined).map(String);
  return said.some((one) => face.is.includes(one)) ? { ...button, label: face.label, icon: face.icon || button.icon } : button;
}

/** How a button is drawn: an icon only where it names one. */
export function shownAs(button: Button): Shows {
  if (!button.icon) return 'words';
  return button.shows === 'icon' || button.shows === 'both' ? button.shows : 'words';
}

/**
 * How wide a column of buttons is, as the style sheet works it out: each button of words as wide as a column of one
 * always was (`--button-w`, less the cell's room), each icon alone as wide as an icon button, a little room between them;
 * and where its heading is shown, never narrower than that heading's word wants (`--button-head`), so a column of two
 * icons is not headed "Ac…". One whose heading is hidden (`unheaded`) is as narrow as its buttons.
 */
export function columnWidth(all: Button[], headed = true): string {
  const icons = all.filter((one) => shownAs(one) === 'icon').length;
  const words = all.length - icons;
  const buttons = `calc(var(--button-pad) + ${words} * (var(--button-w) - var(--button-pad)) + ${icons} * var(--button-icon) + ${all.length - 1} * var(--button-gap))`;
  return headed ? `max(var(--button-head), ${buttons})` : buttons;
}

/** Where each button column stands from the right edge: the widths of those after it, as the style sheet adds them. */
export function heldAt(columns: { buttons: Button[]; headed: boolean }[]): string[] {
  return columns.map((_, at) => {
    const after = columns.slice(at + 1).map((one) => columnWidth(one.buttons, one.headed));
    return after.length === 0 ? '0px' : `calc(${after.join(' + ')})`;
  });
}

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
export function opening(field: Field, data: Record<string, unknown>, fields: Field[], project: string | undefined, projects: readonly { id: string; path: string }[], which = 1): Opening {
  const button = pressOf(field, which);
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

/** Presses a button that does something, for a row (of a column of several, the `which`th): done as whoever presses it. */
export function press(record: string, field: string, which = 1): Promise<{ record: string; field: string; did: Record<string, unknown> }> {
  const at = `/records/${encodeURIComponent(record)}/press/${encodeURIComponent(field)}`;
  return call('POST', which === 1 ? at : `${at}/${which}`, {});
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
