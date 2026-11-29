// What a card is, and what it is part of, as the board's page and a card's form say it: the kind it is (a row
// of the table of kinds beside the board, by its `kind`), drawn in the colour the kind says, and the card it is part
// of (`part_of`) with, of a card that others are part of, how many of them are done. Nothing here asks what a kind
// is: a kind is what the board's people make of it. And what the board is offered of the kinds that ship, said as
// lines of its settings (`GET /board/<project>/kinds`).

import { colour } from './pills.ts';
import type { Row } from './table.ts';

/** The colours a kind may be drawn in, by name, each the tag colour of its place (`.tag-<n>`), as `std/board` has them. */
export const KIND_COLOURS = ['grey', 'accent', 'amber', 'green', 'blue', 'red', 'purple', 'rose', 'olive'] as const;

/** A kind as it is drawn: what it is called, the tag colour it is drawn in and its icon, where it says one. */
export interface Kind {
  id: string;
  title: string;
  tag: number;
  icon: string | null;
}

/** A row of the board's kinds as it is drawn: in the colour it says, or the one its name comes to. */
export function kindOf(row: Row): Kind {
  const title = typeof row.data.title === 'string' && row.data.title.trim() !== '' ? row.data.title : row.id;
  const said = KIND_COLOURS.indexOf(row.data.colour as (typeof KIND_COLOURS)[number]);
  const icon = typeof row.data.icon === 'string' && row.data.icon.trim() !== '' ? row.data.icon.trim() : null;
  return { id: row.id, title, tag: said >= 0 ? said : colour(title), icon };
}

/** The kind a card is, of the board's `kinds`: none where it says none, or one that is no longer there. */
export function cardKind(more: Record<string, unknown> | undefined, kinds: Row[]): Kind | null {
  const id = more?.kind;
  if (typeof id !== 'string' || id === '') return null;
  const row = kinds.find((one) => one.id === id);
  return row ? kindOf(row) : null;
}

/** The card a card is part of, by its id: none where it says none. */
export function parentOf(more: Record<string, unknown> | undefined): string | null {
  const id = more?.part_of;
  return typeof id === 'string' && id.trim() !== '' ? id.trim() : null;
}

/** The cards that are part of card `id`, of the board's `cards`, and how many of them are in its finished column. */
export function partsOf(id: string, cards: { id: string; status: string; more?: Record<string, unknown> }[], finished: string | undefined): { parts: string[]; done: number } {
  const parts = cards.filter((card) => card.id !== id && parentOf(card.more) === id);
  return { parts: parts.map((card) => card.id), done: parts.filter((card) => card.status === finished).length };
}

/** How far a card's parts have come, in words: `1 of 2 done`; nothing for a card nothing is part of. */
export function progressSaid({ parts, done }: { parts: string[]; done: number }): string {
  return parts.length === 0 ? '' : `${done} of ${parts.length} done`;
}

/** A kind that ships, as the board is offered it. */
export interface Shipped {
  title: string;
  shipped: string;
  colour?: string;
}

/** What the board is offered of the kinds that ship: those this version adds, and those it was given and took away. */
export interface Offered {
  new: Shipped[];
  back: Shipped[];
}

/** A line of the board's settings that offers kinds: what it says, what pressing it takes, and what turns it down. */
export interface Offer {
  says: string;
  press: string;
  takes: string[];
}

/** `Feature`, `Feature and Task`, `Feature, Task and Bug`. */
const listed = (names: string[]) => (names.length < 2 ? (names[0] ?? '') : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`);

/**
 * The lines that offer the board kinds: one for those this version adds ("This version adds a kind, Epic. Add it?"),
 * and one for each it was given and took away ("Bug was a default and you removed it. Restore?").
 */
export function offers(offered: Offered | null | undefined): Offer[] {
  if (!offered) return [];
  const lines: Offer[] = [];
  const added = offered.new.map((one) => one.title);
  if (added.length === 1) lines.push({ says: `This version adds a kind, ${added[0]}. Add it?`, press: 'Add', takes: offered.new.map((one) => one.shipped) });
  if (added.length > 1) lines.push({ says: `This version adds kinds: ${listed(added)}. Add them?`, press: 'Add them', takes: offered.new.map((one) => one.shipped) });
  for (const one of offered.back) lines.push({ says: `${one.title} was a default and you removed it. Restore?`, press: 'Restore', takes: [one.shipped] });
  return lines;
}

/** What the gear's line for the kinds says at its end: how many there are, and that some are offered. */
export function kindsHint(count: number, offered: Offered | null | undefined): string {
  const many = count === 1 ? '1 kind' : `${count} kinds`;
  const more = (offered?.new.length ?? 0) + (offered?.back.length ?? 0);
  return more > 0 ? `${many}, ${more} offered` : many;
}
