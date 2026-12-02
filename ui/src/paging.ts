// A view read a page at a time: its load limit, as Notion calls it (the
// view's `pages`, how many rows a page shows). Nothing said, a table is read
// a window at a time as it is scrolled (`window.ts`) and a board's column
// its first window and Show more; said, a table and each column of a board
// show one page, with the way to the next and the one before and which page
// of how many it is, and only that page is read from the daemon: a table's
// window is never asked past the page's ends (`bounded`), a column's page
// is asked by the rank of its first card.
//
// Which page is shown is the reader's and the tab's, never the view's: a
// view saved for everybody says how many a page shows, not where each
// reader is. Everything here is a function of plain values with its cases
// (`paging.test.ts`).

import type { Next } from './window.ts';

/** The sizes offered for a page, as Notion's load limit offers them; any other from 1 to `PAGES_MOST` is typed. */
export const PAGE_SIZES = [25, 50, 100];
/** How many rows a page shows at most: what one reading answers (`typed::views::PAGES_MOST`). */
export const PAGES_MOST = 200;

/** A size of a page as somebody typed it: a whole number from 1 to `PAGES_MOST`, else nothing. */
export function pageSizeOf(typed: string): number | null {
  const said = typed.trim();
  if (!/^\d+$/.test(said)) return null;
  const size = Number(said);
  return size >= 1 && size <= PAGES_MOST ? size : null;
}

/** What a view says of its pages as the Tools panel's line says it. */
export function loadSaid(size: number | null | undefined): string {
  return size ? `${size} per page` : 'None';
}

/** How many pages `count` rows come to at `size` a page: one at least, an empty page of an empty view. */
export function pagesOf(count: number, size: number): number {
  return Math.max(1, Math.ceil(Math.max(0, count) / Math.max(1, size)));
}

/** The page shown, where `page` was asked for: never past the last there is, nor before the first. */
export function pageIn(page: number, count: number, size: number): number {
  return Math.max(0, Math.min(Math.floor(page), pagesOf(count, size) - 1));
}

/** Where a page's rows begin and end among every row of the view: `[from, to)`. */
export function spanOf(page: number, count: number, size: number): { from: number; to: number } {
  const at = pageIn(page, count, size);
  const from = at * size;
  return { from, to: Math.max(from, Math.min(count, from + size)) };
}

/** What the pager says: which page of how many, and of at least how many where the rows were not all counted yet. */
export function pageSaid(page: number, count: number, size: number, whole = true): string {
  const of = pagesOf(count, size);
  return `Page ${(pageIn(page, count, size) + 1).toLocaleString()} of ${whole ? '' : 'at least '}${of.toLocaleString()}`;
}

/**
 * How many rows a reading that `next` says is asked for at most, where it
 * would ask `limit` and the rows are held to `[from, to)` (a page): on from
 * a rank, no further than the page's end; back from one, no further back
 * than its start. Never less than one, so that what is asked is still
 * asked; nothing is held where no page is said.
 */
export function bounded(next: Next, limit: number, span: { from: number; to: number } | null): number {
  if (!span) return limit;
  const room = 'before' in next ? next.rank - span.from : span.to - next.rank;
  return Math.max(1, Math.min(limit, room));
}

/** The page of each band of a view a reader is on, kept by the tab: by the band's key, nothing kept for the first. */
export type Pages = Record<string, number>;

/** The pages once the band `key` is moved to `page`: the first page is kept as nothing. */
export function turned(pages: Pages, key: string, page: number): Pages {
  const { [key]: _, ...rest } = pages;
  return page > 0 ? { ...rest, [key]: page } : rest;
}
