// Every card's times as the rows of one table (`views/cardtimes.tsx`, laid out
// by the one table view as the Pipelines list is, its views kept in this
// browser, `listviews.ts`): a row a card, with when it was added and done
// (days, filtered and sorted as days), how long in all and in each column
// of the board but the last (lengths, `duration`, filtered as `2h` or
// `1d 4h` and sorted as lengths), the column it is in (a choice, in the
// board's order), the columns it reached, who worked it and its labels
// (lists, each filtered by any of what the rows hold and gathered by), and
// how often it was sent back and how many rounds it was worked in. Counted,
// never scored: nothing is marked better or worse.
//
// And who did what to a table, as the rows of another: who (an actor), and
// how many records they made, moved, finished, changed and commented on.
//
// Functions of plain values, with their cases in `cardrows.test.ts`.

import { called } from './cardpath.ts';
import { inColumns, tookAll } from './cardtimes.ts';
import type { CardTimes } from './cardtimes.ts';
import type { Counted } from './analytics.ts';
import type { Field, Row } from './table.ts';

/** How wide the card's name begins, so that its times are in sight beside it. */
export const CARD_WIDTHS = { title: 240 };

/** What the list of a board's card times is called, as its views are kept (`listviews.ts`). */
export const CARD_TIMES_LIST = '@card-times';
/** What the list of who did what to a table is called, for the table it is of. */
export const WHO_DID_LIST = (table: string) => `@who-did.${table}`;

const field = (name: string, kind: string, label: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, label_chosen: label, ...more });

/** The field of how long a card was in a column. */
export const inColumn = (column: string) => `in-${column}`;

/** The list's columns for a board whose columns are `columns`, in the order they stand: the last column is where a card is done, and has no time of its own. */
export function cardFields(columns: readonly string[]): Field[] {
  const names = columns.map(called);
  return [
    field('title', 'text', 'Card', { required: true }),
    field('card', 'text', 'Id', { hidden: true }),
    // Where a card is in the colours a board's columns are read by: the first a column not begun, the last done.
    field('status', 'choice', 'Column', { of: names, colours: Object.fromEntries(names.map((one, at) => [one, at === 0 ? 'grey' : at === names.length - 1 ? 'green' : 'blue'])) }),
    field('added', 'date', 'Added'),
    field('done', 'date', 'Done'),
    field('all', 'duration', 'In all'),
    ...columns.slice(0, -1).map((column) => field(inColumn(column), 'duration', called(column))),
    field('back', 'number', 'Sent back'),
    field('rounds', 'number', 'Rounds'),
    field('worked', 'list', 'Worked by'),
    field('labels', 'list', 'Labels'),
    field('reached', 'list', 'Columns reached', { of: names, hidden: true }),
  ];
}

/**
 * Each card's times as a row of the list, in the order they were read (their numbers), at `now`: a day as `day`
 * writes one (`2026-12-03`, in the reader's zone); a column a card is in counted so far.
 */
export function cardRows(cards: readonly CardTimes[], columns: readonly string[], now: number, day: (ms: number) => string): Row[] {
  return cards.map((card, at) => {
    const spent = card.came === 'unread' ? [] : inColumns(card, [...columns], card.status, now);
    const all = card.came === 'unread' ? null : tookAll(card, now);
    const data: Record<string, unknown> = {
      title: card.title || card.card,
      card: card.card,
      status: card.status ? called(card.status) : null,
      added: card.added != null ? day(card.added) : null,
      done: card.came === 'done' && card.done != null ? day(card.done) : null,
      all,
      back: card.came === 'unread' ? null : (card.back ?? 0),
      rounds: card.came === 'unread' ? null : (card.rounds ?? 0),
      worked: card.worked ?? [],
      labels: Array.isArray(card.labels) ? card.labels.filter((one): one is string => typeof one === 'string') : [],
      // Where it has been: each column it stayed in, and the one it is in.
      reached: columns.filter((column) => column === card.status || spent.some((one) => one.column === column && one.ms > 0)).map(called),
    };
    for (const column of columns.slice(0, -1)) data[inColumn(column)] = spent.find((one) => one.column === column)?.ms ?? null;
    return { id: card.card, number: card.number ?? at + 1, data, position: at, created: card.added ?? 0, updated: 0 };
  });
}

/** The columns of who did what: Finished only of a board. */
export function didFields(board: boolean): Field[] {
  return [
    field('who', 'actor', 'Who', { required: true }),
    field('made', 'number', 'Made'),
    field('moved', 'number', 'Moved'),
    ...(board ? [field('finished', 'number', 'Finished')] : []),
    field('changed', 'number', 'Changed'),
    field('commented', 'number', 'Commented'),
    field('lines', 'number', 'All'),
  ];
}

/** Who did what as rows of the list, one somebody, in the order the daemon counted them. */
export function didRows(counts: readonly Counted[], board: boolean): Row[] {
  return counts.map((one, at) => ({
    id: one.actor,
    number: at + 1,
    data: { who: one.actor, made: one.made, moved: one.moved, ...(board ? { finished: one.finished ?? 0 } : {}), changed: one.changed, commented: one.commented, lines: one.lines },
    position: at,
    created: 0,
    updated: 0,
  }));
}
