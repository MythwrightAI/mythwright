// The drawer's open-out button: what it holds opened on its own page, in a
// tab, and the drawer put away (`drawerpage.ts` says where it has one).

import type { Paged } from '../drawerpage.ts';
import { drawer, openTab, partMissing } from '../store.ts';

/** Opens what the drawer held where it has a page of its own: a card on its board, a row in its form over its table, anything else as its page. */
export function openedOut(page: Paged | undefined): void {
  if (!page) return;
  // Put away first, so that it is kept for no tab: the page it opens on is where it is now.
  drawer.value = null;
  const { tab } = page;
  if (tab.kind === 'board' && page.card) openTab(tab, { item: page.card });
  // The table's view is a part of the client of its own, fetched as its row is shown (card 1321).
  else if (tab.kind === 'table' && page.row) {
    const row = page.row;
    void import('./records.tsx').then(({ showRow }) => showRow(tab.project, tab.name, row), partMissing);
  }
  else openTab(tab);
}
