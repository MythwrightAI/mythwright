// What a card waits on of other boards, and what of other boards waits on it (card 1079). A card's Waits on may name
// a card of another project's board whoever names it may read; only the waiting card holds that, and what waits on a
// card from another board is read as it is asked for (`GET /api/board/items/{id}/across`), as a page's Linked entries
// are. A card the person may not read is said only as that, not even by its id (card 1119): what it waits on of them is
// not in what the daemon hands them of the card, which says only how many it kept (`withheld`). What the picker offers of other boards is read a few at a time as somebody types
// (`GET /api/board/{project}/elsewhere`). What becomes of a card freed is its board's (`freed`, `FREEDS`).

import { call } from './api.ts';

/** A card of another board as the daemon says it to whoever reads: whole, or hidden. */
export interface Across {
  id?: string;
  project?: string;
  title?: string;
  status?: string;
  done?: boolean;
  hidden?: boolean;
}

/** What a card that is kept from whoever reads is called. */
export const HIDDEN_CARD = 'A card you cannot read';

/** What so many cards of other boards a field names and whoever reads may not read are said as: no id, no project. */
export function withheldSaid(count: number): string {
  return count === 1 ? 'a card you cannot read' : `${count} cards you cannot read`;
}

/** Why such a card is said so, on pointing at it. */
export const WITHHELD_WHY = 'It is a card of another board, which you may not read';

/** What a card waits on of other boards, and the cards of other boards that wait on it. */
export interface CardAcross {
  waits_on: Across[];
  blocking: Across[];
}

/** What `card` waits on of other boards and what of them waits on it, as whoever asks may read them. */
export function readAcross(card: string): Promise<CardAcross> {
  return call('GET', `/board/items/${encodeURIComponent(card)}/across`);
}

/** The cards of boards other than `project`'s that hold `typed` in their id or title, the last edited first. */
export async function cardsElsewhere(project: string, typed: string): Promise<Across[]> {
  const asked = await call<{ cards: Across[] }>('GET', `/board/${encodeURIComponent(project)}/elsewhere?q=${encodeURIComponent(typed.trim())}`);
  return asked.cards;
}

/** A card of another board as it is listed: its title, and the project it is of beside it. */
export function acrossSaid(one: Across): { words: string; beside: string } {
  if (one.hidden || !one.id) return { words: HIDDEN_CARD, beside: '' };
  return { words: one.title || one.id, beside: one.project ?? '' };
}

/** A card of another board `across` says a card waits on, as what is known of a blocker (`blocked.ts`). */
export function acrossKnown(across: CardAcross | null, id: string): { title: string; column: string; done?: boolean } | undefined {
  const one = across?.waits_on.find((each) => each.id === id && !each.hidden);
  return one ? { title: `${one.title ?? id} (${one.project})`, column: one.status ?? '', done: one.done } : undefined;
}

/** What becomes of a card in Backlog once the last card it waits on is done, as the board says. */
export type Freed = 'stays' | 'ready';

/** The choices, in order, each with what it is called and says. */
export const FREEDS: { freed: Freed; label: string; says: string }[] = [
  { freed: 'stays', label: 'Stays', says: 'Nothing moves it: the fleet begins it once it is Ready and nothing it waits on is left.' },
  { freed: 'ready', label: 'Moved to Ready', says: "The factory's bot moves it from Backlog (or the first column) to Ready, as you may, asked again each time." },
];

/** What the board's dependency field says of a card freed. */
export function freedOf(field: { freed?: { to?: string } } | undefined): Freed {
  return field?.freed?.to === 'ready' ? 'ready' : 'stays';
}

/** Says what becomes of a card freed, of a board's dependency `field`, chosen as whoever says it. */
export function chooseFreed(project: string, table: string, field: string, freed: Freed): Promise<unknown> {
  return call('PATCH', `/collections/${encodeURIComponent(project)}/${encodeURIComponent(table)}/fields/${encodeURIComponent(field)}`, { freed });
}
