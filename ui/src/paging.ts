// A view read a page at a time: its load limit, as Notion calls it (the
// view's `pages`, how many rows a page shows). A table and each column of a
// board then show one page, with the way to the next and the one before and
// which page of how many it is, and only that page is read from the daemon:
// a table's window is never asked past the page's ends (`bounded`), a
// column's page is asked by the rank of its first card.
//
// A view says a size, or Off (`OFF`, nought), or nothing. Nothing said, a
// table is paged as its reader's own setting has it (`rows` of their
// appearance, 50 as it usually is, `appearance.ts`) and a board's columns
// are not. Off, a table is read a window at a time as it is scrolled
// (`window.ts`) and a board's column its first window and Show more.
//
// Which page is shown is the reader's and the tab's, never the view's: a
// view saved for everybody says how many a page shows, not where each
// reader is. Everything here is a function of plain values with its cases
// (`paging.test.ts`).

import type { Next } from './window.ts';

/** The sizes offered for a page, as Notion's load limit offers them; any other from 1 to `PAGES_MOST` is typed. */
export const PAGE_SIZES = [25, 50, 75, 100];
/** What a view that says Off says: kept apart from saying nothing. */
export const OFF = 0;
/** How many rows a page shows at most: what one reading answers (`typed::views::PAGES_MOST`). */
export const PAGES_MOST = 200;

/** A size of a page as somebody typed it: a whole number from 1 to `PAGES_MOST`, else nothing. */
export function pageSizeOf(typed: string): number | null {
  const said = typed.trim();
  if (!/^\d+$/.test(said)) return null;
  const size = Number(said);
  return size >= 1 && size <= PAGES_MOST ? size : null;
}

/** How a view that can be read a page at a time is laid out. */
export type PagedAs = 'table' | 'board';

/**
 * How many rows a page shows, or nothing where there are no pages: what the
 * view says, and where it says nothing, for a table what its reader's own
 * setting says (`usual`: a size, or a word that is none, as `off` is) and
 * for a board's columns none.
 */
export function pageSize(said: number | null | undefined, as: PagedAs, usual: string): number | null {
  if (said !== null && said !== undefined) return said > OFF ? said : null;
  return as === 'table' ? pageSizeOf(usual) : null;
}

/** How many rows a page shows as a line says it. */
export function loadSaid(size: number | null): string {
  return size ? `${size} per page` : 'Off';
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

/** How many pages the pager says there are, after the page's number: of how many, and of at least how many while the rows are being counted. */
export function pagesSaid(count: number, size: number, whole = true): string {
  return `of ${whole ? '' : 'at least '}${pagesOf(count, size).toLocaleString()}`;
}

/**
 * The page a reader typed to go to, counted from nought: a whole number
 * from one to the last page there is (`count` rows at `size` a page), else
 * nothing, and the pager stays where it is.
 */
export function pageTyped(typed: string, count: number, size: number): number | null {
  const said = typed.trim();
  if (!/^\d+$/.test(said)) return null;
  const page = Number(said);
  return page >= 1 && page <= pagesOf(count, size) ? page - 1 : null;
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
