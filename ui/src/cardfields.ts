// What a card's form says of some of the fields its board keeps: what people call its kind, the card it is part of,
// the release it goes out in (`releasing.ts`), the cards it waits on, those that wait on it and the cards it fixes (the board's `kind`, `part_of`, `after`, `blocking`
// and `fixes`, the last four of
// which name cards of the same board), with a line under each
// saying what it does; and, in a review field the card leaves empty, what applies instead and where that comes
// from, as the daemon lays the card's review out (`cardreview.ts`), and the same of where its worker's questions go. Nothing here works anything out.

import type { CardReview } from './cardreview.ts';
import { CLOSING, CLOSING_SAID } from './closing.ts';
import type { Field } from './table.ts';

/** What the form calls the board's own fields that name other cards, and what it says under each. */
const OWN: Record<string, { label: string; says: string }> = {
  kind: { label: 'Kind', says: '' },
  part_of: { label: 'Part of', says: 'This card is one of the parts of that one.' },
  release: { label: 'Release', says: 'The release this card goes out in: its own, whatever the card it is part of goes out in.' },
  after: { label: 'Waits on', says: 'This card is blocked until these are done: the fleet begins it only then.' },
  blocking: { label: 'Blocking', says: 'These cards wait on this one.' },
  fixes: { label: 'Fixes', says: 'This card is a fix for these.' },
  ...CLOSING_SAID,
};

/** The board's own such field, by its name: none for a column somebody added under that name. */
const ownOf = (field: Field) => (field.added ? undefined : OWN[field.name]);

/** A field as a card's form heads it: under what people call it, unless somebody called its column something else. */
export function asShown(field: Field): Field {
  const own = ownOf(field);
  return own && !field.label_chosen ? { ...field, label_chosen: own.label } : field;
}

/** The line under a field of a card's form, saying what it does; nothing for a field that needs none. */
export function saysOf(field: Field): string {
  return ownOf(field)?.says ?? '';
}

/**
 * What a field of a card's form says while it is empty: of its own review policy, what applies instead and where
 * that comes from (`1, the column's`; `2, by default`). Nothing where
 * the card's review is not read yet, or says the card has its own (then the form holds it).
 */
export function placeholderOf(field: Field, review: Pick<CardReview, 'cells'> | { cells: { name: string; value: number | string; from: string }[] } | null): string | undefined {
  const cells: { name: string; value: number | string; from: string }[] = review?.cells ?? [];
  const cell = cells.find((one) => one.name === field.name);
  if (cell) return cell.from === 'card' ? undefined : `${cell.value}, ${cell.from === 'column' ? "the column's" : 'by default'}`;
  // A relation's picker says itself how one is added (`Add a card`, `Choose a kind`).
  return undefined;
}

/**
 * The fields a card's form holds beyond a card's own, in the order it holds them: its kind, what it is part of and its
 * release first, then why it was closed and what it duplicates, together.
 */
export function inFormOrder(fields: Field[]): Field[] {
  const FIRST = ['kind', 'part_of', 'release', ...CLOSING];
  const first = (field: Field) => (ownOf(field) && FIRST.includes(field.name) ? FIRST.indexOf(field.name) : FIRST.length);
  return [...fields].sort((a, b) => first(a) - first(b));
}
