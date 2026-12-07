// What the bar over the one thing that shows in a browser says of it
// (`PlaceBar` in `workbench.tsx`), where that is not what its tab says.
//
// A project's board, table, library, mockups, repo and Git name themselves
// at the head of their page (`Titled`, "Shop docs  2 documents  in docs/"):
// said in the bar over it too, a library's name was the bar's whole path and
// read twice (card 1015). The bar says where it is instead, its project, as a
// path says where a page is before the page's own name. Anything else is
// said as its tab says it.
//
// Holds nothing of the page, so that its test can read it.

import type { Tab } from './tab.ts';

/** The kinds of a project's things whose page says in its head what it is called. */
const HEADED: ReadonlySet<Tab['kind']> = new Set(['board', 'table', 'library', 'mockups', 'repo', 'git']);

/** The project the bar over `tab` says it is in, where its page names it in its head; none where the bar says it as its tab does. */
export function placeOf(tab: Tab): string | null {
  return HEADED.has(tab.kind) && 'project' in tab ? tab.project : null;
}
