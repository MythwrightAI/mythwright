// A project's pipelines: what a row of its `triggers` names, and the
// blueprints of the project's own that have run in it (loaded with
// `--project`, `from: project` of what it runs); and, from before
// blueprints, what ran under a name in `pipelines/` (`pipelines/check`).
// Which of what has run there are listed first and offered Run is all
// this says; every run of anything is still shown as a pipeline run
// (`staged.ts`). These are functions of plain values, with their cases in
// `pipelines.test.ts`; what is drawn is `views/pipelines.tsx`.

import type { Uses } from './uses.ts';

/** What a pipeline's name began with when pipelines were blueprints: what ran so is listed as one still. */
export const FOLDER = 'pipelines/';

/** How many of a pipeline's latest runs its row shows. */
export const LATEST = 6;

export interface Pipeline {
  /** As anything calls it: `pipelines/check`. */
  name: string;
}

/** Whether what ran is one of a project's pipelines by its name alone: one under `pipelines/`, from before blueprints. */
export function isPipeline(name: string): boolean {
  return name.startsWith(FOLDER) && name.length > FOLDER.length;
}

/**
 * A project's pipelines, by name, each once, from the names of what has
 * run there and what its triggers name (`names`): those `own` names (what
 * its triggers name, and its own blueprints), and those under `pipelines/`.
 */
export function pipelinesOf(names: readonly string[], own: readonly string[] = []): Pipeline[] {
  return [...new Set(names)]
    .filter((name) => isPipeline(name) || own.includes(name))
    .sort((a, b) => a.localeCompare(b))
    .map((name) => ({ name }));
}

/** The names the rows of a project's `triggers` say, each a pipeline that table runs: what is listed of it before it has run. */
export function triggered(rows: readonly { data: Record<string, unknown> }[]): string[] {
  return rows.map((row) => row.data.pipeline).filter((name): name is string => typeof name === 'string' && name !== '');
}

/** What starts a pipeline by itself and by whom, as the rows of the project's `triggers` that name it say: `by hand; as main moves; every 1h`. */
export function startsOf(rows: readonly { data: Record<string, unknown> }[], name: string): string {
  const said = rows
    .filter((row) => row.data.pipeline === name && row.data.paused !== true)
    .map((row) => {
      const cell = (key: string) => (typeof row.data[key] === 'string' ? (row.data[key] as string) : '');
      switch (row.data.on) {
        case 'hand':
          return 'by hand';
        case 'branch':
          return `as ${cell('branch') || 'a branch'} moves`;
        case 'column':
          return `as a card comes to ${cell('column') || 'a column'}`;
        case 'every':
          return `every ${cell('every') || 'so often'}`;
        case 'at':
          return `at ${cell('at') || 'a time of day'}`;
        default:
          return '';
      }
    })
    .filter((one) => one !== '');
  return [...new Set(said)].join('; ');
}

/** Everything else that has run for the project, by name: what is no pipeline (of `pipelinesOf` with the same `own`), the fleet's rounds and a deploy among it. */
export function othersOf(names: readonly string[], own: readonly string[] = []): string[] {
  return [...new Set(names)].filter((name) => !isPipeline(name) && !own.includes(name)).sort((a, b) => a.localeCompare(b));
}

/** A pipeline's name as its row says it: its name, or what comes after the folder of one from before blueprints. */
export function shortName(name: string): string {
  return isPipeline(name) ? name.slice(FOLDER.length) : name;
}

/** Whether Run asks first, in the drawer: where the pipeline is handed something, or the project runs everything under an environment. */
export function asksFirst(params: number, environments: string[]): boolean {
  return params > 0 || environments.length > 0;
}

/** What keeps a project's pipelines that fill a table going. */
export const FILLS = 'std/fills';

/** What keeps a project's triggers, which runs its pipelines as their rows say. */
export const TRIGGERS = 'std/pipeline';

/**
 * Whether Run asks the project's triggers for a run (`pipeline.asked`,
 * said as whoever presses, which the triggers answer as a row that runs
 * it by hand says, under its key and its environment, after asking what
 * whoever pressed holds) rather than applying the pipeline as they do:
 * where the triggers are kept for the project, and only there.
 */
export function asksTriggers(uses: Uses | undefined): boolean {
  return (uses?.applied ?? []).includes(TRIGGERS);
}

/**
 * What the triggers are told by Run: the project, the pipeline, what it is
 * handed, and what this press named its asking (`asked`), which the run
 * the triggers begin for it is found by (`/api/pipelines/begun`) and a
 * refusal of it says: two presses at one moment, from two pages or one,
 * each open their own run and never the other's.
 */
export function askedOf(
  project: string,
  pipeline: string,
  values: Record<string, unknown>,
  asked: string,
): { project: string; pipeline: string; with: Record<string, unknown>; asked: string } {
  return { project, pipeline, with: values, asked };
}

/** Whether what the triggers said of a refusal (`pipeline.refused`) is of the asking `asked`. */
export function refusedOf(said: { asked?: unknown } | undefined, asked: string): boolean {
  return asked !== '' && said?.asked === asked;
}

/** One of a pipeline's latest runs, as its row marks it. */
export interface Mark {
  run: string;
  status: string;
  started: number;
}

/** A pipeline's latest runs, the newest first and no more than its row shows: of each instance it ran as, that instance's own steps' run. */
export function latestOf<R extends { id: string; flow: string; status: string; started: number }>(runs: R[][]): Mark[] {
  return runs
    .flatMap((ofOne) => ofOne.filter((one) => one.flow === 'main'))
    .sort((a, b) => b.started - a.started)
    .slice(0, LATEST)
    .map((one) => ({ run: one.id, status: one.status, started: one.started }));
}

/** Whether a project has a Pipelines line in the side panel and on its page: where its triggers are kept, a pipeline of it runs now, or one fills a table (`std/fills`). */
export function hasPipelines(uses: Uses | undefined): boolean {
  return asksTriggers(uses) || (uses?.applied ?? []).includes(FILLS) || pipelinesOf(uses?.applied ?? []).length > 0;
}
