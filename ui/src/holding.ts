// Who has a card just now, as its face and its form say it.
//
// The daemon says which turns on a board's cards are not over
// (`GET /api/board/{project}/holding`): each agent's, waiting in its queue
// or in hand, with the conversation it is part of; and, to whoever may
// read behaviours, the work done for a card that is no agent's turn (its
// command, its merge, its train). That is read once and followed: a turn
// is queued, begun and ended (`agent.turn.queued`, `.started`,
// `.finished`), each saying which turn it is and, as it is queued or
// begun, its conversation; and the work that is no agent's is read again
// as an instance that does it begins or ends. Which card a conversation
// is about is `heldIn`'s, as everywhere else an agent's turn is placed.
//
// It stands beside whom a card is assigned to and never in its place: the
// assignee is who a person gave the card to, which a stage honours; this
// is who has it now. Both are shown. This holds nothing of the page, so
// that its tests can read it.

import { heldIn } from './heldin.ts';

/** An agent's turn on a card that is not over. */
export interface TurnHeld {
  turn: string;
  slot: string;
  card: string;
  thread: string;
  /** In its agent's queue, not yet begun. */
  waiting: boolean;
}

/** Work under way for cards that is no agent's turn, by the instance doing it. */
export interface WorkHeld {
  instance: string;
  key: string;
  what: 'command' | 'merge' | 'train' | 'gates';
  cards: string[];
}

/** What the page holds of who has the cards of one board. */
export interface Holding {
  turns: TurnHeld[];
  work: WorkHeld[];
  /** The behaviours whose instances are the work that is no agent's: one of them beginning has it read again. */
  behaviours: string[];
}

export const NOBODY: Holding = { turns: [], work: [], behaviours: [] };

/** As much of an event as this reads. */
export interface Said {
  topic: string;
  data: { slot?: unknown; turn?: unknown; thread?: unknown; key?: unknown; blueprint?: unknown; project?: unknown } | null | undefined;
  source?: { instance?: string };
}

const text = (value: unknown) => (typeof value === 'string' ? value : '');

/** How things stand once `event` is heard: a turn on a card queued, begun or ended. Anything else changes nothing. */
export function heard(now: Holding, event: Said): Holding {
  const turn = text(event.data?.turn);
  if (!turn) return now;
  const has = now.turns.find((one) => one.turn === turn);
  if (event.topic === 'agent.turn.finished') return has ? { ...now, turns: now.turns.filter((one) => one !== has) } : now;
  const queued = event.topic === 'agent.turn.queued';
  if (!queued && event.topic !== 'agent.turn.started') return now;
  // Begun: no longer waiting. Queued again after it began says nothing new.
  if (has) return queued || !has.waiting ? now : { ...now, turns: now.turns.map((one) => (one === has ? { ...one, waiting: false } : one)) };
  const thread = text(event.data?.thread);
  const held = heldIn(thread);
  const slot = text(event.data?.slot);
  if (!held || !slot) return now;
  return { ...now, turns: [...now.turns, { turn, slot, card: held.card, thread, waiting: queued }] };
}

/**
 * How things stand from a reading and whatever was heard while it was on
 * its way, in the order it was heard: a turn the reading has is not added
 * again, and one heard to end is gone, whichever came first.
 */
export function holdingFrom(read: Holding, arrived: Said[] = []): Holding {
  return arrived.reduce(heard, read);
}

/** Whether `event` is work that is no agent's beginning or ending for this board, which has what is held of it read again. */
export function rereads(now: Holding, event: Said, project: string): boolean {
  // An instance is said to run a behaviour by its version (`std/run@9`); the behaviours are named without one.
  if (event.topic === 'instance.started') return text(event.data?.project) === project && now.behaviours.includes(text(event.data?.blueprint).replace(/@[^@/]+$/, ''));
  if (event.topic !== 'instance.finished') return false;
  const instance = event.source?.instance ?? '';
  const key = text(event.data?.key);
  return now.work.some((one) => (instance && one.instance === instance) || (key && one.key === key));
}

/** How a card is had: by the agents at it and those it waits for, or by work that is no agent's. */
export interface Hold {
  how: 'works' | 'plans' | 'talks' | 'reviews' | 'command' | 'merge' | 'train' | 'gates';
  /** The agents at it now. */
  at: string[];
  /** The agents whose queue it waits in. */
  waiting: string[];
}

const ORDER: Hold['how'][] = ['works', 'plans', 'talks', 'reviews', 'command', 'merge', 'gates', 'train'];

/** Who has `card`, a line each way it is had, in the order a card goes. A train's gates running say more than its being in the train. */
export function holdsOf(now: Holding, card: string): Hold[] {
  const holds = new Map<Hold['how'], Hold>();
  const of = (how: Hold['how']) => holds.get(how) ?? holds.set(how, { how, at: [], waiting: [] }).get(how)!;
  for (const turn of now.turns) {
    const held = heldIn(turn.thread);
    if (!held || held.card !== card) continue;
    const hold = of(held.how);
    const names = turn.waiting ? hold.waiting : hold.at;
    if (!names.includes(turn.slot)) names.push(turn.slot);
  }
  for (const work of now.work) if (work.cards.includes(card)) of(work.what);
  if (holds.has('gates')) holds.delete('train');
  return ORDER.filter((how) => holds.has(how)).map((how) => holds.get(how)!);
}

/** What a line says of a hold: words before the agents' names, the names, and words after them. */
export interface Words {
  said: string;
  names: string[];
  after: string;
}

/** The words for a hold, as a card's face says them. */
export function holdWords(hold: Hold): Words {
  const at = hold.at.length > 0;
  const by = (doing: string): Words => (at ? { said: doing, names: hold.at, after: '' } : { said: 'Waiting for', names: hold.waiting, after: '' });
  switch (hold.how) {
    case 'works':
      return by('Being worked by');
    case 'plans':
      return by('Being planned by');
    case 'talks':
      return at ? { said: 'Being answered by', names: hold.at, after: '' } : { said: 'Waiting for', names: hold.waiting, after: 'to answer' };
    case 'reviews':
      // A seat that waits its turn is waiting for a reviewer, whose queue it is in is said in its title.
      if (!at) return { said: 'Waiting for a reviewer', names: [], after: '' };
      return { said: 'In review with', names: hold.at, after: hold.waiting.length > 0 ? 'and waiting for another reviewer' : '' };
    case 'command':
      return { said: 'Its command is running', names: [], after: '' };
    case 'merge':
      return { said: 'Being merged', names: [], after: '' };
    case 'gates':
      return { said: "Its train's gates are running", names: [], after: '' };
    case 'train':
      return { said: 'Waiting in its merge train', names: [], after: '' };
  }
}

/** A hold said whole, as a tooltip and a test say it. */
export function holdSaid(hold: Hold): string {
  const words = holdWords(hold);
  const whole = [words.said, words.names.join(', '), words.after].filter(Boolean).join(' ');
  return hold.how === 'reviews' && hold.at.length === 0 && hold.waiting.length > 0 ? `${whole}: next for ${hold.waiting.join(', ')}` : whole;
}
