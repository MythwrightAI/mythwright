// Which rows of a table a person chose, to act on together (card 1091),
// as Notion chooses them: a box at each row's start, Shift with a press
// choosing a run from the row chosen last, Ctrl or Cmd adding or taking
// one, the head's box every row the view shows, Escape letting go.
//
// The head's box chooses every row the view shows, not only the window of
// them drawn (a table is read a window at a time, `window.ts`): it is kept
// as `every`, with the rows let go of since in `ids`, and read row by row
// only once something is done to them (`views/rowschoose.tsx`). Plain values and
// pure functions, with their cases (`rowschosen.test.ts`).

import { cellOf, written } from './csv.ts';
import { heading } from './table.ts';
import type { Field, Row } from './table.ts';

/** The row a run is chosen from: by its id, the band it is in (by its key) and where it stands there. */
export interface Anchor {
  id: string;
  key: string;
  rank: number;
}

/** The rows chosen: those in `ids`; or, with `every`, every row the view shows but those in `ids`. */
export interface Chosen {
  every: boolean;
  ids: string[];
  anchor: Anchor | null;
}

export const NONE: Chosen = { every: false, ids: [], anchor: null };

/** Every row the view shows. */
export const EVERY: Chosen = { every: true, ids: [], anchor: null };

/** Whether the row `id` is chosen. */
export function has(chosen: Chosen, id: string): boolean {
  return chosen.every !== chosen.ids.includes(id);
}

/** How many rows are chosen, of a view that shows `shown`. */
export function count(chosen: Chosen, shown: number): number {
  return chosen.every ? Math.max(0, shown - chosen.ids.length) : chosen.ids.length;
}

/** What the head's box says: none chosen, some, or every row the view shows. */
export function headOf(chosen: Chosen, shown: number): 'none' | 'some' | 'all' {
  const many = count(chosen, shown);
  if (many === 0) return 'none';
  return many >= shown ? 'all' : 'some';
}

/** The head's box pressed: every row where not every row is chosen, and none where every one is. */
export function headPressed(chosen: Chosen, shown: number): Chosen {
  return headOf(chosen, shown) === 'all' ? NONE : EVERY;
}

/** The row `at` chosen where it was not and let go of where it was, and a run begun from it. */
export function flip(chosen: Chosen, at: Anchor): Chosen {
  const ids = chosen.ids.includes(at.id) ? chosen.ids.filter((one) => one !== at.id) : [...chosen.ids, at.id];
  return { ...chosen, ids, anchor: at };
}

/** Each of `ids` chosen, those chosen already staying so: a run, from the row it began at to the one pressed. */
export function chooseAll(chosen: Chosen, ids: string[]): Chosen {
  // Chosen are those not let go of, where every row was chosen; those named where some were.
  const next = chosen.every ? chosen.ids.filter((one) => !ids.includes(one)) : [...chosen.ids, ...ids.filter((one) => !chosen.ids.includes(one))];
  return { ...chosen, ids: next };
}

/**
 * The ranks a run covers, from where it began to `to`, in one band: none
 * where there is nothing to run from there (nothing chosen yet, or it
 * began in another band), and then the press chooses that row alone.
 */
export function runOf(chosen: Chosen, to: Anchor): { from: number; to: number } | null {
  const from = chosen.anchor;
  if (!from || from.key !== to.key) return null;
  return { from: Math.min(from.rank, to.rank), to: Math.max(from.rank, to.rank) };
}

/** The rows gone from the table let go of: nothing that is no longer there stays chosen. */
export function without(chosen: Chosen, gone: string[]): Chosen {
  if (chosen.every || !chosen.ids.some((one) => gone.includes(one))) return chosen;
  const ids = chosen.ids.filter((one) => !gone.includes(one));
  return { ...chosen, ids, anchor: chosen.anchor && gone.includes(chosen.anchor.id) ? null : chosen.anchor };
}

/** A cell's words on one line of text: what breaks a line or a column is a space. */
const flat = (words: string) => words.replace(/[\t\r\n]+/g, ' ');

/**
 * Rows as text to paste: a line of the columns' heads, then a line a row,
 * each cell after a tab, as a spreadsheet takes them in; every column a
 * CSV writes, each cell as the CSV writes it.
 */
export function asText(fields: Field[], rows: Row[]): string {
  const of = written(fields);
  const lines = [of.map((field) => flat(heading(field))), ...rows.map((row) => of.map((field) => flat(cellOf(field, row.data[field.name]))))];
  return lines.map((line) => line.join('\t')).join('\n') + '\n';
}

/** What the bar says of how many rows are chosen. */
export function chosenSaid(many: number, one: string, several: string): string {
  return `${many.toLocaleString()} ${many === 1 ? one : several} chosen`;
}
