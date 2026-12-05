// Which threads of comments, and which long comments, somebody folded or
// unfolded from how each starts (`threadfold.ts`): theirs, kept in this
// browser under their account, so that a page read again, or another tab
// of it, draws them as they were left, and somebody else signed in here
// starts as each starts. Only what was turned is kept, at most `KEPT` of
// it, the latest turned last; what is no longer drawn is let go of with
// the oldest.

import { effect, signal } from '@preact/signals';
import { me } from './store.ts';

/** The most turns kept for one account: the oldest go first. */
export const KEPT = 400;

const savedAs = (actor: string): string => `client.threadfolds:${actor}`;

/** What each key was turned to: `true` folded, `false` open. */
const turned = signal<Record<string, boolean>>({});

function read(actor: string | null): Record<string, boolean> {
  if (actor === null || typeof localStorage === 'undefined') return {};
  try {
    const kept = JSON.parse(localStorage.getItem(savedAs(actor)) ?? '{}') as unknown;
    if (kept === null || typeof kept !== 'object' || Array.isArray(kept)) return {};
    return Object.fromEntries(Object.entries(kept).filter((entry): entry is [string, boolean] => typeof entry[1] === 'boolean'));
  } catch {
    return {};
  }
}

/** The threads seen open here since the page was opened, whole for being short or opened by hand: growing folds none of them. */
const open = new Set<string>();

// What is kept for whoever is signed in now, read again as somebody else signs in.
effect(() => {
  turned.value = read(me.value?.actor ?? null);
  open.clear();
});
const current = (): Record<string, boolean> => turned.value;

/** Whether what `key` folds is folded: as it was turned, else as it starts (`usual`), but for a thread seen open here. */
export function isFolded(key: string, usual: boolean): boolean {
  return current()[key] ?? (usual && !open.has(key));
}

/** Says the thread of `key` is drawn open: a comment said in it, by anybody, does not fold it under whoever reads it. */
export function sawOpen(key: string): void {
  open.add(key);
}

/** Folds what `key` folds where it is open, and opens it where it is folded (`usual` saying how it starts). */
export function turnFold(key: string, usual: boolean): void {
  const was = current();
  const now = !(was[key] ?? (usual && !open.has(key)));
  if (now) open.delete(key);
  const { [key]: _gone, ...rest } = was;
  const entries = Object.entries(rest);
  // Turned back to how it starts is nothing to keep.
  if (now !== usual) entries.push([key, now]);
  const next = Object.fromEntries(entries.slice(-KEPT));
  turned.value = next;
  const actor = me.value?.actor;
  if (!actor) return;
  try {
    localStorage.setItem(savedAs(actor), JSON.stringify(next));
  } catch {
    /* not remembered */
  }
}

/** Turns the thread whose fold holds `el`, or the card being written in a page's margin: whether there was one to turn. */
export function turnFoldAt(el: Element | null): boolean {
  const found = el?.closest<HTMLElement>('[data-fold-key]') ?? document.querySelector<HTMLElement>('.topic-margin-card.active [data-fold-key]');
  const key = found?.dataset.foldKey;
  if (!found || !key) return false;
  turnFold(key, found.dataset.foldUsual === 'true');
  return true;
}
