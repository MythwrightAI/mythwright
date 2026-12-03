// The row of a table a page is, where it is one (a library's document): what a
// relation names it by, so that what is drawn in its text (a Linked entries
// block, `views/namedhere.tsx`) and offered by its `/` menu knows which row
// and which table, where it is only told the page (card 851). The page says it
// as it is drawn (`topicpage.tsx`).

import { signal } from '@preact/signals';

/** The row a page is: of which project and table, and its id. */
export interface PageRow {
  project: string;
  table: string;
  record: string;
}

/** Each page that is a row, by the page's id. */
export const pageRows = signal<Record<string, PageRow>>({});

/** Says the row page `page` is, or that it is none. */
export function sayPageRow(page: string, row: PageRow | null): void {
  const was = pageRows.peek()[page];
  if (was?.record === row?.record && was?.table === row?.table && was?.project === row?.project) return;
  const next = { ...pageRows.peek() };
  if (row) next[page] = row;
  else delete next[page];
  pageRows.value = next;
}
