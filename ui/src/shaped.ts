// Asking the daemon to change a table's columns, for everybody who
// opens the table (`added.ts` says what each is; `studio::added` holds
// it). Each answers with the table as it then is.

import type { Place } from './added.ts';
import type { Spot } from './placed.ts';
import type { Button } from './buttons.ts';
import type { ChartSaid } from './table.ts';
import { call } from './api.ts';
import type { Collection } from './api.ts';

const part = encodeURIComponent;
const at = (project: string, table: string, field?: string) => `/collections/${part(project)}/${part(table)}/fields${field === undefined ? '' : `/${part(field)}`}`;

/** A column to add: what it is called and holds, or the column it is a copy of; and where it stands in a view. */
export interface Asked {
  label?: string;
  kind?: string;
  of?: string[];
  like?: string;
  place?: Place;
  /** Of a button, what a press does (`buttons.ts`). */
  button?: Button;
}

/** Adds a column. What it is called by everything that reads it comes back with the table. */
export function addColumn(project: string, table: string, asked: Asked): Promise<{ table: Collection; field: string }> {
  return call('POST', at(project, table), asked);
}

/** Calls a column something else, or with nothing what its name reads as. */
export function callColumn(project: string, table: string, field: string, label: string | null): Promise<Collection> {
  return call('PATCH', at(project, table, field), { label });
}

/** Changes what kind of thing a column somebody added holds. */
export function retypeColumn(project: string, table: string, field: string, kind: string, of: string[]): Promise<Collection> {
  return call('PATCH', at(project, table, field), { kind, of });
}

/** Says what a choice offers, in order: the same things in another order, or other things. */
export function offerOptions(project: string, table: string, field: string, of: string[]): Promise<Collection> {
  return call('PATCH', at(project, table, field), { of });
}

/** Calls one thing a choice offers something else; rows that chose it say the new word. */
export function renameOption(project: string, table: string, field: string, from: string, to: string): Promise<Collection> {
  return call('PATCH', at(project, table, field), { rename: { from, to } });
}

/** Gives options of a choice the colours they are drawn in, by the option, or with `null` the one declared again (`hues.ts`). */
export function colourOptions(project: string, table: string, field: string, colours: Record<string, string | null>): Promise<Collection> {
  return call('PATCH', at(project, table, field), { colours });
}

/** What somebody says a column and its options are (`described.ts`): its `description`, and of a choice each option's `descriptions` and `labels`; each words, empty for none, or `null` for as declared. */
export function describeColumn(project: string, table: string, field: string, said: { description?: string | null; descriptions?: Record<string, string | null>; labels?: Record<string, string | null> }): Promise<Collection> {
  return call('PATCH', at(project, table, field), said);
}

/** Takes a column somebody added away, with what the rows hold there. */
export function removeColumn(project: string, table: string, field: string): Promise<Collection> {
  return call('DELETE', at(project, table, field));
}

/** Says whether a column's words name a file (`true`, `false`), or with nothing what its declaration says again. */
export function markFile(project: string, table: string, field: string, file: boolean | null): Promise<Collection> {
  return call('PATCH', at(project, table, field), { file });
}

/** Says whether the rows a relation names show the rows that name them (`shown_on`, card 851). */
export function showOn(project: string, table: string, field: string, on: boolean): Promise<Collection> {
  return call('PATCH', at(project, table, field), { shown_on: on });
}

/** Says the chart the rows that name a row are drawn as there, of a relation shown on it, or with nothing that they are listed (`shown_chart`, card 886). */
export function showChart(project: string, table: string, field: string, chart: ChartSaid | null): Promise<Collection> {
  return call('PATCH', at(project, table, field), { shown_chart: chart });
}

/** Turns a table's dependencies on: two columns, Blocked by and Blocking, each the other's reverse (`blocked.ts`). */
export function turnOnDependencies(project: string, table: string): Promise<{ table: Collection; field: string }> {
  return call('POST', at(project, table), { kind: 'dependencies' });
}

/** Says what moving a blocked card to Doing does, of a board's dependency `field`. */
export function startBlocked(project: string, table: string, field: string, start: string): Promise<Collection> {
  return call('PATCH', at(project, table, field), { blocked_start: start });
}

/** Says what a press of a button somebody added does: of each of its column's, where it holds several. */
export function pressButton(project: string, table: string, field: string, button: Button | Button[]): Promise<Collection> {
  return call('PATCH', at(project, table, field), { button });
}

/** Puts a column just after another or before them all, for everybody (card 1138), said of the order the reader sees (`placed.ts`). */
export function placeColumn(project: string, table: string, field: string, spot: Spot, standing: string[]): Promise<Collection> {
  return call('PATCH', at(project, table, field), { ...spot, standing });
}
