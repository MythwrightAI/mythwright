// The place in the drawer's head that holds a page's action row (card 1218; before it, a band over the drawer, card
// 1013). Every drawer beside a page rises over that page's top row (`drawertop.ts`): a page's own drawer carries the
// page's row (Source, Aa, its link, its pin, its gear) into its head, and a document peeked at in the drawer puts its
// own there (`PageTop`'s `inHead`). The row is the same element, carried there by a portal: what it does and what it
// says are as they were.
//
// `drawertop.ts` says which page's row that is (`bandOf`) as it decides; the drawer's head says where the place is
// (`bandSlot`) as it is drawn (`app.tsx`). A row asks `useBanded` where it is drawn, from a mark it leaves where it
// stands in its page.

import { signal } from '@preact/signals';

/** The place in the drawer's head that holds a page's action row, while a drawer is open beside a page. */
export const bandSlot = signal<HTMLElement | null>(null);
/** Said by the band as it is drawn and taken away: one function, so that it is not called again at every drawing. */
export const holdBand = (at: HTMLElement | null): void => {
  if (bandSlot.peek() !== at) bandSlot.value = at;
};
/** The page at the workbench's right edge whose action row the drawer's head holds, while its own drawer is open beside it. */
export const bandOf = signal<HTMLElement | null>(null);

/** The class of the mark an action row leaves where it stands in its page. */
export const MARK = 'acts-mark';

/**
 * Where an action row is drawn: the drawer's head, where `mark` is the first mark of the page whose row it holds;
 * otherwise nothing, and the row is drawn where it stands.
 */
export function bandFor(mark: HTMLElement | null, page: HTMLElement | null, slot: HTMLElement | null): HTMLElement | null {
  if (!mark || !page || !slot) return null;
  return page.querySelector(`.${MARK}`) === mark ? slot : null;
}

/** As `bandFor`, read from the signals, so that a row is drawn again as the band or its page changes. */
export function useBanded(mark: HTMLElement | null): HTMLElement | null {
  return bandFor(mark, bandOf.value, bandSlot.value);
}

/**
 * The place in the drawer's head where a document peeked at in it says where it is (the owner, 2026-12-07: "breadcrumb
 * should be up a level, across from the collapse/open in new tab buttons"): its path is carried there by a portal, as
 * its action row is to the head's other end.
 */
export const whereSlot = signal<HTMLElement | null>(null);
/** Said by the drawer's head as the slot is drawn and taken away. */
export const holdWhere = (at: HTMLElement | null): void => {
  if (whereSlot.peek() !== at) whereSlot.value = at;
};

/**
 * Whether the page's action row is carried into the drawer's head: only for the page's own drawer (`own`), which covers
 * that row on its side, beside the page or over it where there is no room for both; never on a phone (`phoned`), where
 * the drawer has the screen and says what it is of, and is put away to see the page again.
 */
export function carriesRow(own: boolean, phoned: boolean): boolean {
  return own && !phoned;
}

/**
 * How much room the drawer's head keeps at its right while it holds the page's row (card 1166): as much as the row had
 * at its right in its page, from the page's right edge to where the row's buttons end, its padding and the page's
 * scrollbar, so that carried into the head they end where they ended in the page and the gear stays under the pointer
 * that pressed it.
 */
export function bandEnd(page: { right: number }, row: { right: number }, padding: number): number {
  return Math.max(0, page.right - (row.right - padding));
}

/** How far under the drawer's top the middle of the head holding the page's row is: the row's middle, as it stood in its page, and never less than half a row. */
export function rowMiddle(drawerTop: number, mark: { top: number; bottom: number }, least = 14): number {
  return Math.max(least, Math.round(((mark.top + mark.bottom) / 2 - drawerTop) * 2) / 2);
}
