// A run's steps as the rows of one table (`views/pipelinerun.tsx`, laid
// out by the one table view as Activity's Processes are): a row for each
// step, in the order the run's stages run (`staged.ts`), a task's steps
// set in under it, and a row for each stage the text has that the run has
// not come to. Each says how it stands, what it is, the action it did,
// when it began, how long it took and what it made (`made.ts`): the row
// it wrote, what it gave, why it failed.
//
// What a row opens into (its whole output, why it failed, what it wrote
// to its log, a call's own steps) is the page's; whether it has anything
// to open into is said here. Functions of plain values, with their cases
// in `steprows.test.ts`.

import type { Graph, Step } from './api.ts';
import { madeOf, outputSaid } from './made.ts';
import type { Made } from './made.ts';
import type { Ran, Stage } from './staged.ts';
import { stagesOf } from './staged.ts';
import { stepSays } from './runsaid.ts';
import type { Field, Row, View } from './table.ts';

/** What the list is called, as its views are kept (`listviews.ts`). */
export const STEPS_LIST = '@steps';
/**
 * What a call's own steps opened in its row are called, apart from a run's: they have no row of views of their own and
 * are always a table, whichever view of a run's steps is looked at.
 */
export const CALLED_LIST = '@called-steps';
/** Where its views are kept: of no project, whatever run is read. */
export const STEPS_AT = '@';
export const ALL_STEPS = 'All steps';
export const GRAPH = 'Graph';

/** Where a step stands against what it is meant to reach, in words, in the order a column offers them (card 904). */
export const TRACKS = ['reached', 'not reached', 'on track', 'stuck', 'running', 'waiting', 'failed', 'skipped', 'cancelled'];

/**
 * Where a step stands at `now`, in words: as the daemon said it, and stuck once a step said on track runs past when it
 * becomes stuck, which no event says. Nothing for a step the daemon judged nothing of.
 */
export function trackOf(step: Pick<Step, 'track'> | null, now: number): string | null {
  const said = step?.track;
  if (!said) return null;
  if (said.track === 'on_track' && typeof said.stuck_at === 'number' && now >= said.stuck_at) return 'stuck';
  return said.track.replace('_', ' ');
}

/** The next moment one of `steps` becomes stuck after `now`, for the page to draw itself again then; nothing where none will. */
export function nextStuck(steps: readonly Pick<Step, 'track'>[], now: number): number | null {
  const at = steps.map((one) => one.track?.stuck_at).filter((one): one is number => typeof one === 'number' && one > now);
  return at.length > 0 ? Math.min(...at) : null;
}

/** How a step stands, in the order a status column offers them. */
export const STATUSES = ['running', 'ok', 'failed', 'let fail', 'skipped', 'cancelled', 'waiting', 'not run'];

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });

/** The list's columns, in the order they stand. */
export const STEP_FIELDS: Field[] = [
  field('title', 'text', { label_chosen: 'Step', required: true }),
  field('status', 'choice', { of: STATUSES, label_chosen: 'Status', colours: { running: 'blue', ok: 'green', failed: 'red', 'let fail': 'amber', skipped: 'grey', cancelled: 'grey', waiting: 'grey', 'not run': 'grey' } }),
  field('action', 'text', { label_chosen: 'Action' }),
  field('desired', 'text', { label_chosen: 'Desired' }),
  field('track', 'choice', { of: TRACKS, label_chosen: 'Track', colours: { reached: 'green', 'not reached': 'amber', 'on track': 'blue', stuck: 'red', running: 'grey', waiting: 'grey', failed: 'red', skipped: 'grey', cancelled: 'grey' } }),
  field('started', 'time', { label_chosen: 'Started' }),
  field('took', 'duration', { label_chosen: 'Took' }),
  field('made', 'text', { label_chosen: 'Made' }),
];

/** The view a run's steps are first looked at in: drawn as a graph beside their list (card 930, `views/rungraph.tsx`; card 975). */
export const GRAPH_VIEW: Pick<View, 'name' | 'kind'> & Partial<View> = { name: GRAPH, kind: 'graph' };

/** The view everything is in, its columns as wide as what they hold is long. */
export const FIRST_VIEW: Pick<View, 'name' | 'kind'> & Partial<View> = { name: ALL_STEPS, kind: 'table', widths: { title: 160, status: 100, action: 120, desired: 220, track: 100, started: 110, took: 80, made: 300 } };

/** A step of a run as its row is drawn from it. */
export interface StepLine {
  /** Its row's id: the run's and the step's, so that a call's steps opened in its row are rows of their own. */
  id: string;
  /** What the text calls it. */
  key: string;
  /** What it says it is for, as far as its first full stop, where the run is of the text drawn (`runsaid.ts`); nothing else. */
  says: string;
  /** Its own record; nothing for a stage the run has not come to. */
  step: Step | null;
  stage: Stage;
  made: Made;
  /** It starts a blueprint of its own (`call`, `spawn`), whose steps it opens into. */
  calls: boolean;
  /** The row it is set in under: a task's, for a step of the task. */
  under: string | null;
}

