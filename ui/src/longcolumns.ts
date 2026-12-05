// A board laid out in columns, read and kept a column's window at a time.
//
// A board of a thousand cards, eight hundred of them in Done, was read whole
// (a megabyte) at every word that any card changed, and every card of it was
// drawn again. So, laid out in columns with nothing searched or held to, it
// is read with each column's first `LONG` cards in the order the column shows
// them (`GET /board/{project}?first=`, `windowed::lane`), each column's
// whole count beside them (`windows`), and a word that one card changed has
// that one card read again (`GET /board/items/{id}`) and put where it is in
// hand (`heard`). Show more at a long column's foot reads its next window
// (`more`). A long column as placed is shown from where cards arrive, the
// last put there first (`shownAs`, `windowed::lane::Lane::shown`), so a
// card moved into it is at its top, and a card dropped in it is placed by
// the order it is shown in (`dropBefore`).
//
// What the cards in hand cannot say of themselves is said beside them: of
// the cards left out, those part of another (`rest`) and what is called
// that the cards in hand are part of (`called`), so that a card's face says
// how many of its parts are done of the whole board (`partsIndex`).
//
// This holds nothing of the page, so that its tests can read it.

import type { Board, ColumnWindow, Item } from './api.ts';
import { parentOf } from './kinds.ts';

/** How many cards of a column are read at first and at each Show more, and past which a column as placed is shown from its foot. */
export const LONG = 50;

/** The order a column of `total` cards asked to be shown `sort` in is shown in: as placed and long, from where cards arrive. */
export function shownAs(sort: string | null | undefined, total: number): string {
  const said = sort || 'placed';
  return said === 'placed' && total > LONG ? 'arrived' : said;
}

/** How many cards `column` has: as its window says where the board was read so, else as many as are in hand. */
export function totalOf(board: Pick<Board, 'items' | 'windows'>, column: string): number {
  const inHand = board.items.reduce((count, item) => count + (item.status === column ? 1 : 0), 0);
  return Math.max(inHand, board.windows?.[column]?.total ?? 0);
}

/** How many cards of `column` are not in hand. */
export function leftOf(board: Pick<Board, 'items' | 'windows'>, column: string): number {
  return board.windows?.[column] ? totalOf(board, column) - board.items.filter((item) => item.status === column).length : 0;
}

/** Cards in the order they are shown in, where it is the column's foot first; any other order is the lane's (`lanes.ts`). */
export function arrived<T extends { position: number }>(cards: T[]): T[] {
  return [...cards].sort((a, b) => b.position - a.position);
}

/** The windows with `column`'s count moved by `by`; the same where the board was read whole. */
function counted(windows: Record<string, ColumnWindow> | undefined, column: string | undefined, by: number): Record<string, ColumnWindow> | undefined {
  const window = column === undefined ? undefined : windows?.[column];
  if (!windows || !window || column === undefined) return windows;
  return { ...windows, [column]: { ...window, total: Math.max(0, window.total + by) } };
}

/** What was heard of a card: the word, and what it said of where the card is. */
export interface Heard {
  topic: string;
  from?: string;
  to?: string;
  status?: string;
}

/**
 * The board with the words heard of one card taken in, before it is read again: a card added counted in its column,
 * one moved counted out of where it was and into where it is, one taken away taken out and counted out. Each word is
 * counted once, as it comes; what the card is is put in by `read`.
 */
export function counting(board: Board, id: string, word: Heard): Board {
  const had = board.items.find((item) => item.id === id);
  switch (word.topic) {
    case 'board.item.created':
      return { ...board, windows: counted(board.windows, word.status, 1) };
    case 'board.item.moved':
      return { ...board, windows: counted(counted(board.windows, word.from, -1), word.to, 1) };
    case 'board.item.removed':
      return { ...board, items: board.items.filter((item) => item.id !== id), windows: counted(board.windows, had?.status ?? word.status, -1) };
    default:
      return board;
  }
}

/**
 * The board with `card` as it was read again (`null`: it is gone), each other card as it was, by identity, so that
 * only it is drawn again. A card that is not in hand is put in where its column is wholly in hand, or where it was
 * just added or moved there (`came`); a card changed in what is left out of a long column is left out.
 */
export function read(board: Board, id: string, card: Item | null, came: boolean): Board {
  const at = board.items.findIndex((item) => item.id === id);
  if (card === null) return at < 0 ? board : { ...board, items: board.items.filter((item) => item.id !== id) };
  if (at >= 0) {
    const items = [...board.items];
    items[at] = card;
    return { ...board, items };
  }
  if (!came && leftOf(board, card.status) > 0) return board;
  return { ...board, items: [...board.items, card] };
}

/**
 * The cards of a reading of the whole board, but each card read again by itself, or taken away, since the reading was
 * asked as it is in hand: `since` is the last such asking of each card, counted, and `asked` where the count stood as
 * the reading was asked. A reading asked before a card was renamed and answered after the card was read again by
 * itself put the card back as it was, and it was drawn so until the board was read again (card 803).
 */
export function keptSince(cards: Item[], inHand: readonly Item[] | null, since: ReadonlyMap<string, number>, asked: number): Item[] {
  const later = new Set([...since].filter(([, at]) => at > asked).map(([id]) => id));
  if (later.size === 0 || !inHand) return cards;
  const held = new Map(inHand.filter((card) => later.has(card.id)).map((card) => [card.id, card]));
  const read = new Set(cards.map((card) => card.id));
  const kept = cards.flatMap((card) => {
    if (!later.has(card.id)) return [card];
    const now = held.get(card.id);
    return now ? [now] : [];
  });
  return [...kept, ...[...held.values()].filter((card) => !read.has(card.id))];
}

