// A comment changed after it was said: what its line of the record's
// history keeps of each change, what is said beside its words, and who may
// change it. Its author edits it; a person who manages the factory redacts
// or deletes anybody's, an agent's among them, and no agent does either
// (`topics::comments`). What may be done is the daemon's to say: this is
// only what is offered.
//
// Functions of plain values, with their cases (`changed.test.ts`).

import { covers } from './holds.ts';
import { when } from './util.ts';

/** One change made to a comment, by whom, when, and for one that removed words, why. */
export interface Change {
  kind: 'edited' | 'redacted' | 'deleted';
  by: string;
  who: string;
  at: number;
  note?: string;
}

/** A comment as it is read to be changed. */
export interface Changed {
  seq: number;
  /** Who said it, as an actor; nothing for the factory. */
  actor: string | null;
  words: string;
  /** Whether a blueprint's step said it, whoever applied the blueprint. */
  through: boolean;
  changes: Change[];
  deleted: boolean;
}

const KINDS = ['edited', 'redacted', 'deleted'];

/** The changes of a comment, from what its line keeps. */
export function changesOf(kept: unknown): Change[] {
  if (!Array.isArray(kept)) return [];
  return kept.flatMap((one: Record<string, unknown> | null) => {
    if (!one || typeof one.kind !== 'string' || !KINDS.includes(one.kind)) return [];
    return [{ kind: one.kind as Change['kind'], by: String(one.by ?? ''), who: String(one.who ?? ''), at: Number(one.at) || 0, ...(typeof one.note === 'string' && one.note ? { note: one.note } : {}) }];
  });
}

/** What is said beside a changed comment, and more for whoever points at it: `edited` for its author's own, `edited by Adam` for anybody else's; nothing for one that is as it was said, or is deleted. */
export function markOf(of: Pick<Changed, 'changes' | 'deleted'>): { says: string; more: string } | null {
  if (of.deleted || of.changes.length === 0) return null;
  // Somebody else's words in it are said to be theirs, whatever its author edited after.
  const theirs = [...of.changes].reverse().find((change) => change.kind === 'redacted');
  const last = of.changes[of.changes.length - 1]!;
  const one = theirs ?? last;
  const note = theirs?.note ? `: ${theirs.note}` : '';
  return { says: theirs ? `edited by ${theirs.who}` : 'edited', more: `Edited ${when(one.at)}${note}` };
}

/** What stands in the place of a deleted comment: who deleted it, when, and why where they said. */
export function goneSaid(of: Pick<Changed, 'changes' | 'deleted'>): string | null {
  if (!of.deleted) return null;
  const change = of.changes.find((one) => one.kind === 'deleted');
  if (!change) return 'Deleted.';
  return `Deleted by ${change.who}, ${when(change.at)}${change.note ? `: ${change.note}` : ''}`;
}

/** What may be done with a comment by whoever is signed in: its author edits it, and whoever holds `admin` and may erase redacts and deletes it. */
export function mayChange(of: Pick<Changed, 'actor' | 'through' | 'deleted'>, me: string | null, held: string[]): { edit: boolean; remove: boolean } {
  if (of.deleted || !me || me.startsWith('agent:')) return { edit: false, remove: false };
  return { edit: of.actor === me && !of.through, remove: covers(held, 'admin') && covers(held, 'elevated:erase') };
}

/** What is said to whoever removes words, as they do it (`topics::comments::STAYS`). */
export const STAYS =
  "Removed from this factory. Anything still at work with it, a blueprint's run or an agent's turn, is cleared as soon as that work ends. Copies already made, what an agent's own program remembers and pages already open may still show it. So may anything a blueprint, a channel or a question on a card passed it on to, an agent already asked, and a file attached with it.";
