// What a step of a run received, as its row on a run's page opens to say
// it (card 904): what it was handed (`with`, and the list it was done for,
// `each`), kept whole while it is in hand and cut to what the factory keeps
// once it has ended (`runs::received`); and, for the run's first step, what
// set the run off. Nothing of it where the run is kept from whoever reads
// it, and said not kept where the step ended before that was kept.
//
// Functions of plain values, with their cases in `received.test.ts`.

import type { Json } from './api.ts';
import type { Run, Step } from './gave.ts';

/** How what a step received stands, for whoever reads it. */
export type Kept = 'whole' | 'cut' | 'not kept' | 'kept from';

/** What is said of what a step received. */
export interface Received {
  kept: Kept;
  /** What it was handed, by name: `with`'s fields, and `each` where it was done for a list. */
  handed: Record<string, Json> | null;
  /** For the run's first step, what set the run off: its topic and what it carried. */
  heard: { topic: string; data: Json } | null;
  /** In a sentence, where there is something to say beside what it was handed. */
  said: string;
}

/** Whether a value is what a value too large to keep was made (`… cut: <n> bytes`). */
export function wasCut(value: unknown): boolean {
  return typeof value === 'string' && value.startsWith('… cut: ') && value.endsWith(' bytes');
}

/** What set `run` off, where something did and it is not kept from whoever reads it. */
export function heardOf(run: Pick<Run, 'event' | 'kept_from'>): Received['heard'] {
  const event = run.event;
  if (run.kept_from || !event || typeof event !== 'object' || Array.isArray(event)) return null;
  const said = event as Record<string, Json>;
  if (typeof said.topic !== 'string') return null;
  return { topic: said.topic, data: said.data ?? null };
}

/** What `step` of `run` received: `first` where it is the run's first step, which is also handed what set the run off. */
export function receivedOf(step: Pick<Step, 'decided'>, run: Pick<Run, 'event' | 'kept_from'>, first: boolean): Received {
  if (run.kept_from) {
    return { kept: 'kept from', handed: null, heard: null, said: 'What set this run off is kept from you, so what this step was handed is not shown.' };
  }
  const heard = first ? heardOf(run) : null;
  const decided = step.decided;
  if (!decided || decided.with === undefined || decided.with === null) {
    return { kept: 'not kept', handed: null, heard, said: decided ? 'What it was handed was not kept: it ended before the factory kept that.' : 'It was no decision of a blueprint, and says nothing of what it was handed.' };
  }
  const handed: Record<string, Json> = { ...decided.with };
  if (Array.isArray(decided.each)) handed.each = decided.each;
  const values = [...Object.values(decided.with), ...(Array.isArray(decided.each) ? decided.each : [])];
  const cut = values.some(wasCut);
  return {
    kept: cut ? 'cut' : 'whole',
    handed,
    heard,
    said: cut ? 'What was too large to keep is cut, each said with how many bytes it was.' : '',
  };
}
