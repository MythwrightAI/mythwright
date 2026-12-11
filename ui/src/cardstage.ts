// What a stage of a card's path opens (`views/cardstage.tsx`): of a stay, when it came and left and how long it was
// there, how it came and who brought it with the note given, who held it, how it left with the whole of what that was
// said with and its round, the agents' turns taken there (each as the card's cost lays a turn out, said on the stay by
// the daemon) and what they came to, and the comments and other lines of the card's history written while it was
// there; of a step it is expected to take, what is to happen, on what, and the rule that says so. Read from the path
// and the card's history the drawer already holds, and nothing more is asked. Functions of plain values, with their
// cases (`cardstage.test.ts`); nothing of the page.

import type { HistoryLine } from './api.ts';
import type { CostTurn, Spent } from './cardcost.ts';
import type { Stay, Step } from './cardpath.ts';
import { called } from './cardpath.ts';
import { comments, happened } from './journey.ts';
import type { Comment } from './journey.ts';

/** When a stay began and ended, and how long it was, or has been so far to `now`; nothing its history does not say. */
export function stayTimes(stay: Pick<Stay, 'since' | 'until' | 'now'>, now: number): { entered: number | null; left: number | null; ms: number | null; sofar: boolean } {
  const entered = stay.since > 0 ? stay.since : null;
  const left = stay.now ? null : (stay.until ?? null);
  const end = left ?? (stay.now ? now : null);
  const ms = entered !== null && end !== null && end >= entered ? end - entered : null;
  return { entered, left, ms, sofar: stay.now };
}

/**
 * Which lines of the card's history (`lines`, in the order kept) were written while it was in the stay at `index` of
 * `past`: from the line that brought it there to the one before the line that brought it to the next, by their
 * numbers and never by their times, since two things are often kept in one millisecond. A first stay its history does
 * not say the beginning of begins with the history; the stay it is in now goes on to its end. Split into what was
 * said there (its comments) and the rest of what happened.
 */
export function stretchOf(past: Pick<Stay, 'seq'>[], index: number, lines: HistoryLine[]): { said: Comment[]; happened: HistoryLine[] } {
  const from = index === 0 ? 0 : (past[index]?.seq ?? 0);
  const next = past[index + 1]?.seq;
  const within = lines.filter((line) => line.seq >= from && (next === undefined || line.seq < next));
  return { said: comments(within), happened: happened(within) };
}

/** How it came to a stay, in a line, with who brought it; and the note given as it was moved there, whole. */
export function cameTo(stay: Pick<Stay, 'came' | 'by' | 'note' | 'column'>): { said: string; note: string } {
  const by = stay.by || 'somebody';
  const said = {
    added: `Added here by ${by}`,
    on: `Moved here by ${by}`,
    back: `Sent back here by ${by}`,
    given: `Moved here by ${by}, given more rounds`,
    unread: 'Its history does not say how it came here',
  }[stay.came] ?? `Moved here by ${by}`;
  return { said, note: stay.note.trim() };
}

/** How it left a stay, in a word or two, with the whole of what that was said with and the round it ended; where it is now, what it waits on. */
export function wentFrom(stay: Pick<Stay, 'went' | 'words' | 'round' | 'now' | 'asked'>): { said: string; words: string; round: number } {
  const said =
    {
      passed: 'Passed',
      back: 'Sent back',
      left: 'Left for a person',
      asked: 'Asked something, then moved on',
      asks: 'Waits on an answer to what it asked',
      moved: 'Moved on',
    }[stay.went] ?? (stay.now ? 'It is here now' : 'Moved on');
  return { said, words: stay.words.trim(), round: stay.round };
}

/**
 * What some turns came to, added as the card's cost adds a round's: how many, the tokens of those that said, what
 * those that said cost and how many said nothing of it (which is no cost of nought), how long they were at work, and
 * how many said nothing of what they took. The cost's words say it (`spentSaid`).
 */
export function spentOf(turns: Pick<CostTurn, 'says' | 'sent' | 'wrote' | 'cost_usd' | 'cost_said' | 'took_ms' | 'status'>[]): Spent {
  const spent: Spent = { turns: turns.length, sent: 0, wrote: 0, cost_usd: 0, cost_unsaid: 0, took_ms: 0, unsaid: 0 };
  for (const turn of turns) {
    if (!turn.says) spent.unsaid += 1;
    spent.sent += turn.sent;
    spent.wrote += turn.wrote;
    spent.cost_usd += turn.cost_usd;
    if (turn.cost_said === false && (turn.status === 'done' || turn.status === 'failed')) spent.cost_unsaid! += 1;
    spent.took_ms += turn.took_ms ?? 0;
  }
  return spent;
}

/** What a step it is expected to take says: where, what is to happen, on what it is taken, what else is so of it, and whose. */
export function stepSaid(step: Pick<Step, 'column' | 'says' | 'when' | 'also' | 'who' | 'again' | 'kind'>): { title: string; says: string; when: string; also: string[]; who: string } {
  const title = step.kind === 'asks' ? `Asks, in ${called(step.column)}` : step.again ? `${called(step.column)} again` : called(step.column);
  return { title, says: step.says, when: step.when, also: step.also, who: step.who };
}

/** The how-manyeth time the card came to the column of the stay at `index`: nothing the first time. */
export function againSaid(past: Pick<Stay, 'column'>[], index: number): string {
  const column = past[index]?.column;
  const times = past.slice(0, index + 1).filter((one) => one.column === column).length;
  if (times <= 1) return '';
  return times === 2 ? 'the second time here' : times === 3 ? 'the third time here' : `${times} times here`;
}
