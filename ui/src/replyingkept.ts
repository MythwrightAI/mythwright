// How the agents asked in conversations stand, as the page has heard it
// (`replying.ts`): followed from the turns' events as they come, from the
// moment the page is open.

import { signal } from '@preact/signals';
import { stream } from './events.ts';
import { heardTurn } from './replying.ts';
import type { Replying } from './replying.ts';

export const replying = signal<Replying[]>([]);

stream.on(['agent.turn.queued', 'agent.turn.started', 'agent.turn.finished'], (event) => {
  const next = heardTurn(replying.value, { topic: event.topic, ts: event.ts, data: event.data });
  if (next !== replying.value) replying.value = next;
});

/** Puts away what was said of an agent's turn that ended badly in a conversation (Try again pressed). */
export function letGo(thread: string, slot: string): void {
  replying.value = replying.value.filter((one) => !(one.thread === thread && one.slot === slot && one.stage === 'failed'));
}
