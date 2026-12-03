// A table's rows a page at a time, where its view says how many a page shows
// (`pages`, its load limit: `paging.ts`). What the table draws is as it is
// without pages (`windowed.tsx`), held to the page each band is on: a band
// is as many rows as its page has, its rows are those of the page, and what
// is asked of the daemon is asked inside the page's ends. A view gathered by
// no column has its pager at the table's foot; each band of one gathered by
// a column has its own beside its head, as each column of a board has
// (`views/boardcolumn.tsx`). The same pager is drawn for both (`Pager`).
//
// Which page each band is on is the reader's, kept by the tab, and goes
// back to the first once the view shows other rows (another filter, sort,
// size or view).

import type { ComponentChildren } from 'preact';
import { pageIn, pageSaid, pagesOf, spanOf, turned } from '../paging.ts';
import type { Pages } from '../paging.ts';
import type { Span } from '../rowsread.ts';
import type { Row } from '../table.ts';
import { useEffect, useRef } from 'preact/hooks';
import { PageSize } from './pagesize.tsx';
import type { Sizes } from './pagesize.tsx';
import { useKept } from './returned.tsx';
import { signs } from './signs.tsx';

/** A band as a table draws it: its key and how many rows it has. */
interface Drawn {
  key: string;
  count: number;
  open: boolean;
  headed: boolean;
}

/** What a table draws from, as `windowed.tsx` has it, with the page each band is on where it is read a page at a time. */
export interface PagedDrawing {
  bands: Drawn[];
  head: (key: string) => ComponentChildren;
  rowAt: (key: string, rank: number) => Row | undefined;
  unfold: (key: string) => void;
  /** Where a band's page is among every row of it, where the view is read a page at a time. */
  span?: (key: string) => Span | null;
}

/** Which page of each band a reader is on, and what moves one. */
export interface PagesAt {
  at: (key: string) => number;
  go: (key: string, page: number) => void;
}

/** The pages kept by the tab, for what a view shows (`shows`) as it is said when they are asked: the first of each once it shows other rows. */
export function useKeptPages(name = 'rows.pages'): (shows: string) => PagesAt {
  const [kept, setKept] = useKept<{ shows: string; pages: Pages }>(name, { shows: '', pages: {} });
  // What the view showed when it was last drawn. Once it shows other rows the pages kept are let go of, so that coming
  // back to what it showed before (the words searched for taken away) is the first page too, as Notion has it.
  const asked = useRef<string | null>(null);
  useEffect(() => {
    if (asked.current !== null && asked.current !== kept.shows) setKept({ shows: asked.current, pages: {} });
  });
  return (shows) => {
    asked.current = shows;
    const pages = kept.shows === shows ? kept.pages : {};
    return {
      at: (key) => pages[key] ?? 0,
      go: (key, page) => setKept((was) => ({ shows, pages: turned(was.shows === shows ? was.pages : {}, key, page) })),
    };
  };
}

/** The page each band of a view is on, kept by the tab, and what moves one; the first of each once the view shows other rows. */
export function usePages(shows: string): PagesAt {
  return useKeptPages()(shows);
}

/**
 * What a table draws once each band is held to its page of `size` rows:
 * its count that page's, its rows from where the page begins, and a band's
 * head with its pager beside it. `whole` is whether every row was counted.
 */
export function pagedDrawing(drawing: PagedDrawing, size: number, pages: PagesAt, whole: boolean, sizes?: Sizes): PagedDrawing {
  const count = (key: string) => drawing.bands.find((band) => band.key === key)?.count ?? 0;
  const span = (key: string): Span => spanOf(pages.at(key), count(key), size);
  return {
    bands: drawing.bands.map((band) => ({ ...band, count: span(band.key).to - span(band.key).from })),
    head: (key) => (
      <span class="band-paged">
        {drawing.head(key)}
        {pagesOf(count(key), size) > 1 && <Pager of={key} page={pages.at(key)} count={count(key)} size={size} whole={whole} sizes={sizes} go={(page) => pages.go(key, page)} />}
      </span>
    ),
    rowAt: (key, rank) => drawing.rowAt(key, rank + span(key).from),
    unfold: drawing.unfold,
    span,
  };
}

/**
 * Previous, which page of how many, Next, and how many a page shows: under a table, beside a
 * band's head, at the foot of a board's column. Its buttons are found by
 * the keys that turn a page (`view.page-next`, `view.page-prev` in
 * `commandlist.ts`), by `data-pager`.
 */
export function Pager({ of, page, count, size, whole = true, go, what, sizes }: { of: string; page: number; count: number; size: number; whole?: boolean; go: (page: number) => void; what?: string; sizes?: Sizes }) {
  const at = pageIn(page, count, size);
  const last = pagesOf(count, size) - 1;
  const said = pageSaid(at, count, size, whole);
  return (
    <span class="pager" role="group" aria-label={what ? `Pages of ${what}` : 'Pages'} data-pager={of} data-page={at}>
      <button type="button" class="ghost icon pager-prev" aria-label="Previous page" title="Previous page: Alt and Page Up" disabled={at <= 0} onClick={() => go(at - 1)}>
        {signs.back(14)}
      </button>
      <span class="pager-said faint" aria-live="polite">
        {said}
      </span>
      <button type="button" class="ghost icon pager-next" aria-label="Next page" title="Next page: Alt and Page Down" disabled={at >= last} onClick={() => go(at + 1)}>
        {signs.on(14)}
      </button>
      {sizes && <PageSize size={size} sizes={sizes} />}
    </span>
  );
}
