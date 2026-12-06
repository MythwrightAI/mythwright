// What is said of a message marked to come back to (card 707), with its
// cases (`marking.test.ts`): a message saved by the reader, as the daemon
// hands it (`talk::saved`), or a line of their inbox saved as itself
// (card 992, `talk::savedlines`), and the messages a channel pins, as the
// lines that lead to them say them. Nothing of the page is here.

import type { Message } from './api.ts';
import type { Line } from './inbox.ts';

/** A message saved, as the daemon hands it: the message as it reads now, when it was saved, and where it was said. */
export interface SavedMessage {
  message: Message;
  added: number;
  channel_name: string;
  channel_title?: string;
  conversation?: boolean;
}

/** A line of the inbox saved as itself, as the daemon hands it: the line as the box shows it now, and when it was saved. */
export interface SavedOfInbox {
  line: Line;
  added: number;
}

/** One of the Saved list: a message, or a line of the inbox. */
export type SavedLine = SavedMessage | SavedOfInbox;

/** Whether one of the list is a line of the inbox, not a message. */
export const isInboxLine = (one: SavedLine): one is SavedOfInbox => 'line' in one;

/** The id one of the list is saved by: its message's, or its line's. */
export function savedIdOf(one: SavedLine): string {
  return isInboxLine(one) ? one.line.id : one.message.id;
}

/**
 * The id a line of the inbox is saved by, as the daemon saves it (`talk::inboxed::message_of`): one of something said
 * by its message (that it names somebody in, or the latest of a conversation), any other line by its own id.
 */
export function savedIdOfLine(line: Pick<Line, 'id' | 'kind' | 'about' | 'said_by'>): string {
  if (line.kind === 'named') return line.about;
  if (line.kind === 'message') return line.said_by ?? line.id;
  return line.id;
}

/** How many are saved, in a few words: messages and lines of the inbox alike are items. */
export function savedCount(count: number): string {
  return count === 1 ? '1 item' : `${count} items`;
}

/** What the line that leads to what was saved says: how many are saved. */
export function savedCalled(count: number): string {
  return count === 0 ? 'Saved: nothing yet' : `Saved: ${savedCount(count)}`;
}

/** What the button at a channel's head says: how many messages it pins. */
export function pinnedCalled(count: number): string {
  return count === 1 ? 'Pinned: 1 message' : `Pinned: ${count} messages`;
}

/** Where a saved message was said, as a line says it: an open channel after its `#`, one kept to its members or a conversation by what it is called. */
export function whereSaved(line: Pick<SavedMessage, 'channel_name' | 'channel_title'>): string {
  return line.channel_title ?? `#${line.channel_name}`;
}

/** The words of a message on one line, as a list shows it; what is attached to it, by name, where it says nothing. */
export function lineOf(message: Pick<Message, 'body' | 'attachments'>): string {
  return message.body.replace(/\s+/g, ' ').trim() || (message.attachments ?? []).map((one) => one.name).join(', ');
}
