// The turns that make visuals, as the page hears them from its first
// moment (`making.ts` is what each comes to): followed here, as the client
// starts, and not by the drawer that shows one, which is drawn once the
// page has read that a visual is being made, by when its agent may have
// said its plan already, and what is said as it goes is passed on and
// never kept. Each is known by the conversation its turn is of
// (`visual:…`), which every event of it but its end says.

import { signal } from '@preact/signals';
import { stream } from './events.ts';
import { heard, UNWATCHED } from './making.ts';
import type { Watched } from './making.ts';

/** What was heard of each visual's turn, by its conversation. */
export const watching = signal<ReadonlyMap<string, Watched>>(new Map());

/** How many are kept: those of the visuals being made now, and a few that were. */
const KEPT = 40;

/** The conversation each turn is of, by the turn: its end says no conversation. */
const threads = new Map<string, string>();

stream.on(['agent.turn.queued', 'agent.turn.started', 'agent.output', 'agent.turn.finished'], (event) => {
  const said = (event.data ?? {}) as Record<string, unknown>;
  const turn = typeof said.turn === 'string' ? said.turn : '';
  const thread = typeof said.thread === 'string' ? said.thread : (threads.get(turn) ?? '');
  if (!thread.startsWith('visual:')) return;
  if (turn) threads.set(turn, thread);
  const now = new Map(watching.value);
  const was = now.get(thread) ?? UNWATCHED;
  now.delete(thread);
  now.set(thread, heard(was, thread, { topic: event.topic, data: said }));
  for (const old of [...now.keys()].slice(0, Math.max(0, now.size - KEPT))) now.delete(old);
  for (const old of [...threads.keys()].slice(0, Math.max(0, threads.size - KEPT))) threads.delete(old);
  watching.value = now;
});

/** What was heard of the turn of the conversation `thread`. */
export const watchedOf = (thread: string): Watched => watching.value.get(thread) ?? UNWATCHED;
