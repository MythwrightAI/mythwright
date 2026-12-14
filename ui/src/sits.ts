// A table that sits beside another.
//
// A table may say it sits beside another of its project (`beside`, where
// its blueprint declares it), and which of its own fields says what of
// that table a row is about (`about`): a fleet's `stages` sit beside the
// `board`, each row about one of its columns. That is how the table is
// shown and nothing else: it is reached from the page of the table it
// sits beside, and is no line of its own under the project. The client
// knows nothing of what such a table is of; it knows that one sits beside
// another. This holds nothing of the page, so that its tests can read it.

import { knownBy, said } from './table.ts';
import type { Field, Row, Sits } from './table.ts';

/** As much of a table as this goes by. */
export interface Sitting extends Sits {
  name: string;
  fields: Field[];
}

/**
 * The table `one` sits beside, of the tables its project has; nothing
 * where it says none, or names one that is not there, which is to sit
 * beside nothing. Nor where following what each sits beside comes round
 * to a table already passed: tables that sit beside each other would
 * each be reached only from the other, so neither is taken at its word.
 */
export function sitsBeside(one: Sitting, all: Sitting[]): string | null {
  const beside = (table: Sitting) => all.find((other) => other.name === table.beside && other.name !== table.name);
  const first = beside(one);
  if (!first) return null;
  const passed = new Set([one.name]);
  for (let at: Sitting | undefined = first; at; at = beside(at)) {
    if (passed.has(at.name)) return null;
    passed.add(at.name);
  }
  return first.name;
}

/**
 * The models of a project's settings that are tables (`typed::models`): such a table sits beside the project's board
 * so as to be no line of its own under the project, and is no table of the board's either. It is reached as the
 * setting it is (Visuals picked as a page is written: the palette, Search, the drawer's Visual, `mw settings`; What
 * its commands are shown: `mw settings` and its `commands` file, `mw record`; a table's automations: the table's
 * Automations, `mw record`; its pipelines that fill a table, `fills`: the project's Pipelines line and page, `mw
 * pipeline`, its pipelines settings file).
 *
 * Held by its model and not by what it sits beside, so that it is no line of its own in a project with no board
 * either, where `beside: "board"` names nothing and a table is shown as any table is (card 1190: Pipelines that fill
 * stood beside Pipelines in a project made with no fleet). Every such table there is now is held, with nothing
 * declared again.
 */
export const SETTINGS: readonly string[] = ['page-visuals', 'command-wall', 'automation', 'fill'];

/** Whether a table is no line of its own under its project: it sits beside another, or is a setting, whether or not its project has a board. */
export function sitsApart(one: Sitting, all: Sitting[]): boolean {
  return sitsBeside(one, all) !== null || SETTINGS.includes(one.model ?? '');
}

/** The tables that sit beside the one called `name`, by name: a project's setting none of them. */
export function besideOf<T extends Sitting>(name: string, all: T[]): T[] {
  return all.filter((one) => sitsBeside(one, all) === name && !SETTINGS.includes(one.model ?? '')).sort((a, b) => a.name.localeCompare(b.name));
}

/** A table that sits beside another, with its rows; `null` until they have been read. */
export interface Sat<T extends Sitting = Sitting> {
  table: T;
  rows: Row[] | null;
}

/**
 * What a row of a table that says `about` is about: what that field of
 * the row says, and where it says nothing, what the row is called. A
 * table that says no `about` has rows that are about nothing.
 */
export function aboutOf(table: Sitting, row: Row): string {
  if (!table.about || !table.fields.some((field) => field.name === table.about)) return '';
  return said(row.data[table.about]).trim() || knownBy(row, table.fields);
}

/** A row that is about something, of which table, and what it is called. */
export interface About {
  table: string;
  row: Row;
  called: string;
}

/** The rows of the tables beside one that are about `what` (a column of it), a table at a time, in the order of their rows. */
export function aboutThis(sat: Sat[], what: string): About[] {
  return sat.flatMap(({ table, rows }) =>
    (rows ?? [])
      .filter((row) => what !== '' && aboutOf(table, row) === what)
      .sort((a, b) => a.position - b.position || a.number - b.number)
      .map((row) => ({ table: table.name, row, called: knownBy(row, table.fields) })),
  );
}

