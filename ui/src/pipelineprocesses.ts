// A project's Pipelines page as its Processes (card 858, the owner's
// word): one table of what runs for the project, each a process (an
// instance, as the daemon keeps it), its first views Pipelines (held to
// the label `pipeline`) and All processes. A pipeline (`pipelinerows.ts`)
// is said on the row of the process that runs it: a table filled by its
// `std/fill`, a file being connected by its `std/connect`, one that runs
// by the latest of its blueprint's processes. A pipeline no process runs
// yet (one its triggers name that never ran) is a row of its own, labelled
// a pipeline, after the tree. What was the folded "Everything else that
// runs here" under the table is the All processes view.
//
// Activity's Processes says a pipeline's process as this page says it, from
// the same rows joined the same way (`withPipelines`, card 901): called by
// the pipeline's name, saying what it does, labelled a pipeline.
//
// These are functions of plain values, with their cases in
// `pipelineprocesses.test.ts`.

import { isGroup } from './filtergroups.ts';
import type { Instance } from './api.ts';
import { unversioned } from './conductors.ts';
import { PIPELINE_FIELDS, PIPELINES_LIST } from './pipelinerows.ts';
import { ALL_PROCESSES, NOTE_COLOURS, PIPELINE, PIPELINES_VIEW, PROCESSES_LIST, processFields } from './processrows.ts';
import type { Field, Named, Row, View } from './table.ts';

/** What only a process says: hidden in the Pipelines view, where a row is what it does for the project. */
const PROCESS_ONLY = ['decided', 'key', 'environment', 'looked', 'under', 'holds', 'labels', 'details'];

/** What only a pipeline says: hidden in the All processes view, where most rows are no pipeline. */
const PIPELINE_ONLY = ['source', 'fills', 'state', 'last', 'today', 'refused', 'failed', 'contract', 'syncs', 'next', 'actions'];

/**
 * The page's columns: a process's, with a pipeline's after its status; a project's own page says no project. What a
 * row is under names the page's own rows, so that a graph of its pipelines draws no process that is none of them.
 */
export function pageFields(labels?: readonly string[]): Field[] {
  const process = processFields(labels)
    .filter((one) => one.name !== 'project')
    .map((one) => (one.name === 'under' ? { ...one, of: [PIPELINES_LIST] } : one));
  // Its name and what it does are the process's own columns, which a pipeline's row fills (`pageRows`).
  const pipeline = PIPELINE_FIELDS.filter((one) => !process.some((own) => own.name === one.name));
  const at = process.findIndex((one) => one.name === 'status') + 1;
  return [...process.slice(0, at), ...pipeline, ...process.slice(at)];
}

/** The views the page begins with, before its reader keeps any of their own: its pipelines, and every process. */
export const PAGE_VIEWS: View[] = [
  { name: PIPELINES_VIEW, kind: 'table', by: null, hides: PROCESS_ONLY, filter: [{ field: 'labels', is: 'any', value: [PIPELINE] }], colours: NOTE_COLOURS },
  { name: ALL_PROCESSES, kind: 'table', by: null, hides: [...PIPELINE_ONLY, 'under'], colours: NOTE_COLOURS },
];

/** What a pipeline's row is run by, as the page read it: a fill's and a file being connected's process, by its id. */
export interface RunBy {
  /** The process of each pipeline that fills, by its row's id (`fill:<name>`). */
  fills: Readonly<Record<string, string | null>>;
}

/**
 * The process that runs the pipeline of `row`, among `processes`: a fill's own, a file being connected's, and for one
 * that runs, the latest of its blueprint's processes at the root of the project (what its triggers start).
 */
export function processOf(row: Row, processes: readonly Instance[], by: RunBy): Instance | null {
  const byId = (id: string | null | undefined) => (id ? (processes.find((one) => one.id === id) ?? null) : null);
  if (row.id.startsWith('fill:')) return byId(by.fills[row.id]);
  if (row.id.startsWith('connect:')) return byId(row.id.slice('connect:'.length));
  if (!row.id.startsWith('runs:')) return null;
  const name = row.id.slice('runs:'.length);
  const runs = processes.filter((one) => one.parent === null && unversioned(one.blueprint) === name);
  return runs.reduce<Instance | null>((latest, one) => (latest && latest.updated >= one.updated ? latest : one), null);
}

/** The page's rows: the processes in the tree's order, each saying the pipeline it runs; and what each row is. */
export interface PageRows {
  rows: Row[];
  named: Named;
  /**
   * The pipeline each row of one is, for its drawer and its buttons: `fill:<name>`, `runs:<name>`, `connect:<id>`. A
   * row that runs a pipeline is known by the pipeline's id, so that it is found as it was before it ran.
   */
  pipelines: Record<string, string>;
  /** The process each row of one is, by the row's id. */
  processes: Record<string, string>;
}

