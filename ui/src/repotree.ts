// A project's folder on its Repo page as a tree that unfolds in place, as
// the side panel's tree does: what is in each folder, in the order it is
// drawn, and how much of a folder is drawn at once. What draws it is
// `views/repotree.tsx`.
//
// The entries are those the page has of the project (`trees` in the
// store, read as the side panel's Repo reads them): nothing more is read
// for a folder unfolded. What is drawn is only what is unfolded, and of a
// folder with a great many entries only the first `FIRST`, more a press
// at a time, so a folder of thousands of files is not thousands of rows.

import type { Entry } from './api.ts';
import { parentOf } from './util.ts';

/** How many of a folder's entries are drawn before a line offers more, and how many more each press draws. */
export const FIRST = 200;

/** Folders first, then files, each by name as a person reads names. */
export const inOrder = (a: Entry, b: Entry): number => Number(b.dir) - Number(a.dir) || a.name.localeCompare(b.name);

/** What is directly in each folder, by the folder's path (the top is ''), each in the order it is drawn. */
export function byFolder(entries: Entry[]): Map<string, Entry[]> {
  const under = new Map<string, Entry[]>();
  for (const entry of entries) {
    const parent = parentOf(entry.path);
    const listed = under.get(parent);
    if (listed) listed.push(entry);
    else under.set(parent, [entry]);
  }
  for (const listed of under.values()) listed.sort(inOrder);
  return under;
}

/** The folders unfolded once `path` was turned: unfolded where it was folded, and folded where it was not. */
export function turnedIn(unfolded: string[], path: string): string[] {
  return unfolded.includes(path) ? unfolded.filter((one) => one !== path) : [...unfolded, path];
}

/** What a line that draws more of a folder says: how many more it draws, and how many are left after them. */
export function moreSays(left: number): string {
  const next = Math.min(left, FIRST);
  return next === left ? `Show ${left} more` : `Show ${next} more of ${left}`;
}
