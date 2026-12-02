// The bell of whoever is signed in, as the page has it: the lines of their
// box that are news (a card added, a card come to Review, a deployment
// ready, a page they follow changed, a message that names them), read a
// window at a time once the stream of events is there, and followed. The
// inbox keeps what waits on them (`inboxed.ts`); nothing is in both.
//
// The count of what waits unread on the bell is what the daemon says with
// each thing that changes the box (`notices` beside `unread` in `inbox.*`),
// so it is right on a page that reads nothing again. A line told is read
// for, one reading at a time, as the inbox is; a line read, made unread or
// put away is marked where it is listed. What a notice opens is said by
// what it is about (`card:shop-4`), and worked out here (`opensNotice`).
// The kinds of notice, and which of them ring for whom, are Settings'
// (`views/noticespanel.tsx`).

import { effect, signal } from '@preact/signals';
import { call } from './api.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import type { Line } from './inbox.ts';
import { heardOnBell } from './noticeof.ts';
import type { Kind } from './noticeof.ts';

export { choiceSaid, kindsListed, opensNotice } from './noticeof.ts';
export type { Kind, Opened } from './noticeof.ts';
import { me } from './store.ts';

const at = (id: string) => encodeURIComponent(id);

/** Whether whoever is signed in has a box, and so a bell. */
const readsBox = () => covers(me.value?.principal.scopes ?? [], 'inbox:read');

/** How many lines a window of the bell holds. */
export const WINDOW = 40;

export const noticesApi = {
  window: (before?: string) => call<{ lines: Line[]; unread: number; more: boolean }>('GET', `/notices?limit=${WINDOW}${before ? `&before=${at(before)}` : ''}`),
  read: (line: string) => call<{ notices: number }>('POST', `/inbox/${at(line)}/read`, {}),
  readAll: () => call<{ read: number; unread: number }>('POST', '/notices/read', {}),
  kinds: (project?: string) => call<{ kinds: Kind[] }>('GET', `/notices/kinds${project ? `?project=${at(project)}` : ''}`),
  /** Whether `kind` rings: for whoever asks, of `project` where one is said, or with `whole` for everybody of it; null takes the choice back. */
  choose: (kind: string, told: boolean | null, project?: string, whole = false) => call<{ told: boolean | null }>('PUT', `/notices/chosen/${at(kind)}`, { told, project, whole }),
};

/** The lines of the bell, the latest first, as far as windows have been read. Empty until they are. */
export const notices = signal<Line[]>([]);
/** How many wait unread on the bell, as the daemon last said. */
export const ringing = signal(0);
/** Whether there are more lines after the last window read. */
export const moreNotices = signal(false);

let under = false;
let again = false;
let said = 0;

/** Reads the first window of the bell. Asked while a reading is on its way, it is read once more when that is in. */
export async function readNotices(): Promise<void> {
  if (under) {
    again = true;
    return;
  }
  under = true;
  try {
    do {
      again = false;
      const [before, who] = [said, me.value?.actor];
      if (!who || !readsBox()) break;
      const read = await noticesApi.window().catch(() => null);
      if (!read || me.value?.actor !== who) break;
      notices.value = read.lines;
      moreNotices.value = read.more;
      if (said === before) ringing.value = read.unread;
      else again = true;
    } while (again);
  } finally {
    under = false;
  }
}

/** Reads the next window, after the last line listed. */
export async function moreOfNotices(): Promise<void> {
  const last = notices.peek().at(-1);
  if (!last || !moreNotices.peek()) return;
  const read = await noticesApi.window(last.id);
  const known = new Set(notices.peek().map((line) => line.id));
  notices.value = [...notices.peek(), ...read.lines.filter((line) => !known.has(line.id))];
  moreNotices.value = read.more;
}

stream.on('inbox.*', (event) => {
  const who = me.value?.actor;
  if (!who) return;
  said += 1;
  const next = heardOnBell(notices.value, ringing.value, who, event, Date.now());
  notices.value = next.lines;
  ringing.value = next.unread;
  if (next.again || under) void readNotices();
});
// Read once the stream is there, and again whenever it is back: what was said meanwhile was not heard.
stream.onStatus((up) => {
  if (up && me.value) void readNotices();
});
// A line of a channel is passed over while it is kept from its owner, which nothing says of the bell.
stream.on(['channel.kept', 'channel.joined', 'channel.left', 'channel.archived', 'channel.unarchived', 'channel.renamed'], () => void readNotices());
// Nobody's once nobody is signed in.
effect(() => {
  if (me.value) return;
  notices.value = [];
  ringing.value = 0;
  moreNotices.value = false;
});
