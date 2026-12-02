// How a table's rows get here, as its Automations part says it
// (`views/rowsource.tsx`): the blueprint that declares the table, what it is
// begun for, when each last came and who said it, and how its last run went.
// Read of what runs the blueprint (`GET /instances/{id}`, whose runs each keep
// the event that set it off), as functions of plain values with their cases.
// Nothing is guessed: what the runs at hand do not say is not said.

import type { Hears, Meta } from './behaving.ts';

/** As much of an event as a run keeps of what set it off. */
export interface Came {
  ts?: number;
  topic?: string;
  source?: { actor?: string | null; instance?: string | null; run?: string | null } | null;
}

/** As much of a run as this goes by, the latest first. */
export interface Ran {
  id: string;
  flow: string;
  status: string;
  started: number;
  error?: string | null;
  event?: Came | null;
}

/** One thing a blueprint is begun for, and when that last came. */
export interface Heard {
  /** `Hears build.ran`, or `Runs each day at 09:00 UTC`. */
  words: string;
  at: number | null;
  /** Who said it, in words: nothing where that is not known. */
  from: string;
  run: string | null;
}

/** Who said an event, in words: something outside the factory by its key's name, a blueprint's step, the factory, or somebody by name. */
export function fromSaid(source: Came['source'], named: (actor: string) => string | null): string {
  if (!source) return '';
  if (source.run || source.instance) return 'by a blueprint';
  const actor = source.actor ?? '';
  if (actor.startsWith('key:') || actor.startsWith('caller:')) {
    const name = named(actor);
    return `by something outside the factory${name ? ` (${name})` : ''}`;
  }
  if (actor === 'system') return 'by the factory';
  const name = actor ? named(actor) : null;
  return name ? `by ${name}` : '';
}

const on = (one: Hears): string => (one.at ? `Runs each day at ${one.at}` : one.every ? `Runs every ${one.every}` : one.on ? `Hears ${one.on}` : '');

/** What the blueprint is begun for, each with when it last came among its runs at hand. */
export function heardOf(meta: Meta | null | undefined, runs: Ran[], named: (actor: string) => string | null): Heard[] {
  return (meta?.hears ?? []).flatMap((one) => {
    const words = on(one);
    if (words === '') return [];
    const last = runs.find((run) => run.flow === `on.${one.name ?? ''}` || (run.flow !== 'main' && !one.name && !!one.on && run.event?.topic === one.on));
    const timed = !one.on;
    return [{ words, at: last ? (timed ? last.started : (last.event?.ts ?? last.started)) : null, from: last && !timed ? fromSaid(last.event?.source, named) : '', run: last?.id ?? null }];
  });
}

/** How the blueprint's last run went, in words, with the run; nothing where it has none at hand. */
export function lastRan(runs: Ran[], ago: (at: number) => string): { words: string; run: string; grave: boolean } | null {
  const last = runs[0];
  if (!last) return null;
  const when = ago(last.started);
  if (last.status === 'running') return { words: `Running now, since ${when}`, run: last.id, grave: false };
  if (last.status === 'failed') return { words: `Last ran ${when}, and failed${last.error ? `: ${last.error}` : ''}`, run: last.id, grave: true };
  return { words: `Last ran ${when}, and went well`, run: last.id, grave: false };
}
