// Activity's Processes as the rows of one table (`views/processes.tsx`,
// laid out by the one table view as a project's pipelines are): a row
// for each process (a blueprint at work, kept by the daemon as an
// instance), in the tree's order (`conductors.ts`): rooted at the factory's
// conductor, each followed by what is under it. A row says what it runs,
// how it stands, what was decided of it where it failed, what its row has
// to say beside (`noted.ts`), its labels, its key, project and
// environment, the conductor that looks after it, what it is under in
// the tree (a relation to the list's own rows, which the view laid out as
// a graph draws as a line), what it holds and when it last changed.
//
// The list's first views are All processes and Pipelines, the second held
// to the label `pipeline` (the Pipelines page beside a project's tables
// keeps what it shows of each pipeline: its source, reads, shapes and
// writes, which the processes list does not say). Its note is red where
// the process failed and amber where it went on past what it says, by
// the view's own colours. These are functions of plain values, with their
// cases in `processrows.test.ts`.

import type { Instance } from './api.ts';
import { conductorActor, decidedSaid, isConductor, rooted, unversioned } from './conductors.ts';
import { noteOf } from './noted.ts';
import type { Field, Named, Row, View } from './table.ts';
import type { Colouring } from './tinting.ts';

/** What the list is called, as its views are kept (`listviews.ts`), and the table its `under` names rows of. */
export const PROCESSES_LIST = '@processes';

/** Where its views are kept: of no project, whichever projects Activity shows. */
export const PROCESSES_AT = '@';

/** The label of a pipeline's processes, as `std/fill`, `std/connect`, `std/synced` and `std/pipeline` say. */
export const PIPELINE = 'pipeline';

/** The ways a process stands, in the order a status column offers them. */
export const STATUSES: Instance['status'][] = ['starting', 'active', 'done', 'failed', 'stopped'];

/** The view everything is in, and the one held to pipelines. */
export const ALL_PROCESSES = 'All processes';
export const PIPELINES_VIEW = 'Pipelines';

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });

/** A process's labels: none where what was read says none, or says them as a daemon from before did (a mapping). */
export function labelsOf(one: { labels?: unknown }): string[] {
  return Array.isArray(one.labels) ? one.labels.filter((label): label is string => typeof label === 'string') : [];
}

/** Each label the processes carry, in the order first met, after those every list offers. */
export function labelsAmong(processes: readonly { labels?: unknown }[]): string[] {
  const seen = new Set<string>(['pipeline', 'conductor']);
  for (const one of processes) for (const label of labelsOf(one)) seen.add(label);
  return [...seen];
}

/** The list's columns, in the order they stand: its labels offer each label there is among `processes`. */
export function processFields(labels: readonly string[] = ['pipeline', 'conductor']): Field[] {
  return [
    field('title', 'text', { label_chosen: 'Blueprint', required: true }),
    field('status', 'choice', { of: [...STATUSES], colours: { starting: 'blue', active: 'green', done: 'grey', failed: 'red', stopped: 'grey' } }),
    field('decided', 'text', { label_chosen: 'Decided' }),
    field('note', 'text', { label_chosen: 'Note' }),
    field('labels', 'list', { of: [...labels], label_chosen: 'Labels' }),
    field('key', 'text', { label_chosen: 'Key' }),
    field('project', 'text', { label_chosen: 'Resource group' }),
    field('environment', 'text', { label_chosen: 'Environment' }),
    field('looked', 'text', { label_chosen: 'Looked after by' }),
    field('under', 'record', { of: [PROCESSES_LIST], label_chosen: 'Under' }),
    field('holds', 'text', { label_chosen: 'Holds' }),
    field('updated', 'time', { label_chosen: 'Updated' }),
    // Pressed from a row: its details in the drawer, its note whole and its labels to change (`views/processes.tsx`).
    { ...field('details', 'button', { label_chosen: 'Details' }), button: { label: 'Details…', open: 'row', in: 'drawer' } },
  ];
}

/** Its note in the red of a failure where it failed, else in the amber of a warning where it says anything. */
export const NOTE_COLOURS: Colouring[] = [
  { field: 'status', is: 'any', value: ['failed'], colour: 'red', cell: 'note' },
  { field: 'note', is: 'filled', colour: 'amber', cell: 'note' },
];

