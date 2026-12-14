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

/** A row asked to be shown by where it is (its address, a link, a search's hit, a new tab), which its table is brought
 *  to as it shows; one opened over a table already showing (a press, what an automation acted on) is marked where it
 *  is, and the table is left where it was. */
export const bringing = signal<string | null>(null);

/** The row of the drawer the view of its table leaves out, while that is so. */
export const notInView = signal<Unshown | null>(null);

/** The row of a table a drawer is open on, by what the drawer says it is the page of: nothing for any other. */
export function openedRow(page: Paged | undefined, project: string, name: string): string | null {
  const tab = page?.tab;
  // A row that is a page of its own (card 1114) says that page; it is still its table's row, and marked there.
  if (tab?.kind === 'row') return tab.project === project && tab.name === name ? tab.id : null;
  if (!page?.row || !tab || tab.kind !== 'table' || tab.project !== project || tab.name !== name) return null;
  return page.row;
}

/** Each cell of a marked table row told where the row begins, from where the cell does (`--from`): the cells' layers,
 *  each scaled from there, sweep in as one across the row (`table.css`; card 1024). Told again whenever the row is laid
 *  out another width while it is marked: a table is first laid out by what is in it and then by its columns' widths
 *  (card 1315), which moves the cells after its empty column (the `+`, a button's) as the sweep begins. */
export function sweepFrom(row: HTMLTableRowElement | null): void {
  if (!row) return;
  placeFrom(row);
  if (typeof ResizeObserver === 'undefined' || watched.has(row)) return;
  const laid = new ResizeObserver(() => {
    if (row.isConnected && row.getAttribute('aria-current') === 'true') return placeFrom(row);
    laid.disconnect();
    watched.delete(row);
  });
  watched.add(row);
  laid.observe(row);
}

// The rows watched for a width of their own while they are marked: one watch each, however often the row is marked.
const watched = new WeakSet<HTMLTableRowElement>();

function placeFrom(row: HTMLTableRowElement): void {
  const left = row.getBoundingClientRect().left;
  for (const cell of row.cells) cell.style.setProperty('--from', `${left - cell.getBoundingClientRect().left}px`);
}
