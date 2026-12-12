// Which document the drawer peeks at, by the drawer: out of `docpeek.tsx` (card 1321), so that the shell asks it
// without the page's view, which is a part of the client of its own.

import type { Drawer } from '../store.ts';

/** The drawers that are a document peeked at, by the library and row each is of. */
export const peeks = new WeakMap<Drawer, { project: string; library: string; record: string }>();

/** The document the drawer `now` peeks at, where it is one. */
export function peekOf(now: Drawer | null): { project: string; library: string; record: string } | null {
  return now ? (peeks.get(now) ?? null) : null;
}

