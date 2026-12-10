// The places in the drawer's head that hold what a document peeked at in it shows of itself (card 1218): its path at
// the head's left and its action row at its right (`PageTop`'s `inHead`), each carried there by a portal, so that what
// it does and what it says are as they were.
//
// A page beside the drawer keeps its own row (card 1241; the owner, 2026-12-09: "i think id like to see these right
// hand action buttons (Settings, pin, etc) just get resized with the page its on rather than duplicated onto the
// sideview like that"): it is never carried into the drawer's head. The page narrows as the drawer opens and its row
// ends at its right edge; where the drawer lies over the page instead (a narrow workbench, a split's narrow right
// group), its row ends where the drawer begins (`overBy`, `cramped.ts`). Cards 1013 and 1218 had carried it over
// the drawer, in a band and then in its head.

import { signal } from '@preact/signals';

/** The place in the drawer's head that holds a document's action row, while one is peeked at beside a page. */
export const bandSlot = signal<HTMLElement | null>(null);
/** Said by the place as it is drawn and taken away: one function, so that it is not called again at every drawing. */
export const holdBand = (at: HTMLElement | null): void => {
  if (bandSlot.peek() !== at) bandSlot.value = at;
};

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
 * How much of the page at the workbench's right edge an open drawer lies over, which that page's top row keeps free at
 * its right so that its buttons stay in sight (card 1241): as wide as the drawer (`drawer`, none where none is open)
 * where the workbench gives it no room beside the page (`room`, the `--drawer-room` the workbench takes off that page:
 * nothing, as `drawer.css` says it); nothing where it lies beside the page, which is narrower instead, and nothing on a
 * phone (`phoned`), where the drawer has the screen and is put away to see the page again.
 */
export function overBy(drawer: number | null, room: string, phoned: boolean): number {
  if (drawer === null || phoned) return 0;
  return room.trim() === '' || room.trim() === '0px' ? Math.max(0, Math.round(drawer)) : 0;
}
