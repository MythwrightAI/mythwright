// What the row of a board's views finds its cards by, for the whole view at
// once, in every way it is laid out: the words typed in its search, which are
// the reader's and kept with nothing, and how they are marked on a card's
// face. Its Filter and Sort are `viewtune.tsx`'s. Nothing here holds the page,
// so that its tests can read it.

import type { Item } from './api.ts';
import { wordsOf, says } from './matching.ts';

/** What somebody is called where a card is given to them: `agent:ada` is ada, where nothing better is known. */
const bare = (actor: string) => actor.replace(/^[a-z]+:/, '');

/**
 * Whether a card has every word typed (in any case) in its id, title,
 * details, labels or whom it is given to, by their name (`named`) or as
 * they are written.
 */
export function sought(item: Item, words: string[], named: (actor: string) => string = bare): boolean {
  if (words.length === 0) return true;
  const who = item.assignee ? [item.assignee, bare(item.assignee), named(item.assignee)] : [];
  return says(words, [item.id, item.title, item.body, item.labels.join('\n'), ...who]);
}

/** The cards that have what was typed, as `sought` finds them: all of them, where nothing is. */
export function soughtIn(items: Item[], typed: string, named?: (actor: string) => string): Item[] {
  const words = wordsOf(typed);
  return words.length === 0 ? items : items.filter((item) => sought(item, words, named));
}

/** A piece of what a card's face says: marked where it is a word that was typed. */
export interface Piece {
  text: string;
  marked: boolean;
}

/** What a card's face says, in pieces, each word typed marked wherever it is, in any case; one piece where none is. */
export function marks(text: string, words: string[]): Piece[] {
  const lower = text.toLowerCase();
  const spans: [number, number][] = [];
  for (const word of words) {
    if (!word) continue;
    for (let at = lower.indexOf(word); at >= 0; at = lower.indexOf(word, at + 1)) spans.push([at, at + word.length]);
  }
  if (spans.length === 0) return [{ text, marked: false }];
  spans.sort((a, b) => a[0] - b[0] || b[1] - a[1]);
  const joined: [number, number][] = [];
  for (const span of spans) {
    const last = joined.at(-1);
    if (last && span[0] <= last[1]) last[1] = Math.max(last[1], span[1]);
    else joined.push([...span]);
  }
  const out: Piece[] = [];
  let from = 0;
  for (const [start, end] of joined) {
    if (start > from) out.push({ text: text.slice(from, start), marked: false });
    out.push({ text: text.slice(start, end), marked: true });
    from = end;
  }
  if (from < text.length) out.push({ text: text.slice(from), marked: false });
  return out;
}
