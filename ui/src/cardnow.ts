// What is being done with a card now, as the stage it is in says it at the top of its Stages tab
// (`cardpath.ts` draws it on that node). The daemon says it as the card's path is read (`now`, over
// `agents::doing`): each agent's turn on the card that is not over, waiting in that agent's queue or in
// hand, since when and the last thing it reported; and whoever the card is given to, with the last thing
// they said on it. That is read again as a turn on the card is queued, begun or ended; between those
// readings, how the turns stand is the page's fold of `agent.turn.*` (`replying.ts`), and the last step
// a turn's program said is followed from `agent.output`, whose `thread` names the card, as it comes.
// Nothing is asked again on a clock: how long a turn has been in hand is said again each second by the
// page's own clock. Functions of plain values, with their cases (`cardnow.test.ts`).

import { heldIn } from './heldin.ts';
import { lasted } from './replying.ts';
import type { Replying } from './replying.ts';
import { ago } from './util.ts';

/** Something reported: its words, and when. */
export interface Reported {
  words: string;
  at: number;
}

/** A turn on the card that is not over, as the daemon says it. */
export interface NowTurn {
  turn: string;
  slot: string;
  /** What it does for the card (`works`, `plans`, `looks`, `contends`, `judges`). */
  does: string | null;
  waiting: boolean;
  /** Of one waiting: how many of its agent's turns are ahead of it. */
  ahead: number;
  /** When it was queued, or begun. */
  since: number;
  last: Reported | null;
}

/** Whoever the card is given to, with the last thing they said on it. */
export interface Holder {
  actor: string;
  who: string;
  last: Reported | null;
}

export interface Now {
  turns: NowTurn[];
  holder: Holder | null;
}

/** What the node of where the card is says of what is being done there. */
export interface Doing {
  /** An agent's turn is in hand: drawn with a pulse. */
  live: boolean;
  /** Who, and how: `shop-worker-1 working · 2m 05s`, `waiting for shop-worker-1, 2 ahead`, `held by Ada`. */
  sub: string;
  /** The last thing reported, where there is one. */
  said: string;
  /** Everything it says, for whoever hovers or hears it. */
  full: string;
  /** The turn whose log pressing the node opens. */
  opens: { turn: string; slot: string } | null;
}

/** The last line of what a program printed, which is the step it says it is on. */
export function lastLine(text: string): string {
  return (
    text
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean)
      .at(-1) ?? ''
  );
}

/** As much of an event as this reads. */
export interface Heard {
  topic: string;
  ts: number;
  data: { turn?: unknown; thread?: unknown; text?: unknown } | null | undefined;
}

/** The last step each turn on `card` was heard to say, once `event` is heard: only `agent.output` of a conversation about the card counts. */
export function heardStep(was: Readonly<Record<string, Reported>>, event: Heard, card: string): Readonly<Record<string, Reported>> {
  if (event.topic !== 'agent.output') return was;
  const turn = typeof event.data?.turn === 'string' ? event.data.turn : '';
  const thread = typeof event.data?.thread === 'string' ? event.data.thread : '';
  if (!turn || heldIn(thread)?.card !== card) return was;
  const words = lastLine(typeof event.data?.text === 'string' ? event.data.text : '');
  return words ? { ...was, [turn]: { words, at: event.ts } } : was;
}

/**
 * The turns on `card` as the page knows them now: the daemon's (`read`), each as the page has heard it stand since
 * (begun, or ended: gone), and any the page heard queued or begun since it read, from the page's fold of the turns
 * (`replying`). One that ended badly is no longer being done.
 */
export function turnsNow(read: NowTurn[], replying: readonly Replying[], card: string): NowTurn[] {
  const mine = replying.filter((one) => heldIn(one.thread)?.card === card);
  const kept = read.flatMap((turn): NowTurn[] => {
    const heard = mine.find((one) => one.turn === turn.turn);
    if (heard?.stage === 'failed') return [];
    if (heard?.stage === 'answering' && turn.waiting) return [{ ...turn, waiting: false, ahead: 0, since: heard.since }];
    return [turn];
  });
  const more = mine
    .filter((one) => one.stage !== 'failed' && !read.some((turn) => turn.turn === one.turn))
    .map((one): NowTurn => ({ turn: one.turn, slot: one.slot, does: null, waiting: one.stage === 'waiting', ahead: 0, since: one.since, last: null }));
  return [...kept, ...more].sort((a, b) => Number(a.waiting) - Number(b.waiting));
}

const HOW: Record<string, string> = { works: 'working', plans: 'planning', looks: 'reviewing', contends: 'working', judges: 'judging' };

/** The later of two things reported. */
function later(one: Reported | null | undefined, other: Reported | null | undefined): Reported | null {
  if (!one) return other ?? null;
  if (!other) return one;
  return other.at >= one.at ? other : one;
}

/**
 * What the stage the card is in says is being done there at `now`: an agent's turn in hand, live, how long so far
 * and the last step it said (heard since the reading, `heard`, or read); else the agents it waits for; else whoever it
 * is given to and the last thing they said on it; else nothing.
 */
export function doingOf(turns: NowTurn[], holder: Holder | null, heard: Readonly<Record<string, Reported>>, now: number): Doing | null {
  const busy = turns.filter((one) => !one.waiting);
  if (busy.length > 0) {
    const first = busy[0]!;
    const how = HOW[first.does ?? ''] ?? 'at work';
    const others = busy.slice(1).map((one) => one.slot);
    const sub = `${[first.slot, ...others].join(', ')} ${how} · ${lasted(now - first.since)}`;
    const said = later(first.last, heard[first.turn]);
    const full = [`${first.slot} is ${how} on it, for ${lasted(now - first.since)} so far`, said && `the last it said: ${said.words}`].filter(Boolean).join('; ');
    return { live: true, sub, said: said?.words ?? '', full, opens: { turn: first.turn, slot: first.slot } };
  }
  if (turns.length > 0) {
    const first = turns[0]!;
    const names = [...new Set(turns.map((one) => one.slot))].join(', ');
    const ahead = turns.length === 1 && first.ahead > 0 ? `, ${first.ahead} ahead` : '';
    const sub = `waiting for ${names}${ahead}`;
    return { live: false, sub, said: '', full: `${sub} to be free`, opens: null };
  }
  if (holder) {
    const said = holder.last ? `“${holder.last.words}” · ${ago(holder.last.at, now)}` : '';
    const full = [`held by ${holder.who}`, holder.last && `the last they said on it, ${ago(holder.last.at, now)}: ${holder.last.words}`].filter(Boolean).join('; ');
    return { live: false, sub: `held by ${holder.who}`, said, full, opens: null };
  }
  return null;
}