/** The views the list begins with, before its reader keeps any of their own: everything, and its pipelines. */
export const FIRST_VIEWS: View[] = [
  { name: ALL_PROCESSES, kind: 'table', by: null, hides: ['under'], colours: NOTE_COLOURS },
  { name: PIPELINES_VIEW, kind: 'table', by: null, hides: ['under', 'decided'], filter: [{ field: 'labels', is: 'any', value: [PIPELINE] }], colours: NOTE_COLOURS },
];

/** How a row says what each process runs, and where. */
export interface Calling {
  /** A project's name, by its id. */
  project: (id: string) => string;
  /** What the conductor of a place is called: the factory's (`@`) or a project's. */
  conductor: (actor: string) => string;
  /** Whether the project of a process has environments, where its row says it runs under none. */
  hasEnvironments?: (project: string | null) => boolean;
}

/** The rows, in the tree's order, and what their relation names (the list's own rows), of `processes`. */
export function processRows(processes: readonly Instance[], calling: Calling): { rows: Row[]; named: Named } {
  const byId = new Map(processes.map((one) => [one.id, one]));
  const rows: Row[] = rooted(processes).map(({ instance, under }, at) => {
    const note = noteOf(instance);
    const looking = instance.supervisor ? byId.get(instance.supervisor) : undefined;
    const environment = instance.environment ? instance.environment : calling.hasEnvironments?.(instance.project) ? 'none' : null;
    return {
      id: instance.id,
      number: at + 1,
      position: at,
      created: instance.created,
      updated: instance.updated,
      data: {
        title: unversioned(instance.blueprint),
        status: instance.status,
        decided: decidedSaid(instance, processes),
        note: note ? note.says.replace(/`/g, '') : null,
        labels: labelsOf(instance),
        key: instance.key,
        project: instance.project ? calling.project(instance.project) : null,
        environment,
        looked: instance.supervisor ? calling.conductor(conductorActor(looking ? looking.project : placeHint(instance))) : null,
        under,
        holds: instance.holds.length > 0 ? instance.holds.join(', ') : null,
        updated: instance.updated,
      },
    };
  });
  const titles = [field('title', 'text', { required: true })];
  // A row is named by what it runs and its key, as the tree says it under its parent.
  const named = rows.map((row) => ({ ...row, data: { title: row.data.key && row.data.key !== row.data.title ? `${String(row.data.title)} (${String(row.data.key)})` : row.data.title } }));
  return { rows, named: { [PROCESSES_LIST]: { fields: titles, rows: named } } };
}

/**
 * Where the conductor that looks after a process is the conductor of, where the conductor itself is not among what was
 * read: a conductor is looked after by the factory's, anything else by its project's.
 */
function placeHint(one: Pick<Instance, 'project' | 'blueprint' | 'labels'>): string | null {
  return isConductor(one) ? null : one.project;
}

/** The columns a list of these rows draws: what no row says anything in (a note, what was decided) is no column until one does. */
export function drawnFields(fields: readonly Field[], rows: readonly Row[], leave: readonly string[] = []): Field[] {
  const said = (name: string) => rows.some((row) => row.data[name] !== null && row.data[name] !== undefined && row.data[name] !== '');
  return fields.filter((one) => !leave.includes(one.name) && (!['note', 'decided'].includes(one.name) || said(one.name)));
}

/** What a row is under in the tree, for the table to set it in by: nothing at a root. */
export const underRow = (row: Row): string | null => (typeof row.data.under === 'string' ? row.data.under : null);

/** What is sent to change a process's labels from `was` to `next`: what is added and what is removed, each once. */
export function relabelled(was: readonly string[], next: readonly string[]): { add: string[]; remove: string[] } {
  const words = (all: readonly string[]) => [...new Set(all.map((one) => one.trim()).filter(Boolean))];
  const now = words(next);
  return { add: now.filter((one) => !was.includes(one)), remove: words(was).filter((one) => !now.includes(one)) };
}

/** A label as the daemon takes one: lowercase letters, digits and `-`, nothing where nothing is left (`Nightly build` is `nightly-build`). */
export function labelWord(typed: string): string | null {
  const word = typed
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9-]+/g, '-')
    .replace(/^-+|-+$/g, '');
  return word || null;
}