/** Words that end in `s` and are no plural of anything a record could be called. */
const NO_PLURAL = ['news', 'series', 'species'];

/**
 * What one record of a table is called, by the English its name is
 * written in: `entry` of `entries`, `box` of `boxes`, `agent` of `agents`;
 * and `row` where its name says nothing of one (`staff`, `status`,
 * `news`), never a word made up by dropping a letter (`entrie`).
 */
export function oneOf(name: string): string {
  if (name.length < 3 || !name.endsWith('s') || NO_PLURAL.includes(name) || /(ss|us|is)$/.test(name)) return 'row';
  if (name.endsWith('ies')) return `${name.slice(0, -3)}y`;
  if (/(sses|tuses|ches|shes|xes|zzes)$/.test(name)) return name.slice(0, -2);
  return name.slice(0, -1);
}

/** As much of a table as what its rows are called goes by: its name, and what it is called for people. */
export type Called = string | { name: string; title?: string | null; title_chosen?: string | null; setting?: string | null };

/** The last word of a table's name or of what it is called, as a word for its rows is looked for in it: `runs` of `test-runs`. */
function lastWord(said: string): string {
  return said.trim().split(/[\s_-]+/).at(-1)?.toLowerCase() ?? '';
}

/**
 * What one of a table's rows is called and what several are, by a plural its own words end in: the last word of what
 * the table is called for people where that is a plural (`A/B attempts`: an attempt, attempts), and else the last word
 * of its name (`entries`: an entry, entries; `test-runs`: a run, runs); `row` and `rows` where neither ends in one
 * (`staff`, `Our status`, `bugs-found`). A word is never made plural here: a title that ends in a word for one
 * (`Test run`, `Lunch box`) goes by its name, and one that ends in no noun at all (`Bugs found`, card 1291: the owner
 * read `373 founds`) is rows. No table declares a word for its rows of its own; this is what its words say.
 *
 * `project` is what the table's project is known and called by (its id, its name): a word for a row that would only
 * repeat it says nothing of one, and they are rows (card 1112: a table called nephilim in Nephilim said `1 nephilim`
 * and `+ New nephilim`).
 */
export function rowWords(table: Called, project: readonly string[] = []): { one: string; many: string } {
  const name = typeof table === 'string' ? table : table.name;
  const repeats = (word: string) => project.some((one) => one.trim().toLowerCase() === word);
  // The team is called Team for people (card 1050), a word for all of it and none of its rows: its rows keep their own name's words.
  const team = typeof table !== 'string' && table.setting === 'team' && !table.title_chosen;
  const called = typeof table === 'string' || team ? null : table.title_chosen || table.title || null;
  // Called only what its project is called (all of it, or its last word), it is called nothing of its rows.
  const titled = called !== null && !repeats(called.trim().toLowerCase()) ? lastWord(called) : '';
  for (const word of [titled, lastWord(name)]) {
    if (!/^[a-z]+$/.test(word) || repeats(word)) continue;
    const one = oneOf(word);
    if (one !== 'row' && !repeats(one)) return { one, many: word };
  }
  return { one: 'row', many: 'rows' };
}

/**
 * What a table's New button says (card 885, Notion's New): `New`, whatever its rows are called (card 1313, the owner,
 * on LifeOS's Tasks, which said `New task`). What it makes is in its name (`newNamed`).
 */
export function newSaid(): string {
  return 'New';
}

/**
 * What a table's New button is called where it is read out or pointed at: named after one of its rows (`New build`,
 * `New document`, `New row` where a row is all it is called), so that a screen reader and a hover say what it makes.
 */
export function newNamed(one: string): string {
  return `New ${one}`;
}

/** How many rows a table has, in its own words: `3 agents`, `1 stage`, `4 attempts`, `no segments yet`; nothing until they are read. */
export function counted(table: Called, rows: Row[] | null, project: readonly string[] = []): string {
  if (rows === null) return '';
  const { one, many } = rowWords(table, project);
  if (rows.length === 0) return `no ${many} yet`;
  return `${rows.length} ${rows.length === 1 ? one : many}`;
}
