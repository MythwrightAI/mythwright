// The reader's own changes to the rows of a table read a window at a time,
// drawn over what is read of them until what is read has caught up.
//
// A cell changed in the grid is saved, the daemon says the row changed,
// and the grid asks a moment later how the row now is (`rowsread.ts`,
// `see`) and draws that. Until then the row was drawn as it was read
// before it was changed: the cell went back to what it said, for as long
// as that took (a quarter of a second at the least, longer on a busy
// machine). A change made to the same row meanwhile began from that: a
// cell written into twice in a moment (F2, End, a few words, Enter, and
// again) lost the first, and a cell changed back to what it said before
// was not saved at all, since it seemed to say it already. And a reading
// asked before a save and answered after a later one drew the row as the
// first save left it until it was read again (card 678).
//
// So, as a switch's presses are (`pressed.ts`), each change is held from
// the moment it is made and drawn over the row as read: until its save is
// answered, and then until what is read of the row was written at that
// save or after it (`updated`), or says what it was changed to. A save
// refused lets it go, and the row is drawn as read.

import type { Row } from './table.ts';

/** One field changed by the reader: what it was changed to, which change it was, and when the record was written by its save, once that was answered. */
export interface Change {
  value: unknown;
  nth: number;
  saved: number | null;
}

/** The reader's changes not yet caught up with, by row id and then by field. */
export type Changes = ReadonlyMap<string, ReadonlyMap<string, Change>>;

export const NO_CHANGES: Changes = new Map();

const same = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);

/** The changes with change `nth` of row `id` made: each field it says holds what it was changed to last. */
export function changing(changes: Changes, id: string, fields: Record<string, unknown>, nth: number): Changes {
  const row = new Map(changes.get(id) ?? []);
  for (const [field, value] of Object.entries(fields)) row.set(field, { value, nth, saved: null });
  return new Map(changes).set(id, row);
}

/**
 * The changes once the save of change `nth` of row `id` was answered:
 * with when the record was written by it (its `updated`), or `null` where
 * it was refused, which lets it go. A later change of the same field is
 * still on its way, and stays as it is.
 */
export function answered(changes: Changes, id: string, nth: number, saved: number | null): Changes {
  const was = changes.get(id);
  if (!was || ![...was.values()].some((one) => one.nth === nth)) return changes;
  const row = new Map<string, Change>();
  for (const [field, one] of was) {
    if (one.nth !== nth) row.set(field, one);
    else if (saved !== null) row.set(field, { ...one, saved });
  }
  const next = new Map(changes);
  if (row.size === 0) next.delete(id);
  else next.set(id, row);
  return next;
}

/** Whether what is read of a row has caught up with a change of one of its fields: written at its save or after, or saying what it was changed to. */
export function caughtUp(row: Row, field: string, change: Change): boolean {
  return (change.saved !== null && row.updated >= change.saved) || same(row.data[field], change.value);
}

/** The row as it is drawn: as read, with each change of the reader's it has not caught up with made over it; the row itself where there is none. */
export function drawnOver(row: Row, changes: Changes): Row {
  const mine = changes.get(row.id);
  if (!mine) return row;
  let data: Record<string, unknown> | null = null;
  for (const [field, change] of mine) {
    if (caughtUp(row, field, change)) continue;
    data ??= { ...row.data };
    data[field] = change.value;
  }
  return data ? { ...row, data } : row;
}

/** The changes without those the rows read have caught up with and whose saves were answered: they are drawn as read from now on. */
export function settled(changes: Changes, rows: readonly Row[]): Changes {
  let next: Map<string, ReadonlyMap<string, Change>> | null = null;
  for (const row of rows) {
    const mine = (next ?? changes).get(row.id);
    if (!mine) continue;
    const left = new Map([...mine].filter(([field, change]) => change.saved === null || !caughtUp(row, field, change)));
    if (left.size === mine.size) continue;
    next ??= new Map(changes);
    if (left.size === 0) next.delete(row.id);
    else next.set(row.id, left);
  }
  return next ?? changes;
}
