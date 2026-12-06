// What whoever is signed in saved of what was said, to come back to
// (card 707): a list of their own, kept with their account
// (`talk::saved`, `/api/saved`), which the inbox and the bell's log reach,
// each line opening the message where it was said, in its thread where it
// was said in one; and the lines of their inbox they saved as themselves
// (card 992), each opening as it does in the box.
//
// Read once something asks for it (a message drawn with its bookmark, the
// list shown) and followed: what is said of it (`inbox.saved`) is heard by
// its owner alone and carries the ids, so the list is read again on it. A
// message of a channel they no longer read is not in what the daemon
// hands, so it is not drawn as saved either. The daemon is asked for no
// list but that of whoever asks.

import { effect, signal } from '@preact/signals';
import { call } from './api.ts';
import { savedIdOf } from './marking.ts';
import type { SavedLine } from './marking.ts';
import { stream } from './events.ts';
import { readsInbox } from './inboxed.ts';
import { attempt, me, toast } from './store.ts';

/** How many are read at once. */
export const WINDOW = 40;

/** The ids of every message and line saved that may be read now. */
export const savedIds = signal<ReadonlySet<string>>(new Set());
/** The list as far as it was read, the latest saved first. */
export const savedLines = signal<SavedLine[]>([]);
/** Whether there are more after what was read. */
export const savedMore = signal(false);
/** Whether the inbox's panel shows what was saved in place of the box (`views/saved.tsx`). */
export const savedOpen = signal(false);

let asked = false;

/** Reads the list again, as far as it was read, and every id. */
export async function readSaved(): Promise<void> {
  if (!readsInbox()) return;
  const most = Math.max(WINDOW, savedLines.peek().length);
  const read = await call<{ saved: SavedLine[]; ids: string[]; more: boolean }>('GET', `/saved?limit=${Math.min(most, 100)}`);
  savedLines.value = read.saved;
  savedIds.value = new Set(read.ids);
  savedMore.value = read.more;
}

/** The list, read the first time anything asks for it. */
export function savedOnce(): void {
  if (asked || !me.peek() || !readsInbox()) return;
  asked = true;
  void readSaved().catch(() => (asked = false));
}

/** The next window of the list. */
export async function moreSaved(): Promise<void> {
  const last = savedLines.peek().at(-1);
  if (!last) return;
  const read = await call<{ saved: SavedLine[]; more: boolean }>('GET', `/saved?limit=${WINDOW}&before=${encodeURIComponent(savedIdOf(last))}`);
  const known = new Set(savedLines.peek().map(savedIdOf));
  savedLines.value = [...savedLines.peek(), ...read.saved.filter((one) => !known.has(savedIdOf(one)))];
  savedMore.value = read.more;
}

/** Saves the message or line `id` where it is not saved, and takes it off where it is; said in a line either way. */
export async function toggleSaved(id: string): Promise<void> {
  const was = savedIds.peek().has(id);
  const done = await attempt(() => call<{ saved: boolean }>(was ? 'DELETE' : 'PUT', `/saved/${encodeURIComponent(id)}`));
  if (!done) return;
  const next = new Set(savedIds.peek());
  if (done.saved) next.add(id);
  else next.delete(id);
  savedIds.value = next;
  toast(done.saved ? 'Saved. It is listed under Saved in your inbox.' : 'Removed from Saved.');
}

// Followed: the list is read again on what is said of it, and when the stream is back, where it was read at all.
stream.on('inbox.saved', (event) => {
  if (asked && event.data?.owner === me.peek()?.actor) void readSaved().catch(() => undefined);
});
stream.onStatus((up) => {
  if (up && asked) void readSaved().catch(() => undefined);
});
// A message of a channel kept from its owner since is not handed: read again as channels are kept, joined or left.
stream.on(['channel.kept', 'channel.joined', 'channel.left', 'channel.removed', 'channel.created'], () => {
  if (asked) void readSaved().catch(() => undefined);
});
// A line saved is shown with its latest words: read again where a telling raised one of them.
stream.on('inbox.told', (event) => {
  if (asked && savedIds.peek().has(String(event.data?.line))) void readSaved().catch(() => undefined);
});
// Nobody's once somebody else is signed in.
let signedAs: string | undefined;
effect(() => {
  const actor = me.value?.actor;
  if (actor === signedAs) return;
  signedAs = actor;
  asked = false;
  savedIds.value = new Set();
  savedLines.value = [];
  savedMore.value = false;
  savedOpen.value = false;
});
