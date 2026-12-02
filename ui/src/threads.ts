// What was said on a record, by its threads: each comment that answers
// nothing, with the replies under it, as Notion keeps a discussion.
//
// A reply says what it answers (`parent` of its line of the history: the
// number that was said at), and the daemon puts one that answers a reply
// under that reply, a few deep, as a forum's are. Here a thread is flat:
// every reply whose chain begins with a comment is under that comment, oldest
// first, and a reply is always written to the comment its thread begins with.
// Past three, the earlier replies of a thread fold behind a line that says how
// many they are, so that what was said last stays in view.

import type { Comment } from './journey.ts';
import type { HistoryLine } from './api.ts';

/** A comment that answers nothing, and the replies under it, oldest first. */
export interface Thread {
  top: Comment;
  replies: Comment[];
}

/** How many replies of a thread are shown before the earlier ones fold. */
export const SHOWN = 3;

/** What a line of something said answers, by the number that was said at: nothing for one that answers nothing. */
export function parentOf(line: HistoryLine): number | null {
  const parent = line.data?.parent;
  return typeof parent === 'number' && Number.isFinite(parent) ? parent : null;
}

/**
 * The threads of a record's comments, by their first comments' order: a
 * reply is under the comment its chain of replies begins with, and one whose
 * chain leads to nothing said there before it begins a thread of its own.
 */
export function threadsOf(comments: Comment[]): Thread[] {
  const bySeq = new Map(comments.map((one) => [one.line.seq, one]));
  // What a reply answers was said before it, so each step goes back and the walk ends.
  const topOf = (one: Comment): Comment => {
    let at = one;
    for (;;) {
      const parent = parentOf(at.line);
      const above = parent === null || parent >= at.line.seq ? undefined : bySeq.get(parent);
      if (!above) return at;
      at = above;
    }
  };
  const threads = new Map<number, Thread>();
  const order: Thread[] = [];
  for (const one of [...comments].sort((a, b) => a.line.seq - b.line.seq)) {
    const top = topOf(one);
    if (top === one) {
      const thread = { top: one, replies: [] };
      threads.set(one.line.seq, thread);
      order.push(thread);
    } else {
      threads.get(top.line.seq)?.replies.push(one);
    }
  }
  return order;
}

/**
 * Which replies of a thread are drawn: all of them where it is unfolded, has
 * no more than `SHOWN`, or one folded away is the one marked (`at`, opened from
 * somebody's inbox); otherwise the last `SHOWN`, and how many are folded
 * before them.
 */
export function folded(replies: Comment[], open: boolean, at: number | null = null): { hidden: number; shown: Comment[] } {
  const hidden = replies.length - SHOWN;
  if (open || hidden <= 0 || replies.slice(0, hidden).some((one) => one.line.seq === at)) return { hidden: 0, shown: replies };
  return { hidden, shown: replies.slice(hidden) };
}

/** What the line that unfolds a thread says: `1 more reply`, `4 more replies`. */
export function moreCalled(hidden: number): string {
  return hidden === 1 ? '1 more reply' : `${hidden} more replies`;
}

/** What a reply's box is called, for whoever hears it read out: of the comment it answers, by who said it. */
export function replyCalled(who: string): string {
  return who ? `Reply to ${who}` : 'Reply';
}
