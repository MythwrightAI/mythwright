// What happens as many files are attached at once (card 1184): a paste,
// drop or pick of more than the reader's setting asks first; a file larger
// than the daemon takes is turned away before it is sent, all such named in
// one line; what is to go waits in a queue the strip shows whole, each with
// how far it has come, and the line under it says which of how many is on
// its way; and a message carries no more than the daemon lets one carry, so
// more than that go as several. What is here is plain values, with its
// cases (`attachmany.test.ts`); what asks, sends and draws is
// `views/attachmany.tsx` and `views/attaching.tsx`.

/** How many files may come at once before the reader is asked, as their setting says it (`appearance.ts`, `attaching`). */
export const ASK_USUALLY = '10';

/** The largest file the daemon takes as an attachment, where it is from before it said so (`talk::attachments`). */
export const MOST_BYTES_BEFORE = 32 * 1024 * 1024;

/** How many attachments one message carries, where the daemon is from before it said so. */
export const MOST_PER_MESSAGE_BEFORE = 10;

/** Whether `count` files coming at once are asked about first, as the setting `word` says: past its number, never for `off`. */
export function asksFirst(count: number, word: string): boolean {
  if (word === 'off') return false;
  const most = Number.parseInt(word, 10);
  return count > (Number.isFinite(most) && most > 0 ? most : Number.parseInt(ASK_USUALLY, 10));
}

/** What the question says. */
export function askedSaid(count: number): string {
  return `Attach ${count} files?`;
}

/** Megabytes said whole, up, so that a file just past the most is never said to be the most. */
export function megabytes(bytes: number): string {
  return `${Math.ceil(bytes / (1024 * 1024))} MB`;
}

/** The files that may go, and one line naming every one that is larger than `most` (nothing where none is). */
export function overTheMost<T extends { name: string; size: number }>(files: T[], most: number): { going: T[]; said: string | null } {
  const going = files.filter((one) => one.size <= most);
  const over = files.filter((one) => one.size > most);
  if (over.length === 0) return { going, said: null };
  const named = over.map((one) => `${one.name || 'A file'} is ${megabytes(one.size)}`).join(', ');
  return { going, said: `${named}: the most is ${megabytes(most)}.` };
}

/** What the line under the strip says while files are on their way: the one going of how many there are in all. */
export function queueSaid(arrived: number, all: number): string {
  return `Attaching ${Math.min(arrived + 1, all)} of ${all}`;
}

/** How far a file has come, as `bringing.tsx` says it of a project's file: a share of it, or that it is waiting. */
export function cameSaid(sent: number, total: number, going: boolean): string {
  if (!going) return 'Waiting';
  if (total <= 0) return 'Sending';
  return `${Math.floor((Math.min(sent, total) / total) * 100)}%`;
}

/** What a message carries, in messages a message may carry: the first is sent with what is written, the rest after it. */
export function inMessages<T>(attached: T[], most: number): T[][] {
  const per = Math.max(1, most);
  const messages: T[][] = [];
  for (let at = 0; at < attached.length; at += per) messages.push(attached.slice(at, at + per));
  return messages.length > 0 ? messages : [[]];
}
