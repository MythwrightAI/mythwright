// What waits unread in each channel by who said it, followed as things are said (card 1478; the plain values are
// `unreadkinds.ts`). The count of each channel is the store's (`unread`), counted as a message comes; this hears the
// same message after the store has, and puts what the count went up by on its author's side. A channel read is let go.

import { effect, signal } from '@preact/signals';
import { stream } from './events.ts';
import { unread } from './store.ts';
import { counted, kept, toolsRead } from './unreadkinds.ts';
import type { Waiting } from './unreadkinds.ts';

/** What is known of what waits unread in each channel, by its id. */
export const waitingBy = signal<Record<string, Waiting>>({});

/** Whether the inbox's list of what is unread here is to be unfolded: so as the inbox's line of another workspace switches to it. */
export const unreadAsked = signal(false);

// Heard after the store, which counted it first (this module is loaded after it): what the count went up by is this message's.
stream.on('channel.message', (event) => {
  const data = event.data as { channel?: unknown; author?: unknown; author_name?: unknown; body?: unknown };
  if (typeof data.channel !== 'string' || typeof data.author !== 'string') return;
  waitingBy.value = counted(waitingBy.peek(), unread.peek(), {
    channel: data.channel,
    author: data.author,
    author_name: typeof data.author_name === 'string' ? data.author_name : data.author,
    body: typeof data.body === 'string' ? data.body : '',
    at: event.ts,
  });
});

// A channel read, archived or taken away is let go.
effect(() => {
  const now = unread.value;
  const was = waitingBy.peek();
  const next = kept(was, now);
  if (next !== was) waitingBy.value = next;
});

/** Reads what the tools said in `channels`, leaving what people and agents said there unread. */
export function readTools(channels: string[]): void {
  const after = toolsRead(channels, unread.peek(), waitingBy.peek());
  waitingBy.value = after.known;
  unread.value = after.unread;
}