/** The board with the next window of `column` taken in: the cards not in hand already, and where to read on. */
export function more(board: Board, column: string, cards: Item[], after: string | null, total: number, sort: string): Board {
  const had = new Set(board.items.map((item) => item.id));
  const window: ColumnWindow = { total, sort, after };
  return { ...board, items: [...board.items, ...cards.filter((card) => !had.has(card.id))], windows: board.windows && { ...board.windows, [column]: window } };
}

/**
 * The board with page `page` of `column` in hand in place of what of the column was (`paging.ts`): read by the rank of
 * its first card, with how many the column has and where to read on, and the page it is said by `pages`, so that a
 * board read again (each column's first page) is known to have the first page of each.
 */
export function pageTaken(board: Board, column: string, page: number, cards: Item[], after: string | null, total: number, sort: string): Board {
  const items = [...board.items.filter((item) => item.status !== column), ...cards.filter((card) => card.status === column)];
  const pages = { ...board.pages, [column]: page };
  const held = { ...board.held, [column]: cards.filter((card) => card.status === column).map((card) => card.id) };
  return { ...board, items, pages, held, windows: board.windows && { ...board.windows, [column]: { total, sort, after } } };
}

/** The board as it was read a column's window at a time, with the cards of each column's first window said to be what was read of it. */
export function heldOf(board: Board): Board {
  if (!board.windows) return board;
  const held: Record<string, string[]> = {};
  for (const item of board.items) (held[item.status] ??= []).push(item.id);
  return { ...board, held };
}

/**
 * The cards a column read a page at a time shows, of those in hand in the order it shows them (`ordered`): those read
 * as its page (`held`), and of the cards that came since, those whose rank falls inside the page. One that comes
 * before every card of the page belongs to a page before it, unless this is the first; one after them all, to a page
 * after it, unless there is nothing after the page (`after`, where reading on from it begins). It is counted all the
 * same, and is seen on its page once that is read. At most `size`.
 */
export function pageCards<T extends { id: string }>(ordered: T[], held: string[] | undefined, page: number, size: number, after: string | null | undefined): T[] {
  const read = new Set(held ?? []);
  const first = ordered.findIndex((card) => read.has(card.id));
  if (!held || first < 0) return ordered.slice(0, size);
  const last = ordered.findLastIndex((card) => read.has(card.id));
  const shown = ordered.filter((card, at) => read.has(card.id) || (at < first ? page === 0 : at > last ? !after : true));
  return shown.slice(0, size);
}

/**
 * Where a card let go in a column is put, as `before` of a change says it (before that card, in the order cards are
 * placed; nothing for the foot), from the card it was let go above as the column shows them (`over`, nothing for
 * below them all). Shown from where cards arrive, above a card is after it as placed: before the one shown above
 * it, or the foot where it is the first; and below them all, before the last shown.
 */
export function dropBefore(shown: { id: string }[], over: string | null, fromFoot: boolean): string | null {
  if (!fromFoot) return over;
  if (over === null) return shown.at(-1)?.id ?? null;
  const at = shown.findIndex((card) => card.id === over);
  return at <= 0 ? null : shown[at - 1]!.id;
}

/** How many cards are part of each, and how many of those are in the board's last column: of the cards in hand and those `rest` says of the others. */
export function partsIndex(items: Item[], rest: Board['rest'], finished: string | undefined): Map<string, { parts: string[]; done: number }> {
  const index = new Map<string, { parts: string[]; done: number }>();
  const add = (id: string, status: string, parent: string | null) => {
    if (!parent || parent === id) return;
    const one = index.get(parent) ?? index.set(parent, { parts: [], done: 0 }).get(parent)!;
    one.parts.push(id);
    if (status === finished) one.done += 1;
  };
  const inHand = new Set(items.map((item) => item.id));
  for (const item of items) add(item.id, item.status, parentOf(item.more));
  for (const [id, status, parent] of rest ?? []) if (!inHand.has(id)) add(id, status, parent);
  return index;
}

/** How far past a column's sight its cards are drawn at least, either way, in pixels: a column draws as much again as it shows (`views/boardcolumn.tsx`). */
export const MARGIN = 600;

/** Where each card stands in a list: the first and last drawn, and how tall what stands above and below them is. */
export function placed(heights: number[], gap: number, top: number, height: number, margin = MARGIN): { first: number; last: number; above: number; below: number } {
  let y = 0;
  let first = heights.length;
  let last = -1;
  let above = 0;
  for (let at = 0; at < heights.length; at += 1) {
    const bottom = y + heights[at]!;
    if (bottom >= top - margin && y <= top + height + margin) {
      if (first === heights.length) {
        first = at;
        above = y;
      }
      last = at;
    }
    y = bottom + gap;
  }
  const whole = Math.max(0, y - gap);
  if (last < 0) return { first: 0, last: -1, above: 0, below: whole };
  const end = heights.slice(0, last + 1).reduce((sum, one) => sum + one + gap, 0) - gap;
  return { first, last, above, below: Math.max(0, whole - end) };
}
