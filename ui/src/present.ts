// Who is here on a card: whoever takes part in what is said on it, as a
// channel's head shows who is in the channel (`participants.tsx`). Counted
// are every person and agent who said something on it (its history's lines
// of something said, or, for a whole board, `GET
// /api/collections/{project}/board/talked`), every agent following what is
// said on it (`GET /api/board/items/{id}/talking`), and every agent
// answering on it now (a turn in hand whose conversation is the card's,
// the typing line's source, `typingOn`), each once and marked with each
// of those it is. This holds nothing of the page, so that its tests can
// read it.

import { actorKind, isBot } from './util.ts';

/** The topics of a line of history that is something said (`commented.ts`). */
const SAID = ['record.commented', 'board.item.commented'];

/** Somebody who said something on a card: their actor, and the name they said it under. */
export interface Talker {
  actor: string;
  who: string;
}

/** Somebody here, and why they count: each that is so. */
export interface Present {
  actor: string;
  name: string;
  said: boolean;
  follows: boolean;
  answering: boolean;
}

/** Who said something, from a card's history: each once, in the order they first did. */
export function talkersIn(lines: readonly { topic: string; actor: string | null; who: string }[]): Talker[] {
  const seen = new Map<string, Talker>();
  for (const line of lines) {
    if (!SAID.includes(line.topic) || !line.actor || seen.has(line.actor)) continue;
    seen.set(line.actor, { actor: line.actor, who: line.who });
  }
  return [...seen.values()];
}

/**
 * Who is here: those who said something, the agents following, and those
 * answering now, by name. `nameOf` says an actor's name as the page knows
 * it now, where it knows it; otherwise the name it said something under,
 * and an agent's own. People come first, then agents, each in the order
 * they came.
 */
export function presentOn(
  said: readonly Talker[],
  following: readonly string[],
  answering: readonly string[],
  nameOf: (actor: string) => string | null = () => null,
): Present[] {
  const here = new Map<string, Present>();
  const of = (actor: string, name: string) => here.get(actor) ?? here.set(actor, { actor, name: nameOf(actor) ?? name, said: false, follows: false, answering: false }).get(actor)!;
  for (const talker of said) of(talker.actor, talker.who).said = true;
  for (const agent of following) of(`agent:${agent}`, agent).follows = true;
  for (const agent of answering) of(`agent:${agent}`, agent).answering = true;
  // People first: an agent, and a bot or a project's conductor, after them.
  const people = (one: Present) => (actorKind(one.actor) === 'agent' || isBot(actorKind(one.actor)) ? 1 : 0);
  return [...here.values()].sort((a, b) => people(a) - people(b));
}

/** How many are here, in words: `1 member is here`, `3 members are here`. */
export function hereWords(count: number): string {
  return count === 1 ? '1 member is here' : `${count} members are here`;
}

/** The count's words after the number, where the number stands apart. */
export function hereAfter(count: number): string {
  return count === 1 ? ' member is here' : ' members are here';
}

/** What somebody here is marked as: each of what they did that counts them. */
export function marksOf(one: Present): string {
  return [one.said && 'said something', one.follows && 'follows', one.answering && 'answering now'].filter(Boolean).join(' · ');
}
