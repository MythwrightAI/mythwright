// The band over an open drawer beside the page (card 1013; the owner, 2026-12-06: "make sure the buttons/dates/top
// right actions stay on the end (above the drawer)"). The page beside the drawer is narrowed by the drawer's width,
// so its action row (when it was edited, Follow, Share, its link, its pin, its gear) would end at the drawer's left
// edge with the room over the drawer empty; and a page clips what reaches past its edge, so the row cannot simply be
// drawn wider. While a drawer is open beside the page at the workbench's right edge, that page's action row is drawn
// in a band of the main area over the drawer instead, at the window's right end and on the line it was on, and the
// drawer begins under it (`drawertop.ts`). The row is the same element, carried there by a portal: what it does and
// what it says are as they were.
//
// `drawertop.ts` says which page that is (`bandOf`) as it measures; the band says where it is (`bandSlot`) as it is
// drawn (`app.tsx`). A row asks `useBanded` where it is drawn, from a mark it leaves where it stands in its page.

import { signal } from '@preact/signals';

/** The band over the drawer, while one is open. */
export const bandSlot = signal<HTMLElement | null>(null);
/** Said by the band as it is drawn and taken away: one function, so that it is not called again at every drawing. */
export const holdBand = (at: HTMLElement | null): void => {
  if (bandSlot.peek() !== at) bandSlot.value = at;
};
/** The page at the workbench's right edge whose action row the band holds, while a drawer is open beside it. */
export const bandOf = signal<HTMLElement | null>(null);

/** The class of the mark an action row leaves where it stands in its page. */
export const MARK = 'acts-mark';

/**
 * Where an action row is drawn: the band, where `mark` is the first mark of the page the band holds the row of;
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
 * a page's action row is to the band.
 */
export const whereSlot = signal<HTMLElement | null>(null);
/** Said by the drawer's head as the slot is drawn and taken away. */
export const holdWhere = (at: HTMLElement | null): void => {
  if (whereSlot.peek() !== at) whereSlot.value = at;
};