/** Of a run's graph, each step the text has by its name, a task's steps too: what it does (`target`). */
function targets(graph: Pick<Graph, 'nodes'> | null, flow: string): Map<string, { kind: string; target: string }> {
  return new Map((graph?.nodes ?? []).filter((one) => one.group === flow && one.kind !== 'trigger').map((one) => [one.name, { kind: one.kind, target: one.target }]));
}

/** The action a step did: what its blueprint decided it as, else what the text says; a call with the blueprint it calls. */
export function actionOf(step: Pick<Step, 'decided'> | null, node: { kind: string; target: string } | undefined, calls: boolean): string {
  const decided = step?.decided as { do?: unknown; with?: { blueprint?: unknown } } | null | undefined;
  const does = typeof decided?.do === 'string' ? decided.do : node ? (node.kind === 'action' ? node.target : node.kind) : '';
  // What a blueprint decided as a call says the blueprint it calls, whatever its row is known as.
  const asked = typeof decided?.with?.blueprint === 'string' && (does === 'call' || does === 'spawn') ? decided.with.blueprint : '';
  if (!calls && !asked) return does;
  const called = asked || (node && node.kind !== 'action' ? node.target : '');
  return called ? `${does || 'call'} ${called}` : does;
}

/** The lines of a run: each step in the order its stages run, a task's after it and under it, each stage not come to as one. */
export function stepLines(run: Ran & { id: string }, graph: Pick<Graph, 'nodes'> | null, now: number): StepLine[] {
  const stages = stagesOf(run, graph, now);
  const lines: StepLine[] = [];
  const idOf = (key: string) => `${run.id}/${key}`;
  for (const stage of stages) {
    // A call is known by the text's graph, by the child its output names, or by what its blueprint decided it as.
    const decided = (stage.head?.decided as { do?: unknown } | null | undefined)?.do;
    const calls = stage.kind === 'call' || stage.kind === 'spawn' || decided === 'call' || decided === 'spawn';
    const head = stage.head;
    const nothing: Made = { words: '', row: null, failed: false, more: false };
    const said = (key: string) => stepSays(graph ? { graph, revision: run.revision } : null, run, key);
    lines.push({ id: idOf(stage.key), key: stage.key, says: said(stage.key), step: head, stage, made: head ? madeOf(head, calls) : nothing, calls, under: null });
    for (const one of stage.inside) lines.push({ id: idOf(one.step), key: one.step, says: said(one.step), step: one, stage, made: madeOf(one), calls: false, under: head ? idOf(stage.key) : null });
  }
  return lines;
}

/** How a line stands, in the words of the status column: a stage of a task with no row of its own as its steps do together. */
export function standingOf(line: Pick<StepLine, 'step' | 'stage'>): string {
  const status: string = line.step?.status ?? line.stage.status;
  const tolerated = line.step ? line.step.tolerated : line.stage.tolerated;
  return status === 'failed' && tolerated ? 'let fail' : status;
}

/** The rows of the lines, as the table draws them: how long one under way took is how long it has gone on so far. */
export function stepRows(lines: readonly StepLine[], graph: Pick<Graph, 'nodes'> | null, flow: string, now: number): Row[] {
  const nodes = targets(graph, flow);
  return lines.map((line, at) => {
    const step = line.step;
    const started = step?.started ?? (line.step ? null : line.stage.started);
    const finished = step ? step.finished : line.stage.finished;
    return {
      id: line.id,
      number: at + 1,
      position: at,
      created: started ?? 0,
      updated: finished ?? started ?? 0,
      data: {
        title: line.key,
        status: standingOf(line),
        action: actionOf(step, nodes.get(line.key), line.calls),
        desired: step?.track?.desired ?? '',
        track: trackOf(step, now),
        started: started ?? null,
        took: started === null ? null : (finished ?? now) - started,
        made: line.made.words,
        under: line.under,
      },
    };
  });
}

/** What a row is under, for the table to set it in by: nothing at the top. */
export const underStep = (row: Row): string | null => (typeof row.data.under === 'string' ? row.data.under : null);

/** Whether a line opens into anything: its whole output or failure, what it wrote to its log, or a call's own steps. */
export function opensInto(line: Pick<StepLine, 'made' | 'calls' | 'step'>, logged: boolean): boolean {
  return line.step !== null && (line.made.more || line.calls || logged);
}

/** The columns drawn: what no row says anything in is left out until one does (the action, of a run whose text says none; what a step is meant to reach and where it stands, of a run read in a list or from a daemon from before). */
export function stepFields(rows: readonly Row[]): Field[] {
  const said = (name: string) => rows.some((row) => row.data[name] !== null && row.data[name] !== undefined && row.data[name] !== '');
  return STEP_FIELDS.filter((one) => !['action', 'desired', 'track'].includes(one.name) || said(one.name));
}

/**
 * What is said of a run with no step to draw: that none has begun, while it goes on; else how it ended with none of
 * its own, and what it answered where it answered anything (a blueprint a call started, which decided at once).
 */
export function noStepsSaid(run: { status: string; outputs?: unknown }): string {
  if (run.status === 'running') return 'No step has started yet.';
  const answered = outputSaid(run.outputs);
  const ended = run.status === 'ok' ? 'It ended' : `It ended ${run.status}`;
  return answered ? `${ended} with no steps of its own, answering ${answered}.` : `${ended} with no steps of its own, answering nothing.`;
}
