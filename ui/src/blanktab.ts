// A new tab, as a browser has one: the + after the last tab of each row
// (`workbench.tsx`) and the command New tab (Ctrl and T in the desktop
// window) open a tab at the end of the row, at the start page, its search
// taking the keyboard.
//
// A new tab is a start page of its own (`home:<n>`, `tab.ts`), and not the
// one start page brought forward. Brought forward, it would leave wherever
// it was (a group of it alone would go with it, giving its room away), and
// the + of one row would take a tab out of another: a browser's new tab
// moves nothing. A new tab is also empty: what it is for is the next thing
// opened, which takes its place (`taking`, in `openTab`), as a browser's
// new tab page is navigated away from; one already open is shown where it
// is and the new tab goes, as a browser's "Switch to this tab" closes it.
// So pressing + and opening something leaves no start page behind.
//
// In a browser the browser's tabs are the tabs (`inplace.ts`): there is no
// row and no +, and the command opens the start page in a tab of the
// browser's own.

import { signal } from '@preact/signals';
import { openApart } from './address.ts';
import { inPlace } from './inplace.ts';
import { groups } from './panes.ts';
import { phone } from './phone.ts';
import { focusGroup, focused, layout, openTab, tabs } from './store.ts';
import { isNewTab, tabKey } from './tab.ts';

/** Which start page's search is to take the keyboard, asked anew each time (so the same one can be asked twice). */
export const searchAsked = signal<{ key: string; ask: number } | null>(null);
let asks = 0;

const ask = (key: string) => (searchAsked.value = { key, ask: (asks += 1) });

/** Opens a new tab at the end of group `into`'s row (the group in use, where none is said), its search taking the keyboard. */
export function newTab(into: string = focused.value): boolean {
  if (inPlace) return (openApart({ kind: 'home' }), true);
  // On a phone every group's tabs are one row (`oneRow`), which ends with the last group's.
  const all = groups(layout.value);
  const entry = phone.value ? all.at(-1) : all.find((one) => one.id === into);
  if (!entry) return false;
  focusGroup(entry.id);
  // A new tab showing there already is where the next would go: another empty one beside it would hold nothing more.
  if (entry.active && isNewTab(entry.active)) return (ask(entry.active), true);
  const n = 1 + Math.max(0, ...tabs.value.map((tab) => (tab.kind === 'home' ? (tab.n ?? 0) : 0)));
  const tab = { kind: 'home', n } as const;
  ask(tabKey(tab));
  openTab(tab);
  return true;
}
