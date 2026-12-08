// Something attached to a message taken off it, and a file of a project
// that a message names gone (card 1067).
//
// Whoever said the message, or whoever manages its channel, may take
// something off it ("Remove from this message", in the message's menu and
// in the Tools panel's Docs: `talk::unattached`). The message goes on
// saying what was taken off, by whom (`removed`). A file of a project
// stays where it is; a copy uploaded to the message goes to the Trash, and
// given back from there the message carries it again.
//
// A file of a project that went is drawn as gone, never as a link that
// hands over nothing: in the Trash, with Restore for whoever may give it
// back (`file.trash`, `file.restores`), or gone for good. What the daemon
// said of it is read again as files go into the Trash and come back
// (`filesMoved`), since a message read before then said it was there.
//
// The plain values here have their cases in `unattached.test.ts`; the
// lines that draw them are `views/unattached.tsx`.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import type { Attachment, Message } from './api.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { manages } from './managed.ts';
import type { Asking, Managed } from './managed.ts';
import { seenOf } from './posted.ts';
import { messages, threads } from './said.ts';

/** Something taken off a message, as the message keeps saying. */
export type Removed = NonNullable<Message['removed']>[number];

/** Whether `by` may take something off `message` of `channel`: whoever said it or manages the channel, who may write there, and never in an archived one. */
export function mayUnattach(channel: (Managed & { archived?: unknown }) | undefined, message: Pick<Message, 'author'>, by: Asking | null): boolean {
  if (!channel || !by || channel.archived) return false;
  if (!covers(by.scopes, 'channels:write')) return false;
  return message.author === by.actor || manages(channel, by);
}

/** What a line of the message's history says of something taken off it. */
export function removedSaid(one: Removed): string {
  return `${one.name} was removed from this message by ${one.by_name || 'somebody'}`;
}

/** What is said once a file of a project was taken off a message: the file itself stays where it is. */
export function unattachedSaid(one: Pick<Attachment, 'name'> & { file: NonNullable<Attachment['file']> }): string {
  return `${one.name} was removed from this message; the file stays in ${one.file.project}.`;
}

/** `message` with the attachment `attachment` taken off it, as `removed` says. Unchanged where it does not carry it. */
export function takenOff(message: Message, attachment: string, removed: Removed): Message {
  const attachments = message.attachments ?? [];
  if (!attachments.some((one) => one.id === attachment)) return message;
  return { ...message, attachments: attachments.filter((one) => one.id !== attachment), removed: [...(message.removed ?? []), removed] };
}

/** `message` carrying `one` again, given back from the Trash: no longer said to have been taken off. */
export function putBack(message: Message, one: Attachment): Message {
  const attachments = message.attachments ?? [];
  if (attachments.some((had) => had.id === one.id)) return message;
  return { ...message, attachments: [...attachments, one], removed: (message.removed ?? []).filter((gone) => gone.id !== one.id) };
}

/** Takes the attachment `id` off `message`: what it is in the Trash for a copy, and how long it is kept there. */
export const unattach = (message: string, id: string) =>
  call<{ trash?: string | null; kept?: number | null; removed: Removed }>('DELETE', `/messages/${encodeURIComponent(message)}/attachments/${encodeURIComponent(id)}`);

/** A message that attaches a file of a project, as the daemon hands it to whoever may read it. */
export interface Attaching {
  attachment: string;
  message: string;
  channel: string;
  called: string;
  author_name: string;
  created: number;
  path: string;
}

/** The messages that attach the file at `path` of `project` (or a file in the folder there), and how many more are in channels the reader may not read. */
export const attachingOf = (project: string, path: string) =>
  call<{ attached: Attaching[]; unread: number }>('GET', `/projects/${encodeURIComponent(project)}/attached?path=${encodeURIComponent(path)}`);

/** What moving a file to the Trash is said to take with it: which messages will say it is in the Trash. Nothing where none attaches it. */
export function attachingSaid(attached: Attaching[], unread: number): string | null {
  const count = attached.length + unread;
  if (count === 0) return null;
  const messages = count === 1 ? 'a message' : `${count} messages`;
  const places = [...new Set(attached.map((one) => one.called))];
  const where = places.length ? ` in ${places.join(', ')}` : '';
  const more = unread && attached.length ? `, and ${unread} you may not read` : '';
  return `It is attached to ${messages}${where}${more}. Each will say it is in the Trash until it is given back.`;
}

/** Changes every message held, wherever it is held (a channel's, a thread's), by `change`. */
function changeHeld(channel: string | undefined, change: (said: Message) => Message): void {
  const all = (said: Message[]) => said.map(change);
  if (channel && messages.value[channel]) messages.value = { ...messages.value, [channel]: all(messages.value[channel]!) };
  threads.value = Object.fromEntries(Object.entries(threads.value).map(([root, said]) => [root, all(said)]));
}

/** How many times files of projects went into the Trash or came back since the page was opened: what names one reads what it is now again. */
export const filesMoved = signal(0);

type Said = { channel?: string; message?: string; attachment?: string; file_name?: string; by?: string; by_name?: string };

stream.on('channel.attachment.removed', (event) => {
  const { channel, message, attachment, file_name, by, by_name } = event.data as Said;
  if (!message || !attachment) return;
  const removed: Removed = { id: attachment, name: file_name ?? '', by: by ?? '', by_name: by_name ?? '', at: event.ts };
  changeHeld(channel, (said) => (said.id === message ? takenOff(said, attachment, removed) : said));
});

stream.on('channel.attachment.restored', (event) => {
  const { channel, message, attachment } = event.data as Said;
  if (!message || !attachment) return;
  void seenOf(attachment).then(
    (one) => changeHeld(channel, (said) => (said.id === message ? putBack(said, one) : said)),
    () => {},
  );
});

stream.on(['trash.put', 'trash.restored', 'trash.gone'], (event) => {
  if ((event.data as { kind?: string }).kind === 'file') filesMoved.value += 1;
});
