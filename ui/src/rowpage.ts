// A row's page (card 1114, decision 0022): as Notion's database rows are pages, every row of a table the factory's
// journal keeps has a page of writing under its properties, kept in the row as its `page` (`typed::paged` in the
// daemon, whose cases these follow). A board's card, a page of a wiki and a library's document are pages already; a
// table kept outside the factory has nowhere to keep one; a table whose rows only what keeps it writes offers its
// pages read only. Holds nothing of the page, so that its tests can read it.

import { byHand } from './byhand.ts';
import type { Written } from './byhand.ts';

/** The field a row's page is kept in, which no table declares. */
export const PAGE = 'page';

/** How a table's rows stand to having a page: written in, read only, kept outside the factory, or pages already. */
export type Paged = 'written' | 'kept' | 'outside' | 'own';

/** As much of a table as this goes by. */
export interface Pageable extends Written {
  name: string;
  store: string;
  model?: string | null;
  fields: { name: string }[];
}

/** How the rows of `table` stand to having a page. */
export function pagedOf(table: Pageable): Paged {
  if (table.name === 'board' || table.model === 'topic' || table.fields.some((field) => field.name === PAGE)) return 'own';
  if (table.store === 'documents' || table.store === 'mockups') return 'own';
  if (table.store !== 'local') return 'outside';
  return byHand(table) ? 'written' : 'kept';
}

/** Whether its rows have a page to show: one written in, or one read. */
export const hasPage = (table: Pageable): boolean => ['written', 'kept'].includes(pagedOf(table));

/** What the mark on a table's line says, where its row's page says something (card 1131; a window's `paged`). */
export const PAGED_SAID = 'Its page has something written in it';

/** What a row's page says where nothing is written in it, to whoever may only read it. */
export const EMPTY_READ = 'Nothing is written on this page.';

/** What a row's page says where nothing is written in it yet, to whoever writes it. */
export const EMPTY_WRITE = 'Write anything here: notes, a draft, what it is about. Press / for blocks.';

/** What the page of a row is said as, beside its table, where it is the row's own tab. */
export function rowTitle(called: unknown, id: string): string {
  return typeof called === 'string' && called.trim() ? called.trim() : id;
}
