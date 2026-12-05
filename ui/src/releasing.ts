// What a board's releases are, as a card's face, a card's form and a release's own page say them: the release a card
// goes out in (a row of the table beside the board that the board's `release` names), where a release stands, and
// its cards counted by the column each is in ("8 of 11 done, 3 in review", done being the board's last column).
// Nothing here asks what a release is for: it is what the board's people make of it. This holds nothing of the page,
// so that its tests can read it.

import type { Field, Row } from './table.ts';

/** The board's field a card's release is kept in. */
export const RELEASE = 'release';

/** Where a release stands, in the order it goes through them, as `std/board` has them; one that says none is planned. */
export const STATES = ['planned', 'staging', 'released'] as const;

/** Where a release stands, in words: `Planned`, `In staging`, `Released`. */
export function stateSaid(state: unknown): string {
  return state === 'staging' ? 'In staging' : state === 'released' ? 'Released' : 'Planned';
}

/** The table a board with these fields keeps its releases in: the one its own `release` names; none on a board without it. */
export function releasesOf(fields: Pick<Field, 'name' | 'kind' | 'of' | 'added'>[]): string | null {
  const field = fields.find((one) => one.name === RELEASE && one.kind === 'record' && !one.added);
  return field?.of[0] ?? null;
}

/** A release as a card's face says it. */
export interface Release {
  id: string;
  title: string;
  state: string;
}

/** A row of the releases as it is said: by its title, or its id where it has none. */
export function releaseOf(row: Row): Release {
  const title = typeof row.data.title === 'string' && row.data.title.trim() !== '' ? row.data.title.trim() : row.id;
  const state = STATES.find((one) => one === row.data.state) ?? 'planned';
  return { id: row.id, title, state };
}

/** The release a card goes out in, of the board's releases: none where it names none, or one no longer there. */
export function cardRelease(more: Record<string, unknown> | undefined, releases: Row[]): Release | null {
  const id = more?.[RELEASE];
  if (typeof id !== 'string' || id === '') return null;
  const row = releases.find((one) => one.id === id);
  return row ? releaseOf(row) : null;
}

/**
 * Whether a card's form leaves its Release out: while the board has no release and the card names none, so that
 * nothing on a board changes until somebody makes one.
 */
export function releaseUnmade(field: Pick<Field, 'name' | 'added'>, releases: Row[] | undefined, value: unknown): boolean {
  if (field.name !== RELEASE || field.added) return false;
  return (releases ?? []).length === 0 && (typeof value !== 'string' || value === '');
}

/** A card as a release's page counts it. */
export interface Counted {
  id: string;
  title: string;
  status: string;
  more?: Record<string, unknown>;
}

/** A release's cards, by the board's columns left to right: each column that has any, with its cards. */
export interface ByColumn {
  column: string;
  cards: Counted[];
}

/** The cards that go out in release `id`, gathered by the column each is in, in the board's order of columns. */
export function releaseCards(id: string, cards: Counted[], columns: string[]): ByColumn[] {
  const its = cards.filter((card) => card.more?.[RELEASE] === id);
  const known = columns.map((column) => ({ column, cards: its.filter((card) => card.status === column) }));
  // A card in a column the board no longer has is still the release's, after the rest.
  const elsewhere = [...new Set(its.map((card) => card.status).filter((status) => !columns.includes(status)))].map((column) => ({ column, cards: its.filter((card) => card.status === column) }));
  return [...known, ...elsewhere].filter((one) => one.cards.length > 0);
}

/**
 * How far a release's cards have come, in words: how many of them are in the board's last column, and how many in
 * the one before it where any are ("8 of 11 done, 3 in review"). Nothing for a release no card goes out in.
 */
export function releaseSaid(by: ByColumn[], columns: string[]): string {
  const all = by.reduce((sum, one) => sum + one.cards.length, 0);
  if (all === 0) return '';
  const [last, before] = [columns.at(-1), columns.at(-2)];
  const count = (column: string | undefined) => by.find((one) => one.column === column)?.cards.length ?? 0;
  const done = `${count(last)} of ${all} ${last ?? 'done'}`;
  return before && count(before) > 0 ? `${done}, ${count(before)} in ${before}` : done;
}

/** What marking a release released writes, in one change: where it stands, the day it went out and, where given, its git tag. */
export function markedReleased(day: string, tag: string): Record<string, unknown> {
  const fields: Record<string, unknown> = { state: 'released', released: day };
  if (tag.trim() !== '') fields.tag = tag.trim();
  return fields;
}
