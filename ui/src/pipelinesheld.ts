// A project's pipelines and their latest runs as the page reads them: the
// names its triggers' rows say and its own blueprints (`pipelineNames`),
// and each pipeline's latest runs (`marksOf`). The Pipelines page reads by
// these, and so does the side panel's Pipelines line once it is unfolded,
// which keeps what it read for the page (`pipelinesOf` here) and follows
// it while it is unfolded: as a run of the project begins or ends, and as
// a row of its triggers changes, never on a timer. Which pipeline the page
// is asked to show is `pipelineAsked`, which a tab of the page opened at
// one says too (`at`). What a line says is `inside.ts`.

import { signal } from '@preact/signals';
import { api, call } from './api.ts';
import type { Instance } from './api.ts';
import type { Listed } from './blueprintlist.ts';
import { coalesce, stream } from './events.ts';
import { latestOf, pipelinesOf as named, startsOf, triggered } from './pipelines.ts';
import type { Mark } from './pipelines.ts';
import { pausedOf } from './pipelinerows.ts';
import type { Connecting, Tally } from './pipelinerows.ts';
import { ranAs, runsOf } from './runread.ts';
import { onOpened, openTab } from './store.ts';
import type { Tab } from './tab.ts';

/** The table whose rows say what runs a project's pipelines. */
export const TRIGGERS_TABLE = 'triggers';

/** A pipeline's latest runs, by its name. */
export type Marks = Record<string, Mark[]>;

/** What has run in `project` and what its triggers name (`ran`), and those that are its own (`own`): what its pipelines are told apart by. */
export async function pipelineNames(project: string): Promise<{ ran: string[]; own: string[]; starts: Record<string, string>; paused: Record<string, boolean | null> }> {
  // What its triggers name is listed before it has run.
  const rows = api.records(project, TRIGGERS_TABLE).catch(() => []);
  const listed = call<{ blueprints: Pick<Listed, 'name' | 'from'>[] }>('GET', `/projects/${encodeURIComponent(project)}/blueprints`);
  const [{ blueprints }, read] = await Promise.all([listed, rows]);
  const names = triggered(read);
  const starts = Object.fromEntries(names.map((name) => [name, startsOf(read, name)]));
  const paused = Object.fromEntries(names.map((name) => [name, pausedOf(read, name)]));
  return { ran: [...names, ...blueprints.map((one) => one.name)], own: [...names, ...blueprints.filter((one) => one.from === 'project').map((one) => one.name)], starts, paused };
}

/** The latest runs of each of `names` in `project`. */
export async function marksOf(project: string, names: string[]): Promise<Marks> {
  const all = await Promise.all(
    names.map(async (name) => {
      const ran = await ranAs(project, name, 6).catch(() => [] as Instance[]);
      return [name, latestOf(await Promise.all(ran.map((one) => runsOf(one.id, 5).catch(() => []))))] as const;
    }),
  );
  return Object.fromEntries(all);
}

/** What each of `names` that runs in `project` came to since `since` (the day's start, as the reader has it): when it last began, how often, how many failed, its latest runs. */
export async function talliesOf(project: string, names: string[], since: number): Promise<Record<string, Tally>> {
  if (names.length === 0) return {};
  const asked = names.map((name) => `&name=${encodeURIComponent(name)}`).join('');
  const read = await call<{ pipelines: Record<string, { last: number | null; today: number; failed: number; latest: { run: string; status: string; started: number }[] }> }>('GET', `/pipelines/ran?project=${encodeURIComponent(project)}&since=${since}${asked}`);
  return read.pipelines;
}

/** The files of `project` being connected or connected lately (`/api/connect`), as whoever asks may see them. */
export async function connectsOf(project: string): Promise<Connecting[]> {
  const read = await call<{ connects: Connecting[] }>('GET', `/connect?project=${encodeURIComponent(project)}`);
  return read.connects;
}

/** What the side panel read of each project's pipelines: their names in the page's order and their latest runs. */
export const pipelinesOf = signal<Record<string, { names: string[]; marks: Marks }>>({});

const readers = new Map<string, () => void>();

/** Reads `project`'s pipelines and their latest runs again, once for a burst of asking. */
export function readPipelines(project: string): void {
  let reader = readers.get(project);
  if (!reader) {
    reader = coalesce(() => {
      void pipelineNames(project)
        .then(async ({ ran, own }) => {
          const names = named(ran, own).map((one) => one.name);
          pipelinesOf.value = { ...pipelinesOf.value, [project]: { names, marks: await marksOf(project, names) } };
        })
        // One that cannot be read is drawn as holding nothing, as a table that cannot be is.
        .catch(() => (pipelinesOf.value = { ...pipelinesOf.value, [project]: { names: [], marks: {} } }));
    }, 120);
    readers.set(project, reader);
  }
  reader();
}

/** How many pipelines were read of `project` on this page: nothing where they were not read. */
export const pipelinesRead = (project: string): number | null => pipelinesOf.value[project]?.names.length ?? null;

/**
 * Reads `project`'s pipelines now and follows them until what is handed
 * back is called. `ours` says whether a run of an instance is the
 * project's, as far as the page knows: what is not known yet may be.
 */
export function followPipelines(project: string, ours: (instance: string | undefined) => boolean): () => void {
  readPipelines(project);
  const runs = stream.on(['run.started', 'run.finished'], (event) => ours(event.source?.instance) && readPipelines(project), () => readPipelines(project));
  const rows = stream.on(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === TRIGGERS_TABLE && readPipelines(project));
  return () => (runs(), rows());
}

/** The pipeline a project's Pipelines page is asked to show, and which asking it was. */
export const pipelineAsked = signal<{ project: string; name: string; asked: number } | null>(null);

/** Asks `project`'s Pipelines page to show the pipeline `name`: brought into view and marked. */
export function askPipeline(project: string, name: string): void {
  pipelineAsked.value = { project, name, asked: (pipelineAsked.peek()?.asked ?? 0) + 1 };
}

/**
 * Opens a project's Pipelines page with one pipeline shown: brought into view and marked. `open` is how: as a tab, or
 * (the table's Fed by, `views/rowsource.tsx`) in the table's place, by `placeFrom`.
 */
export function showPipeline(project: string, name: string, open: (tab: Tab) => void = openTab): void {
  askPipeline(project, name);
  open({ kind: 'pipelines', project, at: name });
}

// A Pipelines page opened at a pipeline however it is opened (by its address, in a tab of its own by the middle button)
// shows it so.
onOpened((tab) => tab.kind === 'pipelines' && tab.at && askPipeline(tab.project, tab.at));
