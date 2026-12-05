// What a run's page and a project's Pipelines page read of the daemon,
// beyond what the client's first shapes of it ask for (`api.ts`, which
// is at its ceiling): a step's output from its end, and what came before
// that a page at a time; the
// instances of one blueprint; and who applied what a run is of.
// Nothing here keeps or follows anything: the views do.

import { signal } from '@preact/signals';
import { nameOf } from './behaving.ts';
import { api, call } from './api.ts';
import type { Graph, Instance, LogLine, Run } from './api.ts';

const id = encodeURIComponent;

/** Some lines of a step's output, and where its beginning was let go, in the daemon's words. */
export interface Lines {
  lines: LogLine[];
  let_go: string | null;
}

/** The last `most` lines a step wrote that are kept, each with where it is in the whole (`Logs::tail`, through the run's log route). */
export function tailLog(run: string, step: string, most: number): Promise<Lines> {
  return call<{ lines: LogLine[]; let_go?: string | null }>('GET', `/runs/${id(run)}/steps/${id(step)}/log?tail=${most}`).then((page) => ({ lines: page.lines, let_go: page.let_go ?? null }));
}

/** The `limit` lines a step wrote after line `after` (`Logs::read`): what came before what is drawn. */
export function logBetween(run: string, step: string, after: number, limit: number): Promise<LogLine[]> {
  return call<{ lines: LogLine[] }>('GET', `/runs/${id(run)}/steps/${id(step)}/log?after=${after}&limit=${limit}`).then((page) => page.lines);
}

/** The instances a blueprint of a project ran as, the newest first: each Run of a pipeline is one. */
export function ranAs(project: string, blueprint: string, limit: number): Promise<Instance[]> {
  return call<{ instances: Instance[] }>('GET', `/processes?project=${id(project)}&blueprint=${id(blueprint)}&limit=${limit}`).then((answer) => answer.instances);
}

/** An instance's runs, the latest first. */
export function runsOf(instance: string, limit = 20): Promise<Run[]> {
  return api.runs({ instance, limit });
}

/**
 * The graph of what a run ran, as its instance's page hands it: only where
 * the run is of the very text the instance runs now, and nothing for a
 * blueprint, which has no text. A run with none is shown by its steps.
 */
export function graphOf(run: Pick<Run, 'revision'>, detail: { instance: Instance; graph: Graph | null }): Graph | null {
  return detail.instance.revision === run.revision ? detail.graph : null;
}

/** Who applied what a run is of, as it was when the run began: as the instance's versions say, else nobody said. */
export async function appliedBy(instance: string, began: number): Promise<string | null> {
  const read = await call<{ versions: { applied: number; by_name: string }[] }>('GET', `/processes/${id(instance)}/versions`).catch(() => null);
  return read?.versions.find((one) => one.applied <= began)?.by_name ?? null;
}

/** What each run whose page was opened is of, by its id: what its tab is called. */
export const runsKnown = signal<Record<string, string>>({});

/** Says what a run is of, for its tab. */
export function runIs(run: string, blueprint: string): void {
  if (runsKnown.value[run] !== blueprint) runsKnown.value = { ...runsKnown.value, [run]: blueprint };
}

/** What a run's tab is called: what it is a run of, where that was read, and its id until then. */
export function runTitle(run: string): string {
  const of = runsKnown.value[run];
  return of ? `${nameOf(of)} run` : run;
}

/** A process's steps laid out by flow, with what each came to in its last runs (card 904, `laidout.ts`). */
export function processSteps(instance: string): Promise<import('./laidout.ts').LaidOut> {
  return call('GET', `/processes/${id(instance)}/steps`);
}

/** One definition a process was given, as its Versions tab lists it. */
export interface Version {
  version: number;
  revision: string;
  params: Record<string, unknown>;
  by: string;
  by_name: string;
  applied: number;
  outcome: string;
}

/** Every definition a process was given, the latest first. */
export function processVersions(instance: string): Promise<Version[]> {
  return call<{ versions: Version[] }>('GET', `/processes/${id(instance)}/versions`).then((read) => read.versions);
}
