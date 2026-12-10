// A reply on its way: drawn faint where it will land from the moment Post
// is pressed until the topic read again holds it, so that what was written
// never leaves the page while it is sent (card 1243). Once the daemon has
// answered it is known by the number it was said at; before then (the topic
// may be read again on the event the reply makes, before the answer comes
// back) by who said it, under what, in which words, said after the last
// reply read as it was posted. The reply read back takes its place, and it
// is never drawn twice. Nothing of the page is here, so that its cases can
// read it.

/** A reply on its way to a topic. */
export interface Sending {
  /** Its own, given as Post is pressed. */
  key: number;
  topic: string;
  /** The reply it answers, by the number that one was said at; nothing for the topic's own. */
  parent: number | null;
  body: string;
  /** Who says it: their actor, and as they are named. */
  by: string;
  who: string;
  /** The largest number of the topic's replies read as it was posted: it is said after. */
  after: number;
  /** The number the daemon said it at, once it answered; nothing until then. */
  seq: number | null;
}

/** As much of a reply read as tells which it is. */
export interface Read {
  seq: number;
  parent: number | null;
  by: string | null;
  body: string;
}

/** Whether `reply`, read, is the one `one` became. */
export function became(one: Sending, reply: Read): boolean {
  if (one.seq !== null) return reply.seq === one.seq;
  return reply.seq > one.after && reply.by === one.by && reply.parent === one.parent && reply.body === one.body;
}

/** Those of `topic` still to be drawn: every one its replies as read do not hold yet. */
export function stillSending(sending: readonly Sending[], topic: string, replies: readonly Read[]): Sending[] {
  return sending.filter((one) => one.topic === topic && !replies.some((reply) => became(one, reply)));
}

/** Those of `topic` its replies as read now hold: done with. */
export function sentAndRead(sending: readonly Sending[], topic: string, replies: readonly Read[]): Sending[] {
  return sending.filter((one) => one.topic === topic && replies.some((reply) => became(one, reply)));
}

/**
 * Those drawn under the reply said at `parent`, or, with nothing, at the topic's own level, after what is there: a
 * reply lands last among those it is beside, as the tree is oldest first. One answering a reply not listed (taken
 * away meanwhile) is drawn at the topic's own level, as the tree draws it.
 */
export function sendingUnder(sending: readonly Sending[], parent: number | null, listed: ReadonlySet<number>): Sending[] {
  return sending.filter((one) => (parent === null ? one.parent === null || !listed.has(one.parent) : one.parent === parent));
}