/** A row's labels with `pipeline` first where it has not got it: a process that runs a pipeline is one pipeline's. */
function labelled(labels: unknown): string[] {
  const all = Array.isArray(labels) ? labels.filter((one): one is string => typeof one === 'string') : [];
  return all.includes(PIPELINE) ? all : [PIPELINE, ...all];
}

/** What is read of one project's pipelines to say each on the process that runs it: its rows (`pipelineRows`), and what runs each. */
export interface PipelinesRead {
  rows: readonly Row[];
  by: RunBy;
}

/**
 * Activity's rows (`processRows`), each process that runs a pipeline said as the project's Pipelines page says it: called
 * by the pipeline's name, what it does, and labelled a pipeline; found by `processOf`, as the page finds it. A row keeps
 * its process's id, since Activity lists the processes of many projects, whose pipelines may share a name.
 */
export function withPipelines(rows: readonly Row[], instances: readonly Instance[], read: Readonly<Record<string, PipelinesRead>>): Row[] {
  const said = new Map<string, Row>();
  for (const [project, one] of Object.entries(read)) {
    const own = instances.filter((process) => process.project === project);
    for (const pipeline of one.rows) {
      const process = processOf(pipeline, own, one.by);
      if (process && !said.has(process.id)) said.set(process.id, pipeline);
    }
  }
  return rows.map((row) => {
    const pipeline = said.get(row.id);
    return pipeline ? { ...row, data: { ...row.data, title: pipeline.data.title, does: pipeline.data.does, labels: labelled(row.data.labels) } } : row;
  });
}

/** The processes' rows (`processRows`) and the pipelines' (`pipelineRows`) made one table. */
export function pageRows(
  processes: { rows: Row[]; named: Named },
  pipelines: { rows: Row[]; named: Named },
  instances: readonly Instance[],
  by: RunBy,
): PageRows {
  const said = new Map<string, Row>();
  const alone: Row[] = [];
  for (const pipeline of pipelines.rows) {
    const process = processOf(pipeline, instances, by);
    if (process && !said.has(process.id) && processes.rows.some((row) => row.id === process.id)) said.set(process.id, pipeline);
    else alone.push(pipeline);
  }
  // Each process's row by the id it is known by on the page: its pipeline's where it runs one.
  const idOf = (process: string) => said.get(process)?.id ?? process;
  const opened: Record<string, string> = {};
  const ran: Record<string, string> = {};
  const rows: Row[] = processes.rows.map((row) => {
    const pipeline = said.get(row.id);
    const under = typeof row.data.under === 'string' ? idOf(row.data.under) : null;
    ran[idOf(row.id)] = row.id;
    if (!pipeline) return { ...row, data: { ...row.data, under } };
    opened[pipeline.id] = pipeline.id;
    // Called by what it does for the project (Build times), not by the blueprint that does it (std/fill).
    return { ...row, id: pipeline.id, data: { ...row.data, ...pipeline.data, labels: labelled(row.data.labels), under } };
  });
  const after = rows.length;
  for (const [at, pipeline] of alone.entries()) {
    opened[pipeline.id] = pipeline.id;
    rows.push({ ...pipeline, number: after + at + 1, position: after + at, data: { ...pipeline.data, blueprint: null, labels: [PIPELINE], status: null, under: null } });
  }
  // Its rows are named as the page's own, what they are under among them.
  const { [PROCESSES_LIST]: own, ...beside } = processes.named;
  const named: Named = { ...beside, ...pipelines.named };
  if (own) {
    const titled = (row: Row): Row => {
      const pipeline = said.get(row.id);
      return pipeline ? { ...row, id: pipeline.id, data: { title: pipeline.data.title } } : row;
    };
    named[PIPELINES_LIST] = { ...own, rows: own.rows.map(titled) };
  }
  return { rows, named, pipelines: opened, processes: ran };
}

/**
 * Whether the page says it has no pipelines yet: where the view is held to pipelines (Pipelines, or one a reader made
 * so) and no row is labelled one. Its conductor, and anything else it runs, is no pipeline.
 */
export function noPipelines(view: Pick<View, 'filter'>, rows: readonly Row[]): boolean {
  return heldToPipelines(view) && pipelinesAmong(rows).length === 0;
}

/** The rows labelled a pipeline. */
export function pipelinesAmong(rows: readonly Row[]): Row[] {
  return rows.filter((row) => Array.isArray(row.data.labels) && row.data.labels.includes(PIPELINE));
}

/** Whether a view is held to pipelines, so that what it lists is called pipelines (its search, its count, its legend). */
export function heldToPipelines(view: Pick<View, 'filter'>): boolean {
  return (view.filter ?? []).some((one) => !isGroup(one) && one.field === 'labels' && one.is === 'any' && Array.isArray(one.value) && one.value.includes(PIPELINE));
}
