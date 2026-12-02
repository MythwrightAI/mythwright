// How a thread of comments folds, wherever one is drawn: a card in a
// page's margin, the panel beside a document, a topic's Comments.
//
// A thread folded is its first comment and how many more there are, as
// a line to unfold it by; its newest comment and any that names whoever
// reads it stay in sight, folded or not, each where it stands among the
// rest. A long comment is its first lines and Show more. A thread starts
// folded once it holds more than `FOLD_PAST` comments or one longer than
// about `LONG_LINES` lines, and a long comment, the only one or the newest
// too, starts with its first lines only, but where it names whoever reads. What somebody
// turned from how it starts is theirs, kept by `threadfoldkept.ts`.
//
// Functions of plain values, with their cases (`threadfold.test.ts`).

import { saidIn } from './mentions.ts';

/** A thread of more than this many comments starts folded. */
export const FOLD_PAST = 2;
/** A comment of more than about this many lines is long: it starts as its first lines, and its thread folded. */
export const LONG_LINES = 8;
/** About how many letters a line of a comment holds, in a card or a panel. */
export const MEASURE = 48;

/** What is read of a comment to fold its thread. */
export interface Folding {
  seq: number;
  words: string;
}

/** About how many lines `words` take: each line written, as many times over as it is longer than a line holds. */
export function linesOf(words: string, measure = MEASURE): number {
  return words
    .trim()
    .split('\n')
    .reduce((lines, line) => lines + Math.max(1, Math.ceil(line.length / measure)), 0);
}

/** Whether `words` are long: more than `LONG_LINES` lines. */
export const isLong = (words: string): boolean => linesOf(words) > LONG_LINES;

/** Whether `words` name `handle` (whoever reads them, as `@` and the word their name is written as). */
export function names(words: string, handle: string | null): boolean {
  return handle !== null && handle !== '' && saidIn(words).some((piece) => typeof piece !== 'string' && piece.handle === handle);
}

/** Whether a thread starts folded: more than `FOLD_PAST` comments, or one of them long. */
export function startsFolded(list: readonly Folding[]): boolean {
  return list.length > FOLD_PAST || list.some((one) => isLong(one.words));
}

/** Whether a comment starts as its first lines: a long one, but for one that names whoever reads. */
export function startsShort(words: string, handle: string | null): boolean {
  return isLong(words) && !names(words, handle);
}

/** A line of a thread as it is drawn: a comment, or how many are folded where it stands. */
export type Shown<T> = { comment: T; at: number } | { more: number };

/**
 * A thread as it is drawn: every comment where it is not `folded`;
 * folded, its first, its newest and any that names `handle`, each where
 * it stands, with how many are folded between them. A thread with
 * nothing to fold away is drawn whole either way.
 */
export function shownOf<T extends Folding>(list: readonly T[], folded: boolean, handle: string | null): Shown<T>[] {
  const all = list.map((comment, at) => ({ comment, at }));
  if (!folded) return all;
  const kept = (at: number) => at === 0 || at === list.length - 1 || names(list[at]!.words, handle);
  const drawn: Shown<T>[] = [];
  let more = 0;
  for (const one of all) {
    if (kept(one.at)) {
      if (more > 0) drawn.push({ more });
      more = 0;
      drawn.push(one);
    } else more += 1;
  }
  return drawn;
}

/** Whether a thread folded hides anything: what its fold is offered by. */
export function folds(list: readonly Folding[], handle: string | null): boolean {
  return shownOf(list, true, handle).some((one) => 'more' in one);
}

/** What the line that unfolds a thread says: `1 more`, `3 more`. */
export const moreSaid = (more: number): string => `${more} more`;

/** What a thread's fold is kept by: the record it is on and its first comment. */
export const threadKey = (record: string, first: number): string => `${record}:${first}`;

/** What a comment's fold is kept by: the record it is on and the comment. */
export const wordsKey = (record: string, seq: number): string => `${record}:${seq}:words`;
