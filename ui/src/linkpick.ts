// What the picker of a relation (`views/relation.tsx`) asks the daemon and
// offers: never the table it names whole, but a few of its rows at a time.
// Before anything is typed it offers those last edited; typed, it offers
// what the table's own Search finds (`find` of `/rows`, as `rowsfind.tsx`
// asks it), and first a row whose id is what was typed, or whose number is
// (`shop-12` typed as `12`), asked for by id (`ids` of the same route).
//
// How many of each it offers is said once, here (`PICKING`), not where
// they are drawn.

import type { Asked } from './rowsapi.ts';
import { knownBy } from './table.ts';
import type { Field, Row } from './table.ts';

/** How many rows the picker offers: the most recently edited before anything is typed, and at most what a search finds. */
export const PICKING = { recent: 5, found: 8 };

/** How long typing is let go on before what it says is searched for, in milliseconds: a word typed is one asking. */
export const TYPING = 120;

/** How many answers a search is read on through where each fell short of what was asked: each looks at so many rows. */
export const READ_ON = 8;

/** One row offered: its id, and what it is called; a page's icon too, where it is a page (`pagerelation.ts`). */
export interface Offer {
  id: string;
  words: string;
  icon?: string | null;
  /** Said beside it: the project of a card of another board (`crossboard.ts`). */
  beside?: string;
}

/** The most a window is asked for at once (`windowed::window::MOST`). */
const MOST = 200;

/**
 * What a window of the named table is asked, for what was `typed` and with
 * `held` rows linked already (and the row itself, where it names its own
 * table), which are not offered and so asked for beyond what is offered:
 * the last edited first where nothing is typed, else what the search finds.
 */
export function askedFor(typed: string, held: number, picking = PICKING): Asked {
  const words = typed.trim();
  if (words === '') return { sort: { field: 'edited', down: true }, limit: Math.min(MOST, picking.recent + held + 1) };
  return { find: words, limit: Math.min(MOST, picking.found + held + 1) };
}

/** How many are offered for what was `typed`. */
export function offering(typed: string, picking = PICKING): number {
  return typed.trim() === '' ? picking.recent : picking.found;
}

/**
 * The ids a row may have that what was `typed` says: the words themselves,
 * where they are one word, and where they are a number (or `#` and one),
 * that number among the ids of the rows `seen` of the table (`shop-12`).
 */
export function idsTyped(typed: string, seen: string[]): string[] {
  const words = typed.trim();
  if (words === '' || /\s/.test(words)) return [];
  const number = /^#?(\d+)$/.exec(words)?.[1];
  if (number === undefined) return [words];
  const stems = [...new Set(seen.map((id) => id.slice(0, id.lastIndexOf('-'))).filter((stem) => stem !== ''))];
  return [...new Set([words, ...stems.map((stem) => `${stem}-${Number(number)}`)])];
}

/**
 * What is offered: the rows found by id first, then those the window
 * found, each once, none that is linked already nor the row itself, at
 * most `most`.
 */
export function offered(byId: Row[], found: Row[], held: string[], self: string | undefined, fields: Field[], most: number): Offer[] {
  const seen = new Set<string>(held);
  if (self) seen.add(self);
  const out: Offer[] = [];
  for (const row of [...byId, ...found]) {
    if (out.length >= most || seen.has(row.id)) continue;
    seen.add(row.id);
    out.push({ id: row.id, words: knownBy(row, fields) });
  }
  return out;
}

/** Where the mark goes from `at` by `step` among `count` offered, round from the last to the first. */
export function moved(at: number, step: number, count: number): number {
  if (count <= 0) return 0;
  return (((at + step) % count) + count) % count;
}

/** What is linked once `id` is added: at the end of several, or in place of the one. */
export function adding(held: string[], id: string, many: boolean): string[] {
  if (!many) return [id];
  return held.includes(id) ? held : [...held, id];
}

/** What is linked once `id` is removed. */
export function removing(held: string[], id: string): string[] {
  return held.filter((one) => one !== id);
}

/** What a picker says over what it offers: what they are, and that nothing is where nothing is. */
export function offerSaid(typed: string, count: number, reading: boolean, many: string): string {
  if (reading) return 'Looking…';
  if (typed.trim() === '') return count === 0 ? `No ${many} yet` : 'Recently edited';
  return count === 0 ? 'Nothing found' : 'Found';
}
