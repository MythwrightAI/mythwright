// The factory's own parts (`shaped` in the daemon): every part the factory
// runs, as a file of its application project, and how each stands; one
// part with what its card says where a new version waits on somebody's
// word; what becomes of it; and yes or no to the workspace offered to a
// factory from before. What reads and follows them is `partspanel.tsx`;
// what is here is the calls and functions of plain values, with their cases.

import { call } from './api.ts';

/** How a part stands: as it ships, the factory's own, waiting on a new version, left (offered no more), marked (holding a place both changed), or its file taken away. */
export type Standing = 'shipped' | 'own' | 'waiting' | 'left' | 'marked' | 'gone';

export interface Part {
  path: string;
  kind: 'blueprint' | 'prompt' | 'package' | 'theme' | 'setting' | 'start';
  standing: Standing;
  /** The card that says a new version waits, where one does. */
  card?: string | null;
  /** How many places both changed differently, where one waits. */
  conflicts?: number;
}

/** How the factory stands with its workspace, and every part. */
export interface Parts {
  workspace: 'none' | 'offered' | 'declined' | 'giving' | 'given';
  space: string | null;
  application: string | null;
  internal: string | null;
  parts: Part[];
  /** Whether this factory gives its workspace and offers it at all. */
  gives: boolean;
  /** Where it is not given: what setting it up would make (none of one it has), and the projects of the internal one's kind there are already, by id. */
  makes?: Makes;
}

/** What setting the workspace up would make, said before it is (card 633). */
export interface Makes {
  application: string | null;
  internal: string | null;
  internal_like: string[];
}

/** One part as it is shown: its file, what it shipped as, what ships now, and what its card says where it waits. */
export interface Shown extends Part {
  file: string | null;
  base: string | null;
  shipped: string | null;
  says?: string;
}

/** What becomes of a part whose new version waits. */
export type How = 'take' | 'keep' | 'leave' | 'hand';

export const parts = {
  list: () => call<Parts>('GET', '/parts'),
  show: (path: string) => call<Shown>('GET', `/parts/part?path=${encodeURIComponent(path)}`),
  settle: (path: string, how: How) => call<{ said: string; card: string | null; conflicts: number }>('POST', '/parts/settle', { path, how }),
  /** Yes or no to the workspace offered; yes may take a project of the factory's as the internal one (`internal`, by id). */
  answer: (setUp: boolean, internal?: string) => call<unknown>('POST', '/parts/workspace', internal ? { set_up: setUp, internal } : { set_up: setUp }),
};

/** What each answer to a waiting part is called on its button, and what it does, in the order offered. */
export const HOWS: [How, string, string][] = [
  ['take', 'Take the merge', 'The two put together written as the file; a place both changed is marked in it.'],
  ['keep', 'Keep mine', 'Yours, as it is.'],
  ['leave', 'Keep mine, stop offering', 'Yours, and no new version of this file offered again.'],
  ['hand', 'Have an agent resolve it', "The two put together, marks and all, given to the resource group's fleet on its card."],
];

/** The parts that wait on somebody's word, in the order of their paths. */
export function waitingOf(all: Parts | null): Part[] {
  return (all?.parts ?? []).filter((part) => part.standing === 'waiting').sort((a, b) => a.path.localeCompare(b.path));
}

/** How many parts the factory changed: its own, left, marked or waiting. */
export function changedOf(all: Parts | null): number {
  return (all?.parts ?? []).filter((part) => part.standing !== 'shipped' && part.standing !== 'gone').length;
}

/** What is said of a waiting part beside its path: where both changed, how many places meet. */
export function meetsSaid(part: Part): string {
  const n = part.conflicts ?? 0;
  if (n === 0) return 'the merge is clean';
  return n === 1 ? 'both changed one place' : `both changed ${n} places`;
}

/** Whether an event the daemon said changes what is shown of the parts. */
export function changesParts(topic: string): boolean {
  return topic.startsWith('part.') || topic === 'blueprint.current' || topic === 'blueprint.removed';
}

/** Which project is offered as the internal one at first: the first already of its kind, else none (one is made). */
export function internalFirst(makes: Makes | undefined): string {
  return makes?.internal_like[0] ?? '';
}

/**
 * What the offer says it does, as `internal` is chosen (a project's id, or
 * nothing to make one): the projects it makes and the one it takes, each by
 * what it is called (`called`).
 */
export function makesSaid(makes: Makes | undefined, internal: string, called: (id: string) => string): string {
  if (!makes) return '';
  const made = [makes.application, internal ? null : makes.internal].filter((name): name is string => Boolean(name));
  const took = internal ? `takes ${called(internal)} as its internal resource group` : '';
  const making = made.length === 0 ? '' : made.length === 1 ? `makes the resource group ${made[0]}` : `makes the resource groups ${made[0]} and ${made[1]}`;
  const both = [making, took].filter(Boolean).join(', and ');
  return both ? `Setting it up ${both}.` : '';
}
