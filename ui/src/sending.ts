// What is on its way: something written and sent, drawn faint where it will
// land from the moment it is sent until what is read there holds it, so that
// what was written never leaves the page while it is sent (card 1243 for a
// page's replies; card 1247 for a channel's messages, a thread's and what is
// said on a card or a row). Once the daemon has answered it is known by the
// id it was kept by; before then (what is read there may be read again on
// the event it makes, before the answer comes back) by who said it, under
// what, in which words, kept after the last thing read there as it was sent.
// What is read back takes its place, and it is never drawn twice: each thing
// read is the one of at most one on its way. Nothing of the page is here, so
// that its cases can read it.

/** What a thing is known by where it lands: the number a reply or comment was said at, a message's id. */
export type Id = number | string;

/** Something on its way to where it lands. `W` is what else it carries to be drawn: a message's attachments. */
export interface Sending<K extends Id = number, W = undefined> {
  /** Its own, given as it is sent. */
  key: number;
  /** Where it lands: a page, a record, a channel. */
  place: string;
  /** What it answers, by its id: a reply, a comment's thread, the message a thread is under; nothing for the place's own. */
  parent: K | null;
  body: string;
  /** Who says it: their actor, and as they are named. */
  by: string;
  who: string;
  /** When it was sent, by this page's clock. */
  at: number;
  /** The largest id read where it lands as it was sent: it is kept after. Nothing where nothing was read there. */
  after: K | null;
  /** The id the daemon kept it by, once it answered; nothing until then. */
  id: K | null;
  with?: W;
}

/** As much of something read as tells which it is. */
export interface Read<K extends Id = number> {
  id: K;
  parent: K | null;
  by: string | null;
  body: string;
}

/** Whether `read` could be the one `one` became: by the id the daemon answered with, or before it, by who, under what and which words. */
export function became<K extends Id>(one: Sending<K, unknown>, read: Read<K>): boolean {
  if (one.id !== null) return read.id === one.id;
  return (one.after === null || read.id > one.after) && read.by === one.by && read.parent === one.parent && read.body === one.body;
}

/**
 * The keys of those of `place` that what is read there holds, each held by a thing read of its own: one known by its
 * id first, then those not answered yet, oldest first, each the first read after it that no other has taken. The same
 * words sent twice are two, and the first kept is not taken for both.
 */
export function keptOf<K extends Id>(sending: readonly Sending<K, unknown>[], place: string, read: readonly Read<K>[]): Set<number> {
  const here = sending.filter((one) => one.place === place);
  const taken = new Set<K>();
  const kept = new Set<number>();
  for (const one of here)
    if (one.id !== null && read.some((each) => each.id === one.id)) {
      taken.add(one.id);
      kept.add(one.key);
    }
  for (const one of [...here].sort((a, b) => a.key - b.key)) {
    if (one.id !== null) continue;
    const it = read.find((each) => !taken.has(each.id) && became(one, each));
    if (it === undefined) continue;
    taken.add(it.id);
    kept.add(one.key);
  }
  return kept;
}

/** Those of `place` still to be drawn: every one what is read there does not hold yet. */
export function stillSending<K extends Id, W>(sending: readonly Sending<K, W>[], place: string, read: readonly Read<K>[]): Sending<K, W>[] {
  const kept = keptOf(sending, place, read);
  return sending.filter((one) => one.place === place && !kept.has(one.key));
}

/** Those of `place` what is read there now holds: done with. */
export function sentAndRead<K extends Id, W>(sending: readonly Sending<K, W>[], place: string, read: readonly Read<K>[]): Sending<K, W>[] {
  const kept = keptOf(sending, place, read);
  return sending.filter((one) => kept.has(one.key));
}

/**
 * Those drawn under the one said at `parent`, or, with nothing, at the place's own level, after what is there: a
 * thing lands last among those it is beside, as a tree is oldest first. One answering something not listed (taken
 * away meanwhile) is drawn at the place's own level, as the tree draws it.
 */
export function sendingUnder<K extends Id, W>(sending: readonly Sending<K, W>[], parent: K | null, listed: ReadonlySet<K>): Sending<K, W>[] {
  return sending.filter((one) => (parent === null ? one.parent === null || !listed.has(one.parent) : one.parent === parent));
}

/** The largest of `ids`, which something sent now is kept after: nothing for none. */
export function lastOf<K extends Id>(ids: Iterable<K>): K | null {
  let last: K | null = null;
  for (const id of ids) if (last === null || id > last) last = id;
  return last;
}

/** What a box holds once what it sent was refused: its words back, before anything written there since. */
export function wordsBack(body: string, now: string): string {
  return now.trim() === '' ? body : `${body}\n\n${now}`;
}
