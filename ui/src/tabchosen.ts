// Which tab of a page's tabs block each reader chose last (`tabsblock.ts`):
// theirs, kept in this browser under their account, as the threads they
// folded are (`threadfoldkept.ts`), so that the page read again, or another
// tab of it, opens at the tab they left, and somebody else signed in here
// starts at the first. Only a choice of another than the first is kept, at
// most `KEPT` of them, the latest chosen last.

import { effect, signal } from '@preact/signals';
import { me } from './store.ts';

/** The most choices kept for one account: the oldest go first. */
export const KEPT = 400;

const savedAs = (actor: string): string => `client.tabchosen:${actor}`;

/** The tab chosen in each block, by its name, by what the block is kept by (`tabsKey`). */
const chosen = signal<Record<string, string>>({});

function read(actor: string | null): Record<string, string> {
  if (actor === null || typeof localStorage === 'undefined') return {};
  try {
    const kept = JSON.parse(localStorage.getItem(savedAs(actor)) ?? '{}') as unknown;
    if (kept === null || typeof kept !== 'object' || Array.isArray(kept)) return {};
    return Object.fromEntries(Object.entries(kept).filter((entry): entry is [string, string] => typeof entry[1] === 'string'));
  } catch {
    return {};
  }
}

// What is kept for whoever is signed in now, read again as somebody else signs in.
effect(() => {
  chosen.value = read(me.value?.actor ?? null);
});

/** The tab last chosen in the block kept by `key`, by its name; nothing where none was. */
export const tabChosen = (key: string): string | null => chosen.value[key] ?? null;

/** Keeps the tab chosen in the block kept by `key`; the first (`first`) is how a block starts, and nothing to keep. */
export function chooseTab(key: string, title: string, first: boolean): void {
  const { [key]: _gone, ...rest } = chosen.peek();
  const entries = Object.entries(rest);
  if (!first) entries.push([key, title]);
  const next = Object.fromEntries(entries.slice(-KEPT));
  chosen.value = next;
  const actor = me.value?.actor;
  if (!actor) return;
  try {
    localStorage.setItem(savedAs(actor), JSON.stringify(next));
  } catch {
    /* not remembered */
  }
}
