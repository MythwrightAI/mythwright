// How much of the machine's memory what the factory starts may use (card
// 1519): the two limits as the daemon hands them (`/api/system/memory`), and
// how they stand said in sentences.

import { call } from './api.ts';

/** The two limits: for everything the factory starts together, and for each thing it starts. */
export type Limit = 'all' | 'each';

export interface MemoryHeld {
  /** What was said of each: `usual`, `none` or an amount (`12 GB`). */
  all: string;
  each: string;
  /** What is held, in bytes; nothing where no limit is. */
  held: Record<Limit, number | null>;
  /** What the usual comes to on this machine. */
  usual: Record<Limit, number | null>;
  machine: number;
  /** What everything the factory started uses now, where it is known. */
  used: number | null;
  /** Why nothing is held, where nothing can be. */
  why: string | null;
  /** What was ended for lack of memory since the daemon started, the last first. */
  ended: { at: number; part: string; name: string; project: string | null; said: string }[];
}

export const memoryHeld = () => call<MemoryHeld>('GET', '/system/memory');

/** Says one limit: an amount, `usual` or `none`. Held at once. */
export const holdMemory = (which: Limit, said: string) => call<MemoryHeld>('PUT', '/system/memory', { [which]: said });

const GB = 1024 ** 3;

/** Bytes as a person reads them: `12 GB`, `800 MB`. */
export function sized(bytes: number): string {
  if (bytes < GB) return `${Math.round(bytes / 1024 ** 2)} MB`;
  return `${Number((bytes / GB).toFixed(1))} GB`;
}

/** What one limit is now, in a sentence. */
export function limitSaid(now: Pick<MemoryHeld, 'all' | 'each' | 'held' | 'why'>, which: Limit): string {
  const held = now.held[which];
  if (now.why) return now[which] === 'usual' ? 'Not held here.' : `Not held here; said: ${now[which]}.`;
  if (held === null) return 'No limit.';
  return now[which] === 'usual' ? `${sized(held)}, the usual on this machine.` : `${sized(held)}.`;
}

/** What is used now, in a sentence; nothing where it is not known. */
export function usedSaid(now: Pick<MemoryHeld, 'used' | 'machine'>): string | null {
  return now.used === null ? null : `In use now by what the factory started: ${sized(now.used)} of this machine's ${sized(now.machine)}.`;
}
