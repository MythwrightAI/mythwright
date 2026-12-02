// What a card's form says of some of the fields its board keeps: what people call its kind, the card it is part of,
// the cards it waits on and the cards it fixes (the board's `kind`, `part_of`, `after` and `fixes`, the last three of
// which name cards of the same board), with a line under each
// saying what it does; and, in a review field the card leaves empty, what applies instead and where that comes
// from, as the daemon lays the card's review out (`cardreview.ts`), and the same of where its worker's questions go. Nothing here works anything out.

import type { CardReview } from './cardreview.ts';
import type { Field } from './table.ts';

/** What the form calls the board's own fields that name other cards, and what it says under each. */
const OWN: Record<string, { label: string; says: string }> = {
  kind: { label: 'Kind', says: '' },
  part_of: { label: 'Part of', says: 'This card is one of the parts of that one.' },
  after: { label: 'Waits on', says: 'This card is started only once these are done.' },
  fixes: { label: 'Fixes', says: 'This card is a fix for these.' },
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
 * that comes from (`1, the column's`; `2, by default`); of a field that names cards, how one is found. Nothing where
 * the card's review is not read yet, or says the card has its own (then the form holds it).
 */
export function placeholderOf(field: Field, review: Pick<CardReview, 'cells'> | { cells: { name: string; value: number | string; from: string }[] } | null): string | undefined {
  const cells: { name: string; value: number | string; from: string }[] = review?.cells ?? [];
  const cell = cells.find((one) => one.name === field.name);
  if (cell) return cell.from === 'card' ? undefined : `${cell.value}, ${cell.from === 'column' ? "the column's" : 'by default'}`;
  if ((field.kind === 'records' || field.kind === 'record') && field.of[0] === 'board') return "Type part of a card's title";
  if (field.kind === 'record' && field.of[0] === 'kinds' && !field.added) return 'None';
  return undefined;
}

/** The fields a card's form holds beyond a card's own, in the order it holds them: its kind and what it is part of first. */
export function inFormOrder(fields: Field[]): Field[] {
  const first = (field: Field) => (ownOf(field) && (field.name === 'kind' || field.name === 'part_of') ? (field.name === 'kind' ? 0 : 1) : 2);
  return [...fields].sort((a, b) => first(a) - first(b));
}
