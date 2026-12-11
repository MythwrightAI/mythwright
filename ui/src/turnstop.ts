// One turn called off, its agent and what waits for it kept (card 715):
// who the page offers it to and what it says; the call
// is `views/turnstop.tsx`'s (`POST /api/turns/{id}/stop`). The daemon lets whoever may stop the agent
// (`agents:write`) and whoever asked the turn, by a message in a channel;
// the page offers it to the same, as far as it holds the message, and says
// in the question's own words what the daemon refuses.

import type { Message } from './api.ts';
import { covers } from './holds.ts';

/**
 * Whether whoever holds `scopes`, as `actor`, is offered Stop on a turn that answers `asked`: whoever may stop
 * agents, and whoever wrote that message, found among `said`.
 */
export function mayCallOff(scopes: string[], actor: string | null, asked: string | null | undefined, said: Message[]): boolean {
  if (covers(scopes, 'agents:write')) return true;
  return !!actor && !!asked && said.some((message) => message.id === asked && message.author === actor);
}

/** What is asked before a turn is called off. */
export function askedFirst(agent: string): string {
  return `What ${agent} is doing now is stopped where it is, and said where it was asked. ${agent} stays, and goes on to what waits for it.`;
}

/** What the page says once it is called off. */
export function calledOffSaid(agent: string): string {
  return `${agent}'s turn was called off; ${agent} goes on`;
}
