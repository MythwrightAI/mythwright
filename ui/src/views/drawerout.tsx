// The drawer's open-out button: what it holds opened on its own page, in a
// tab, and the drawer put away (`drawerpage.ts` says where it has one).

import type { Paged } from '../drawerpage.ts';
import { drawer, openTab } from '../store.ts';
import { showRow } from './records.tsx';

/** Opens what the drawer held where it has a page of its own: a card on its board, a row in its form over its table, anything else as its page. */
export function openedOut(page: Paged | undefined): void {
  if (!page) return;
  // Put away first, so that it is kept for no tab: the page it opens on is where it is now.
  drawer.value = null;
  const { tab } = page;
  if (tab.kind === 'board' && page.card) openTab(tab, { item: page.card });
  else if (tab.kind === 'table' && page.row) showRow(tab.project, tab.name, page.row);
  else openTab(tab);
}
