// What is said of a message marked to come back to (card 707), with its
// cases (`marking.test.ts`): a message saved by the reader, as the daemon
// hands it (`talk::saved`), and the messages a channel pins, as the lines
// that lead to them say them. Nothing of the page is here.

import type { Message } from './api.ts';

/** A message saved, as the daemon hands it: the message as it reads now, when it was saved, and where it was said. */
export interface SavedLine {
  message: Message;
  added: number;
  channel_name: string;
  channel_title?: string;
  conversation?: boolean;
}

/** What the line that leads to what was saved says: how many are saved. */
export function savedCalled(count: number): string {
  return count === 0 ? 'Saved: nothing yet' : count === 1 ? 'Saved: 1 message' : `Saved: ${count} messages`;
}

/** What the button at a channel's head says: how many messages it pins. */
export function pinnedCalled(count: number): string {
  return count === 1 ? 'Pinned: 1 message' : `Pinned: ${count} messages`;
}

/** Where a saved message was said, as a line says it: an open channel after its `#`, one kept to its members or a conversation by what it is called. */
export function whereSaved(line: Pick<SavedLine, 'channel_name' | 'channel_title'>): string {
  return line.channel_title ?? `#${line.channel_name}`;
}

/** The words of a message on one line, as a list shows it; what is attached to it, by name, where it says nothing. */
export function lineOf(message: Pick<Message, 'body' | 'attachments'>): string {
  return message.body.replace(/\s+/g, ' ').trim() || (message.attachments ?? []).map((one) => one.name).join(', ');
}
