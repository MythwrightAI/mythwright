// The size of the text of a page read in the drawer beside another (card 1218; the owner, 2026-12-09: "just make it so
// the setting/formatting buttons apply to the drawer page"). A page peeked at in the drawer has its own Design in the
// drawer's head (`views/peekdesign.tsx`), whose For you's Text is that page's alone: the page under it keeps the size its own Aa chose, kept with the
// account (`appearancekept.ts`). Kept in this browser for every page read in the drawer, until another is chosen there;
// nothing chosen, the drawer's pages read at the account's size, as the rest. Worn as `data-read-text` on the drawer
// and `--drawer-read-size` (`appearance.css`).

import { signal } from '@preact/signals';
import { readSize } from './appearance.ts';

/** Where it is kept, in this browser. */
const KEPT = 'client.drawer.text';

/** The text chosen for what is read in the drawer: a word of Text (`appearance.ts`), or nothing where none was chosen. */
export const drawerText = signal<string | null>(
  ((): string | null => {
    try {
      return typeof localStorage === 'undefined' ? null : localStorage.getItem(KEPT);
    } catch {
      return null;
    }
  })(),
);

/** Chooses it, and keeps it. */
export function chooseDrawerText(word: string): void {
  drawerText.value = word;
  try {
    localStorage.setItem(KEPT, word);
  } catch {
    /* not remembered */
  }
}

/** What the drawer wears for it: its attribute, and the size its text is read at (none for the usual, the theme's own). */
export function drawerWorn(word: string | null): { 'data-read-text'?: string; style?: Record<string, string> } {
  if (word === null) return {};
  const size = readSize(word);
  return size ? { 'data-read-text': word, style: { '--drawer-read-size': size } } : { 'data-read-text': word };
}
