// What is said on a record while it is on its way (`onway.ts`), as its
// comments are drawn: each one a comment of its own, drawn where it lands
// (its thread's last, or a thread of its own after the others) until the
// record's history read again holds it. Known from a comment read by a number
// below every line's, which none is (`sending`). Nothing of the page is here,
// so that its cases can read it.

import type { Anchor } from './anchors.ts';
import type { Comment } from './journey.ts';
import type { Read, Sending } from './sending.ts';
import type { Thread } from './threads.ts';
import { parentOf } from './threads.ts';

/** What a comment on its way carries beside its words. */
export type Carried = { public?: boolean; on?: Anchor };

/** What a history line on its way is said to be: nothing that happened, and no line the daemon keeps. */
export const ON_ITS_WAY = 'comment.sending';

/** As much of the comments read as tells whether one is one on its way. */
export function readOfComments(list: readonly Comment[]): Read[] {
  return list.map(({ line, said }) => ({ id: line.seq, parent: parentOf(line), by: line.actor, body: said.words }));
}

/** Whether a comment drawn is one on its way. */
export function isSending(comment: Comment): boolean {
  return comment.line.topic === ON_ITS_WAY;
}

/** Each one on its way as a comment is drawn, by a number of its own below every line's. */
export function asComments(sending: readonly Sending<number, Carried>[]): Comment[] {
  return sending.map((one) => ({
    line: { seq: -one.key, ts: one.at, topic: ON_ITS_WAY, actor: one.by, who: one.who, said: '', data: one.parent === null ? {} : { parent: one.parent } },
    said: { who: one.who, words: one.body, asks: false, answers: false, public: one.with?.public === true, ...(one.with?.on ? { on: one.with.on } : {}), ...(one.parent === null ? {} : { parent: one.parent }) },
  }));
}

/**
 * The threads with those on their way where each lands: one in reply under the thread that holds what it answers,
 * last; one that answers nothing, or what is not there (taken away meanwhile), a thread of its own after the rest.
 */
export function withComing(threads: readonly Thread[], coming: readonly Comment[]): Thread[] {
  const drawn = threads.map((thread) => ({ top: thread.top, replies: [...thread.replies] }));
  for (const one of coming) {
    const parent = parentOf(one.line);
    const under = parent === null ? undefined : drawn.find((thread) => thread.top.line.seq === parent || thread.replies.some((reply) => reply.line.seq === parent));
    if (under) under.replies.push(one);
    else drawn.push({ top: one, replies: [] });
  }
  return drawn;
}
