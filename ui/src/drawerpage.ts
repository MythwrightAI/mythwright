// Where what the drawer holds has a page of its own, which its head's
// open-out button shows it on in a tab, the drawer put away: a card on its
// board, a row over its table, something running on its own page. A
// drawer is handed it beside its title and body by what opens it there.
//
// Holds nothing of the page, so that its test can read it.

import { tabKey } from './tab.ts';
import type { Tab } from './tab.ts';

/** The page something in the drawer is on: the tab, and the card or the row it is shown at there, where it is one. */
export interface Paged {
  tab: Tab;
  /** A card of the board `tab` is, shown on it as its address shows one. */
  card?: string;
  /** A row of the table `tab` is, shown in its form over it as its address shows one. */
  row?: string;
}

/**
 * Whether the drawer offers to open what it holds in a tab of its own:
 * only where that has a page (`page`), and not where that page is the tab
 * showing already, which holds it as it is (a card opened on its own board).
 */
export function opensOut(page: Paged | undefined, showing: string): boolean {
  return page !== undefined && tabKey(page.tab) !== showing;
}
