// The thread open beside each channel, and the way to open one: out of `channel.tsx` (card 1321), so that what leads to
// a message said in a thread (the inbox in the side panel, a review, a pin) opens it without the channel's view, which
// is a part of the client of its own, fetched when a channel is first drawn.

import { effect, signal } from '@preact/signals';
import { threadsOf } from '../context.ts';
import { contextFront, contextOpen, foldContext, keepContext, keptContext, onChannelRemoved } from '../store.ts';

/** The thread open beside each channel, by the id of the message it is under. Kept, so that it is open again when the page is read again. */
export const openThread = signal<Record<string, string>>(threadsOf(keptContext('threads')));
effect(() => keepContext('threads', JSON.stringify(openThread.value)));
// A channel that was taken away has no thread open in it any more.
onChannelRemoved((id) => {
  const { [id]: _was, ...rest } = openThread.value;
  openThread.value = rest;
});
/** Opens the thread under `root` beside its channel: for what leads to a message that was said in one (`views/inbox.tsx`). */
export function showThread(channel: string, root: string): void {
  openThread.value = { ...openThread.value, [channel]: root };
  contextFront.value = 'thread';
  if (!contextOpen.value) foldContext();
}
