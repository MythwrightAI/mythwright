// How an agent asked in a conversation stands, as what was said there
// shows it under its last comment: waiting its turn, answering (with how
// long so far), or that it could not answer and why; nothing once it has
// answered. And, as soon as a comment is said, whether anybody it names
// will answer at all.
//
// A conversation is said as an agent's turn says it (`thread` of
// `agent.turn.queued` and `.started`): a chain of a topic's replies or a
// thread of comments on its words is `topic:<topic>:<its first>`, a card's
// comments `card:<card>`, a thread of a channel `thread:<its first
// message>`. A turn's end says only which turn it was, which is enough.
// What is shown is followed from what the daemon says as it happens
// (`replyingkept.ts`); nothing is asked of it.
//
// Functions of plain values, with their cases (`replying.test.ts`).

import { saidIn } from './mentions.ts';

/** An agent's turn in a conversation that is not over, or that ended badly. */
export interface Replying {
  turn: string;
  slot: string;
  thread: string;
  stage: 'waiting' | 'answering' | 'failed';
  /** When it was queued, begun or ended badly, in milliseconds since 1970. */
  since: number;
  /** Why it could not answer, where it could not. */
  why?: string;
}

/** As much of an event as this reads. */
export interface Heard {
  topic: string;
  ts: number;
  data: { slot?: unknown; turn?: unknown; thread?: unknown; ok?: unknown; error?: unknown; called_off?: unknown } | null | undefined;
}

const text = (value: unknown) => (typeof value === 'string' ? value : '');

/** How the turns stand once `event` is heard: queued, begun, ended well (gone), ended badly (said why), or called off (gone). */
export function heardTurn(now: Replying[], event: Heard): Replying[] {
  const turn = text(event.data?.turn);
  if (!turn) return now;
  const has = now.find((one) => one.turn === turn);
  if (event.topic === 'agent.turn.finished') {
    if (!has) return now;
    if (event.data?.ok === true || event.data?.called_off === true) return now.filter((one) => one !== has);
    const why = text(event.data?.error).trim() || 'it gave no reason';
    return now.map((one) => (one === has ? { ...one, stage: 'failed', since: event.ts, why } : one));
  }
  const queued = event.topic === 'agent.turn.queued';
  if (!queued && event.topic !== 'agent.turn.started') return now;
  if (has) return queued || has.stage !== 'waiting' ? now : now.map((one) => (one === has ? { ...one, stage: 'answering', since: event.ts } : one));
  const thread = text(event.data?.thread);
  const slot = text(event.data?.slot);
  if (!thread || !slot) return now;
  // A new turn in the conversation for the same agent puts away what was said of its last that ended badly.
  const kept = now.filter((one) => !(one.thread === thread && one.slot === slot && one.stage === 'failed'));
  return [...kept, { turn, slot, thread, stage: queued ? 'waiting' : 'answering', since: event.ts }];
}

/** What is said of a turn at `now`: its agent waiting, answering for so long, or why it could not answer. */
export function standing(one: Replying, now: number): string {
  if (one.stage === 'waiting') return `${one.slot} is waiting its turn`;
  if (one.stage === 'failed') return `${one.slot} could not answer: ${one.why ?? 'it gave no reason'}`;
  return `${one.slot} is answering… ${lasted(now - one.since)}`;
}

/** How long, as it is said while it goes on: seconds, then minutes and seconds. */
export function lasted(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  return seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${String(seconds % 60).padStart(2, '0')}s`;
}

/** An agent as this reads one: whether it is taking work, and whether this factory starts it. */
export interface Answerer {
  name: string;
  active?: boolean;
  leaving?: boolean;
}

/**
 * Where `words` name agents and none of them will answer (each stopped or
 * leaving), what is said at once in a sentence; nothing where one will, or
 * where they name no agent. One this factory does not start is told in its
 * inbox and may answer of itself, so it is taken to.
 */
export function noneWillAnswer(words: string, agents: readonly Answerer[]): string | null {
  const handles = new Set(saidIn(words).flatMap((piece) => (typeof piece === 'string' ? [] : [piece.handle])));
  const named = agents.filter((one) => handles.has(one.name.toLowerCase()));
  if (named.length === 0) return null;
  const why = (one: Answerer): string | null =>
    one.active === false ? `${one.name} is stopped` : one.leaving ? `${one.name} is leaving` : null;
  const silent = named.map(why);
  if (silent.some((one) => one === null)) return null;
  return `Nobody named will answer: ${silent.join(', ')}.`;
}
