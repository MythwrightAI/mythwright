// Which blueprints an agent's slot activates beyond the hard rules
// (decision 0026, card 1204), as the list of agents says it: in a few
// words for its details, and as its setup writes it. It holds nothing of
// the page, so that its tests can read it.
//
// The daemon holds every rule (`agents::reacting`): what `usual` stands
// for, `none` alone, and that a blueprint named is one there is.

import { signal } from '@preact/signals';

/** What an agent activates as the list of agents says it: as its slot says it, what that comes to, and what runs now. */
export interface Activates {
  said: string[];
  blueprints: string[];
  running: { blueprint: string; instance: string }[];
}

/** A blueprint `usual` stands for, with what it is for. */
export interface Usual {
  name: string;
  description: string;
}

/** What `usual` stands for here, as the list of agents says it. */
export const activatesUsual = signal<Usual[]>([]);

/** Whether what a slot says is the usual: nothing, or `usual` alone. */
export const isUsual = (said: readonly string[]): boolean => said.every((one) => one === 'usual');

/** What an agent activates, in a few words: `std/agent-reactions, the usual`, or `nothing`. */
export function activatesSaid(activates: Activates): string {
  if (activates.blueprints.length === 0) return 'nothing';
  const named = activates.blueprints.join(', ');
  return isUsual(activates.said) ? `${named}, the usual` : named;
}

/** Those it names that are not running now: brought in again, or as the daemon next starts, they are. */
export function notRunning(activates: Activates): string[] {
  const running = new Set(activates.running.map((one) => one.blueprint));
  return activates.blueprints.filter((one) => !running.has(one));
}
