// The keys of a channel's messages, and of a thread's (card 707): the
// keyboard goes from message to message, and presses what can be done with
// the one it is on, as its actions are pressed by the pointer
// (`views/marked.tsx`). Tab comes to the newest message, and on into its
// actions; j, k and the arrows go to the message below or above, Home and
// End (or g g and G) to the first and the last drawn; r replies in its
// thread (or opens the thread under it), s saves it or takes it off Saved,
// and p pins it to the channel or unpins it, for whoever manages the
// channel. Each is a command of the `message` context (`commandspecs.ts`),
// which applies where the keyboard is on a message or one of its actions
// (`keyed.ts`). A line of the inbox, and one of Saved, has s too, a
// command of the side panel's (`inbox.save`).

/** Where the keyboard goes among the messages. */
export type MessageMove = 'down' | 'up' | 'top' | 'end';

/** Which of `count` messages the keyboard goes to from the one at `at`: none where it stays where it is. */
export function messageStep(count: number, at: number, to: MessageMove): number | null {
  if (count <= 0) return null;
  const next = to === 'top' ? 0 : to === 'end' ? count - 1 : at < 0 ? (to === 'down' ? 0 : count - 1) : Math.max(0, Math.min(count - 1, at + (to === 'down' ? 1 : -1)));
  return next === at ? null : next;
}

/** The message the keyboard is on, or on one of whose actions it is. */
const rowOf = (el: Element | null): HTMLElement | null => (el?.closest('.messages > .message[data-id]') as HTMLElement | null) ?? null;

/** Moves the keyboard to another message of the list the one it is on is in: whether it moved. */
export function messageMoved(el: Element | null, to: MessageMove): boolean {
  const row = rowOf(el);
  const list = row?.parentElement;
  if (!row || !list) return false;
  const rows = [...list.querySelectorAll<HTMLElement>(':scope > .message[data-id]')];
  const next = messageStep(rows.length, rows.indexOf(row), to);
  if (next === null) return false;
  rows[next]!.focus({ preventScroll: true });
  rows[next]!.scrollIntoView({ block: 'nearest' });
  return true;
}

/** What each act presses of the message: its own action, or for a thread one that has replies already their count. */
const PRESSES = { thread: '[data-act="thread"], .replies', save: '[data-act="save"]', pin: '[data-act="pin"]' } as const;

/** Presses an action of the message the keyboard is on: whether it had that action. */
export function messageAct(el: Element | null, act: keyof typeof PRESSES): boolean {
  const button = rowOf(el)?.querySelector<HTMLButtonElement>(PRESSES[act]);
  if (!button) return false;
  button.click();
  return true;
}

/**
 * Presses the bookmark of the inbox line the keyboard is on, or on one of whose actions it is (card 992): `s` saves it
 * or takes it off Saved, as on a message. Whether it had one.
 */
/** Whether `el` is a line of the inbox, or of Saved, or in one: where s saves. */
export const inboxLineAt = (el: Element | null): boolean => Boolean(el?.closest('.inbox-side .inbox-line'));

export function inboxLineSaved(el: Element | null): boolean {
  const button = el?.closest('.inbox-side .inbox-line')?.querySelector<HTMLButtonElement>('[data-act="save"]');
  if (!button) return false;
  button.click();
  return true;
}
