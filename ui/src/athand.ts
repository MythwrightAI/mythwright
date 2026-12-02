// What each agent has in hand and what waits for it, kept current.
//
// The list of agents says it (`working`, `waiting` of each, from
// `/api/agents`), read as the page opens and again on every reconnect;
// between readings the turn events say it (`agent.turn.queued`,
// `.started`, `.finished`). A page opened while an agent was already at
// work knows it from the list, which the events that said so went by
// before. From both, each message an agent has been asked in is given
// its receipt: who has it, and whether they are at it or it waits.

import { signal } from '@preact/signals';
import type { PlanTask } from './planbar.ts';

/** A turn not over, as the list of agents and the turn events say it. */
export interface Held {
  turn: string;
  kind?: string | null;
  channel: string | null;
  thread?: string | null;
  /** The message it answers, where a message asked for it. */
  reply_to?: string | null;
  card?: string | null;
  created?: number | null;
  started?: number | null;
}

/** What the list of agents says of each, beside what `Slot` has. */
export interface Handed {
  name: string;
  working?: Held | null;
  waiting?: Held[] | null;
}

/** An agent in the middle of a turn: where, what it has printed so far, and the turn. */
export interface Work {
  channel: string | null;
  text: string;
  thread?: string | null;
  kind?: string | null;
  turn?: string;
  reply_to?: string | null;
  started?: number | null;
  /** Its list of tasks, as its program last said it (`agent.planned`). */
  plan?: PlanTask[];
}

export type Working = Record<string, Work>;
export type Waiting = Record<string, Held[]>;

/** The turns that wait for each agent, oldest first. */
export const waiting = signal<Waiting>({});

/**
 * Who is at work as the list says, keeping what one still at the same
 * turn has printed: one the list does not say is at work is not, however
 * the events that would have said it ended were missed.
 */
export function workingFrom(list: readonly Handed[], before: Working): Working {
  const now: Working = {};
  for (const slot of list) {
    const at = slot.working;
    if (!at) continue;
    const had = before[slot.name];
    now[slot.name] = {
      channel: at.channel ?? null,
      text: had && (had.turn === undefined || had.turn === at.turn) ? had.text : '',
      thread: at.thread ?? null,
      kind: at.kind ?? null,
      turn: at.turn,
      reply_to: at.reply_to ?? null,
      started: at.started ?? null,
      ...(had?.plan && had.turn === at.turn ? { plan: had.plan } : {}),
    };
  }
  return now;
}

/** What waits for each, as the list says. */
export function waitingFrom(list: readonly Handed[]): Waiting {
  const now: Waiting = {};
  for (const slot of list) if (slot.waiting?.length) now[slot.name] = [...slot.waiting];
  return now;
}

interface TurnEvent {
  topic: string;
  data: { slot?: string; turn?: string; kind?: string; channel?: string | null; thread?: string | null; reply_to?: string | null; text?: unknown; from?: string };
}

/** Who is at work once a turn event is heard. */
export function workingAfter(before: Working, event: TurnEvent, now: number): Working {
  const slot = event.data.slot;
  if (!slot) return before;
  if (event.topic === 'agent.turn.finished') {
    const { [slot]: _done, ...rest } = before;
    return rest;
  }
  if (event.topic === 'agent.turn.started') {
    const data = event.data;
    return { ...before, [slot]: { channel: data.channel ?? null, text: '', thread: data.thread ?? null, kind: data.kind ?? null, turn: data.turn, reply_to: data.reply_to ?? null, started: now } };
  }
  if (event.topic === 'agent.output' && before[slot]) return { ...before, [slot]: { ...before[slot]!, text: String(event.data.text ?? '') } };
  return before;
}

/** What waits for each once a turn event is heard: a queued one is put last, and one begun or ended is no longer waiting. */
export function waitingAfter(before: Waiting, event: TurnEvent, now: number): Waiting {
  const { slot, turn } = event.data;
  if (!slot || !turn) return before;
  const had = before[slot] ?? [];
  if (event.topic === 'agent.turn.queued') {
    if (had.some((one) => one.turn === turn)) return before;
    const data = event.data;
    return { ...before, [slot]: [...had, { turn, channel: data.channel ?? null, thread: data.thread ?? null, reply_to: data.reply_to ?? null, created: now }] };
  }
  // Handed to another as its agent was stopped (`agent.turn.handed`): it waits for that one now.
  if (event.topic === 'agent.turn.handed') {
    const from = event.data.from;
    const was = from ? (before[from] ?? []).find((one) => one.turn === turn) : undefined;
    if (!from || !was) return before;
    const left = (before[from] ?? []).filter((one) => one.turn !== turn);
    const { [from]: _gone, ...rest } = before;
    const after = left.length > 0 ? { ...rest, [from]: left } : rest;
    return { ...after, [slot]: [...(after[slot] ?? []), was] };
  }
  if (event.topic !== 'agent.turn.started' && event.topic !== 'agent.turn.finished') return before;
  if (!had.some((one) => one.turn === turn)) return before;
  const left = had.filter((one) => one.turn !== turn);
  if (left.length > 0) return { ...before, [slot]: left };
  const { [slot]: _gone, ...rest } = before;
  return rest;
}

/** Who has a message, and how: at it, or waiting with so many of theirs ahead of it. */
export interface Receipt {
  slot: string;
  at: boolean;
  /** How many of that agent's turns come before it, the one at work counted. */
  ahead: number;
  /** When the one it waits behind was begun. */
  behind?: number | null;
}

/** Each message waited on, and who has it. */
export function receipts(working: Working, waiting: Waiting): Map<string, Receipt[]> {
  const found = new Map<string, Receipt[]>();
  const put = (message: string | null | undefined, receipt: Receipt) => {
    if (!message) return;
    found.set(message, [...(found.get(message) ?? []), receipt]);
  };
  for (const [slot, work] of Object.entries(working)) put(work.reply_to, { slot, at: true, ahead: 0 });
  for (const [slot, queue] of Object.entries(waiting)) {
    const busy = working[slot] ? 1 : 0;
    queue.forEach((one, at) => put(one.reply_to, { slot, at: false, ahead: at + busy, behind: working[slot]?.started ?? null }));
  }
  return found;
}

/** What a receipt says under the message it is of. */
export function receiptSaid(receipt: Receipt, clock: (at: number) => string): string {
  if (receipt.at) return `${receipt.slot} is on it`;
  if (receipt.ahead === 0) return `${receipt.slot} has it, and takes it next`;
  if (receipt.ahead === 1) return receipt.behind ? `${receipt.slot} has it, after the turn it began at ${clock(receipt.behind)}` : `${receipt.slot} has it, after its current turn`;
  return `${receipt.slot} has it, with ${receipt.ahead} turns ahead of it`;
}
