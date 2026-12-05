// The row whose drawer is open, found in its table (card 976; the owner, 2026-12-05: "when we open in new tab can we go
// to the entry and highlight it on the table too?"): marked where it is drawn, the table brought to it, and, where the
// view leaves it out, said so in the drawer's head with a way to show it.
import { signal } from '@preact/signals';
import type { Paged } from './drawerpage.ts';

/** A row the view showing its table leaves out: which, why in words, and what shows it. */
export interface Unshown {
  id: string;
  said: string;
  show: () => void;
}

/** The row of the drawer the view of its table leaves out, while that is so. */
export const notInView = signal<Unshown | null>(null);

/** The row of a table a drawer is open on, by what the drawer says it is the page of: nothing for any other. */
export function openedRow(page: Paged | undefined, project: string, name: string): string | null {
  const tab = page?.tab;
  if (!page?.row || !tab || tab.kind !== 'table' || tab.project !== project || tab.name !== name) return null;
  return page.row;
}
