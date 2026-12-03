// A board's columns a page at a time, where its view says how many a page
// shows (`pages`, its load limit: `paging.ts`). Each column has a pager at
// its foot in place of Show more, and shows one page of its cards.
//
// Laid out in columns with nothing searched or held to, the board is read a
// column's window at a time (`longcolumns.ts`): each column's first page
// comes with the board, and another page of a column is read by itself, by
// the rank of its first card (`GET …/columns/{column}/cards?at=`), in place
// of what of the column was in hand (`pageTaken`). Read whole (searched,
// held to some, gathered), what is in hand is every card, and a page is the
// cards of it in the column's order.
//
// Which page each column is on is the reader's, kept by the tab, and goes
// back to the first once the board shows other cards.

import type { ComponentChildren } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { api } from '../api.ts';
import type { Board, Item } from '../api.ts';
import { pageCards, pageTaken } from '../longcolumns.ts';
import { pageIn, pagesOf, spanOf } from '../paging.ts';
import { attempt } from '../store.ts';
import { Pager, useKeptPages } from './pagedrows.tsx';
import type { PagesAt } from './pagedrows.tsx';
import type { Sizes } from './pagesize.tsx';

/** What a column is drawn with once it is paged: the cards of its page, and its pager where it has more than one. */
export interface ColumnPage {
  cards: Item[];
  pager: ComponentChildren;
  /** Which page it is, from nought. */
  at: number;
}

/** How the board is paged as it was last drawn: how many a page shows, whether it is read a column's window at a time, and what it shows. */
interface Paging {
  size: number | null;
  windowed: boolean;
  shows: string;
  /** What the view says of it, and what changes that: the control beside each pager. */
  sizes?: Sizes;
}

/**
 * The pages of `board`'s columns: called before the page knows its view,
 * as every hook is, and told how it is paged as it is drawn (`paged`). A
 * column's page is read as it is turned where the board is read a column's
 * window at a time.
 */
export function useColumnPages(project: string, board: Board | null, setBoard: (change: (was: Board | null) => Board | null) => void) {
  const kept = useKeptPages('board.pages');
  const now = useRef<Paging>({ size: null, windowed: false, shows: '' });
  const reading = useRef(new Map<string, number>()).current;
  // As they are now, for an answer that comes after the page was drawn again.
  const keptNow = useRef(kept);
  keptNow.current = kept;
  const pagesNow = (): PagesAt => keptNow.current(now.current.shows);
  useEffect(() => {
    const { size, windowed } = now.current;
    if (!size || !windowed || !board?.windows) return;
    const pages = pagesNow();
    for (const column of board.columns) {
      const window = board.windows[column];
      if (!window) continue;
      const want = pageIn(pages.at(column), window.total, size);
      const has = board.pages?.[column] ?? 0;
      if (want === has || reading.get(column) === want) continue;
      reading.set(column, want);
      void attempt(() => api.columnCards(project, column, window.sort, null, { at: want * size, limit: size })).then((got) => {
        if (reading.get(column) === want) reading.delete(column);
        // A page turned again meanwhile is what is wanted: this one is not put in.
        if (got && pageIn(pagesNow().at(column), got.total, size) === want) setBoard((was) => was && pageTaken(was, column, want, got.cards, got.after, got.total, got.sort));
      });
    }
  });
  /** Told how the board is paged now; a column's cards as it shows them, of `total` in all, held to its page, and its pager. */
  return (paging: Paging) => {
    now.current = paging;
    const pages = kept(paging.shows);
    return (column: string, cards: Item[], total: number): ColumnPage | null => {
      const size = paging.size;
      if (!size) return null;
      const at = pageIn(pages.at(column), total, size);
      // Read whole, its page is cut from what is in hand. Read a page at a time, what is in hand is its page and what
      // came since: a card that came is shown where its rank falls inside the page, and waits for its page otherwise.
      const span = spanOf(at, cards.length, size);
      const shown = paging.windowed ? pageCards(cards, board?.held?.[column], board?.pages?.[column] ?? 0, size, board?.windows?.[column]?.after) : cards.slice(span.from, span.to);
      const pager = pagesOf(total, size) > 1 ? <Pager of={column} page={at} count={total} size={size} what={column} sizes={paging.sizes} go={(page) => pages.go(column, page)} /> : null;
      return { cards: shown, pager, at };
    };
  };
}
