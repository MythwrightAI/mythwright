// A process's page as tables (card 904): its Runs, a row each, and its
// Steps laid out, a row each with how often it ended, failed and was not
// run in its last runs (`laidout.ts`). Each is laid out by the one table
// view, as a run's steps are (`steprows.ts`).
//
// Functions of plain values, with their cases in `processpage.test.ts`.

import type { Json } from './api.ts';
import type { Run } from './gave.ts';
import type { Flow } from './laidout.ts';
import type { Field, Row, View } from './table.ts';

/** The page's tabs, in order: its runs first. */
export const PROCESS_TABS = ['runs', 'steps', 'triggers', 'settings', 'versions'] as const;
export type ProcessTab = (typeof PROCESS_TABS)[number];
export const TAB_SAID: Record<ProcessTab, string> = { runs: 'Runs', steps: 'Steps', triggers: 'Triggers', settings: 'Settings', versions: 'Versions' };

/** What the lists are called, as their views are kept (`listviews.ts`), and where: of no project. */
export const RUNS_LIST = '@process-runs';
export const LAID_LIST = '@process-steps';
export const LISTS_AT = '@';

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });

/** How a run stands, in the order a status column offers them. */
export const RUN_STATUSES = ['running', 'ok', 'failed', 'cancelled'];

export const RUN_FIELDS: Field[] = [
  field('title', 'text', { label_chosen: 'Run', required: true }),
  field('began', 'time', { label_chosen: 'Began' }),
  field('status', 'choice', { of: RUN_STATUSES, label_chosen: 'Status', colours: { running: 'blue', ok: 'green', failed: 'red', cancelled: 'grey' } }),
  field('trigger', 'text', { label_chosen: 'Trigger' }),
  field('by', 'text', { label_chosen: 'Began by' }),
  field('took', 'duration', { label_chosen: 'Took' }),
  field('error', 'text', { label_chosen: 'Why it failed' }),
];
export const RUNS_VIEW: Pick<View, 'name' | 'kind'> & Partial<View> = { name: 'All runs', kind: 'table', widths: { title: 150, began: 120, status: 100, trigger: 220, by: 160, took: 80, error: 320 } };

export const LAID_FIELDS: Field[] = [
  field('title', 'text', { label_chosen: 'Step', required: true }),
  field('says', 'text', { label_chosen: 'What it does' }),
  field('flow', 'text', { label_chosen: 'Flow' }),
  field('ended', 'number', { label_chosen: 'Ended' }),
  field('failed', 'number', { label_chosen: 'Failed' }),
  field('not_run', 'number', { label_chosen: 'Not run' }),
];
export const LAID_VIEW: Pick<View, 'name' | 'kind'> & Partial<View> = { name: 'All steps', kind: 'table', widths: { title: 140, says: 260, flow: 110, ended: 80, failed: 80, not_run: 80 } };

/** What set a run off, in a few words: its own steps, or what it heard by its handler and the event's topic. */
export function triggerSaid(run: Pick<Run, 'flow' | 'event'>): string {
  if (run.flow === 'main') return 'its own steps, as it was applied';
  const handler = run.flow.startsWith('on.') ? run.flow.slice(3) : run.flow;
  const event = run.event as { topic?: Json } | null;
  const topic = event && typeof event === 'object' && typeof event.topic === 'string' ? event.topic : '';
  return topic ? `${handler}: ${topic}` : handler;
}

/** Who set a run off, as its event says it (`user:…`, `key:…`, `agent:…`), named where `named` knows them. */
export function beganBy(run: Pick<Run, 'event'>, named: (actor: string) => string | null): string {
  const event = run.event as { source?: { actor?: Json } } | null;
  const actor = event && typeof event === 'object' ? event.source?.actor : null;
  if (typeof actor !== 'string' || actor === '') return '';
  return named(actor) ?? actor;
}

/** The rows of a process's runs, newest first as they are read: how long one under way took is how long it has gone on, and one that says not when it ended says nothing. */
export function runRows(runs: readonly Run[], now: number, named: (actor: string) => string | null = () => null): Row[] {
  return runs.map((run, at) => ({
    id: run.id,
    number: at + 1,
    position: at,
    created: run.started,
    updated: run.finished ?? run.started,
    data: {
      title: run.id,
      began: run.started,
      status: run.status,
      trigger: triggerSaid(run),
      by: beganBy(run, named),
      took: run.finished !== null ? run.finished - run.started : run.status === 'running' ? now - run.started : null,
      error: run.error ?? '',
    },
  }));
}

/** The rows of a process's steps laid out, flow by flow: its housekeeping's after the rest. */
export function laidRows(flows: readonly Flow[]): Row[] {
  const ordered = [...flows.filter((one) => !one.housekeeping), ...flows.filter((one) => one.housekeeping)];
  const rows: Row[] = [];
  for (const flow of ordered) {
    for (const step of flow.steps) {
      const at = rows.length;
      rows.push({
        id: `${flow.flow}/${step.key}`,
        number: at + 1,
        position: at,
        created: 0,
        updated: 0,
        data: {
          title: step.key,
          says: step.says ?? '',
          flow: flow.flow === 'main' ? 'its own steps' : `on ${flow.flow}${flow.housekeeping ? ' (housekeeping)' : ''}`,
          ended: step.ended,
          failed: step.failed,
          not_run: step.not_run,
        },
      });
    }
  }
  return rows;
}
