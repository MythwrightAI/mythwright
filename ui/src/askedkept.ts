// The agent somebody asked last about words of a page (Ask on the bar, or a
// comment of theirs that names an agent: `askedof.ts`), kept in this browser
// under their account, so that the next Ask names it again.

import { me } from './store.ts';

const savedAs = (): string | null => (me.value ? `client.asked:${me.value.actor}` : null);

/** The agent asked last, by its name: nothing where none was. */
export function lastAsked(): string | null {
  const key = savedAs();
  if (!key) return null;
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

/** Keeps `name` as the agent asked last. */
export function keepAsked(name: string): void {
  const key = savedAs();
  if (!key) return;
  try {
    localStorage.setItem(key, name);
  } catch {
    /* not remembered */
  }
}
