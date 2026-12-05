// A table's views as the side panel lists them under the table (card 929; the owner, 2026-12-04, of a table that
// unfolded into hundreds of rows): a table unfolds into its views, each with its layout's mark and its name, and a view
// into its rows, in that view's own filter and sort, a window at a time (`views/viewrows.tsx`).
//
// The views are those its page offers, in its order (`useViews` in `views/laid.tsx`): where the table keeps no view
// everybody sees, its own look stands first, before the reader's own. A table with one view has its rows straight under
// it, as a database in Notion's sidebar with one view lists its pages under it: a line that says only the one way it is
// laid out would be a level that tells nothing. With two or more, each view is a line, as Notion lists a database's views.

import { isPrivate } from './drafts.ts';
import { offered, titled } from './table.ts';
import type { Sort, View } from './table.ts';
import { sortsOf } from './viewfilter.ts';

/**
 * One view as a line under its table: what it is called, the view its rows are read in (none: the table's own look),
 * the order they are read in (a reader asks a window in the view's sorts, as its page does: the daemon holds a window
 * to a view's filter, and sorts it as it is asked), its layout and whether it is the reader's alone.
 */
export interface ViewLine {
  name: string;
  label: string;
  read: string | null;
  sorts: Sort[];
  kind: string;
  own: boolean;
}

/** The views of a table as lines under it, in its page's order; `first` is the layout its own look has, `order` whether an order is offered. */
export function viewLinesOf(table: { name: string; views: View[] }, first: string, order: boolean): ViewLine[] {
  const look: View = { name: table.name, kind: first, by: null };
  const views = table.views.some((one) => !isPrivate(one)) ? table.views : [look, ...table.views];
  return offered(views, order).map((view) => ({ name: view.name, label: titled(view.name), read: view === look ? null : view.name, sorts: sortsOf(view), kind: view.kind, own: isPrivate(view) }));
}

/** Whether a table's views are lines of their own under it: not for one with a single view, whose rows stand straight under it. */
export const viewsAreLines = (lines: ViewLine[]): boolean => lines.length > 1;

/** What a view with no rows says, unfolded. */
export const NO_ROWS = 'No rows in this view';
