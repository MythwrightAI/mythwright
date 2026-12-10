// A channel's message while it is on its way (`onway.ts`), as messages are
// drawn: one of them, after the rest of its channel or its thread, until what
// is read there holds it. Known from a message read by an id no message has
// (`sending:` and its key). Nothing of the page is here, so that its cases
// can read it.

import type { Attachment, Message } from './api.ts';
import type { Read, Sending } from './sending.ts';

/** What a message on its way carries beside its words. */
export type Carried = { attachments: Attachment[]; mark?: string };

const SENDING = 'sending:';

/** As much of the messages read as tells whether one is one on its way: its thread is what it answers. */
export function readOfMessages(list: readonly Message[]): Read<string>[] {
  return list.map((message) => ({ id: message.id, parent: message.thread ?? null, by: message.author, body: message.body }));
}

/** Whether a message drawn is one on its way. */
export function isSendingMessage(message: Message): boolean {
  return message.id.startsWith(SENDING);
}

/** The key of one on its way, from the message it is drawn as. */
export function keyOfSending(message: Message): string {
  return message.id.slice(SENDING.length);
}

/** One on its way as a message is drawn: said by whoever sends it, now, with what goes with it. */
export function asMessage(one: Sending<string, Carried>): Message {
  return {
    id: `${SENDING}${one.key}`,
    channel: one.place,
    author: one.by,
    author_name: one.who,
    body: one.body,
    reply_to: null,
    thread: one.parent,
    attachments: one.with?.attachments ?? [],
    mark: one.with?.mark ?? null,
    created: one.at,
  };
}

/** Those read with those on their way that land among them (`parent`: the message a thread is under; nothing for the channel's own), after them. */
export function withMessagesComing(read: readonly Message[], coming: readonly Sending<string, Carried>[], parent: string | null): Message[] {
  return [...read, ...coming.filter((one) => one.parent === parent).map(asMessage)];
}
