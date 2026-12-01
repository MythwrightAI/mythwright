// Who of the people in a channel is writing there just now: said by each
// page while there is something in its box and not sent (`channel.typing`,
// at most once every few seconds), and heard by everybody else's. Nothing
// of it is kept: a person is forgotten a moment after they were last
// said to be writing, or as soon as their message comes. Agents are never
// said to be typing: what one is doing is said by the pill of the agents
// beside the line (`views/agentspill.tsx`).

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { stream } from './events.ts';

/** How often a page says that its person is writing, at most. */
export const SAY_EVERY_MS = 3000;
/** How long after they were last said to be writing somebody is forgotten. */
export const FORGET_AFTER_MS = 6000;

/** Somebody writing, by their actor and where: the channel and the thread, if one. */
export interface Writing {
  by: string;
  name: string;
  channel: string;
  thread: string | null;
  until: number;
}

/** Everybody said to be writing, by `<channel> <thread> <actor>`. */
export const writing = signal<Record<string, Writing>>({});

const keyOf = (one: { channel: string; thread: string | null; by: string }) => `${one.channel} ${one.thread ?? ''} ${one.by}`;

/** What is heard of somebody writing, put with the rest: nothing of whoever reads this, nor of an agent. */
export function heardWriting(now: Record<string, Writing>, data: Record<string, unknown>, me: string | null, at: number): Record<string, Writing> {
  const by = typeof data.by === 'string' ? data.by : '';
  const channel = typeof data.channel === 'string' ? data.channel : '';
  if (!by.startsWith('user:') || by === me || !channel) return now;
  const one: Writing = { by, name: typeof data.by_name === 'string' ? data.by_name : by, channel, thread: typeof data.thread === 'string' ? data.thread : null, until: at + FORGET_AFTER_MS };
  return { ...now, [keyOf(one)]: one };
}

/** Those still writing at `at`, with whoever wrote in `channel` (`by`, where a message came) let go of there. */
export function stillWriting(now: Record<string, Writing>, at: number, said?: { channel: string; by: string }): Record<string, Writing> {
  const kept = Object.entries(now).filter(([, one]) => one.until > at && !(said && one.channel === said.channel && one.by === said.by));
  return kept.length === Object.keys(now).length ? now : Object.fromEntries(kept);
}

/** The names of those writing in `channel` itself, or in the thread under `root`, in order. */
export function writingIn(now: Record<string, Writing>, channel: string, root: string | null = null): string[] {
  return Object.values(now)
    .filter((one) => one.channel === channel && one.thread === root)
    .map((one) => one.name)
    .sort();
}

let me: string | null = null;
/** Who reads this page, so that they are never said to be writing to themselves. */
export function writingAs(actor: string | null): void {
  me = actor;
}

stream.on('channel.typing', (event) => {
  writing.value = heardWriting(writing.value, event.data ?? {}, me, Date.now());
  // Forgotten when it is no longer said: a moment after, unless it is said again by then.
  window.setTimeout(() => (writing.value = stillWriting(writing.value, Date.now())), FORGET_AFTER_MS + 50);
});
stream.on('channel.message', (event) => {
  const said = { channel: String(event.data?.channel ?? ''), by: String(event.data?.author ?? '') };
  writing.value = stillWriting(writing.value, Date.now(), said);
});

const lastSaid = new Map<string, number>();
/** Says that whoever reads this is writing in `channel` (under `thread`): at most once every few seconds, and never waited on. */
export function sayWriting(channel: string, thread: string | null): void {
  const key = `${channel} ${thread ?? ''}`;
  const now = Date.now();
  if (now - (lastSaid.get(key) ?? 0) < SAY_EVERY_MS) return;
  lastSaid.set(key, now);
  void call('POST', `/channels/${encodeURIComponent(channel)}/typing`, thread ? { thread } : {}).catch(() => undefined);
}

/** Whoever reads this has sent what they wrote: the next thing they write is said at once. */
export function sentWriting(channel: string, thread: string | null): void {
  lastSaid.delete(`${channel} ${thread ?? ''}`);
}
