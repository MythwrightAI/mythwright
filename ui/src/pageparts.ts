// A page opened at one of its parts: a line under a Factory line of the
// side panel (`views/factoryparts.tsx`) opens Activity at Recent runs, the
// API page at an area, the Trash at its files. The page hears what was
// asked of its kind (`usePartAsked`) and goes there: a page of tabs shows
// that tab, a long page scrolls its part (`[data-part]`) into view.

import { signal } from '@preact/signals';
import { useEffect } from 'preact/hooks';
import { openTab } from './store.ts';
import type { Tab } from './tab.ts';

/** The part last asked for, of which kind of page, and when, so that asking for the same again is heard again. */
export const partAsked = signal<{ kind: string; part: string; asked: number } | null>(null);

/** Opens `tab` at its part `part`. */
export function openPart(tab: Tab, part: string): void {
  openTab(tab);
  askPart(tab.kind, part);
}

/** Asks pages of `kind` for their part `part`: heard where one is drawn, and by the next drawn (an address that says a part). */
export function askPart(kind: string, part: string): void {
  partAsked.value = { kind, part, asked: Date.now() };
}

/** Does `go` with each part asked for of pages of `kind`, as it is asked and as the page is drawn after it was. */
export function usePartAsked(kind: string, go: (part: string) => void): void {
  const asked = partAsked.value;
  useEffect(() => {
    if (!asked || asked.kind !== kind) return;
    go(asked.part);
  }, [asked?.asked]);
}

/** Scrolls the part `part` of the page in `root` into view, once it is drawn. */
export function scrollToPart(root: ParentNode | null, part: string): void {
  let tries = 0;
  const look = () => {
    const found = (root ?? document).querySelector(`[data-part="${CSS.escape(part)}"]`);
    if (found) return found.scrollIntoView({ block: 'start', behavior: 'smooth' });
    if (++tries < 30) requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
}
