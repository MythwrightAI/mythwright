// A project's pipelines as the rows of one table (`views/pipelines.tsx`,
// laid out by the one table view): a row for each. One that runs is a
// blueprint of the project's own, or one its triggers name; one that fills
// a table is a contract (`fills.ts`). Each row says its name, what it does
// (card 901: what sets it off and what it writes or runs, `build.ran →
// Build times`, `as main moves → gates`, with no kind beside: the owner's
// word, 2026-12-04), its source (for one that fills, the event and who said it
// last: the key, the script, the device; for one that runs, what starts
// it, as its triggers' rows say), the table it fills, whether it is on,
// when it last ran or filled, how often today, how many values were
// refused and rounds failed today, its contract's version, and, for a file
// kept in sync, when it syncs and when its next round begins.
//
// Its source and the table it fills are relations to things of the list's
// own (`@sources`, `@tables`), so that a cell says each by name and the
// view laid out as a graph draws source → pipeline → table
// (`rowgraph.ts`). These are functions of plain values, with their cases
// in `pipelinerows.test.ts`.

import { keptInSync, once, saidBy, whenWords } from './fills.ts';
import type { Fill } from './fills.ts';
import type { Mark } from './pipelines.ts';
import { shortName } from './pipelines.ts';
import type { Field, Named, Row } from './table.ts';
import type { Button } from './buttons.ts';
import { GEAR } from './buttons.ts';

/** What the list is called, as its views are kept (`listviews.ts`). */
export const PIPELINES_LIST = 'pipelines';
/** The things a pipeline's source names: an event as somebody said it, or what starts one that runs. */
export const SOURCES = '@sources';
/** The tables a pipeline fills, by their names. */
export const TABLES = '@tables';

/** A round of one kept in sync under way. */
export const SYNCING = 'Syncing';
export const ON = 'On';
export const PAUSED = 'Paused';
export const ONCE = 'Once';
/** A file being connected whose proposal waits for whoever asked to approve it, and one on its way otherwise. */
export const WAITS = 'Waits for you';
export const CONNECTING = 'Connecting';

/** The stages of a file being connected before it is a pipeline that filled its table (`connect.ts`'s `stageWords`). */
const UNDER_WAY = ['reading', 'proposing', 'waiting', 'making', 'loading', 'syncing'];

/** A file being connected, as `/api/connect` lists it: what of it a row says. */
export interface Connecting {
  instance: string;
  path: string;
  stage: string;
  waits: boolean;
  asked: number;
  pipeline: string | null;
  table: string | null;
  /** Whether it is a round of a pipeline kept in sync, rather than a file being connected. */
  round?: boolean;
}

/** Whether a pipeline that fills was connected once from a file, which its row and drawer say apart (`once` of `fills.ts`). */
export const connectedOnce = once;

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });

/**
 * What a pipeline's row is pressed for, in the order its buttons stand: Sync now, then Pause, or Resume where it is
 * paused, then a gear for its details (card 1100: its settings and contract, `views/pipelinedetails.tsx`).
 */
export const ACTIONS: Button[] = [
  { label: 'Sync now', icon: 'refresh-cw', shows: 'icon', open: 'row', in: 'drawer' },
  // Pause on a pipeline that runs, Resume with a play icon on one that is paused (its State says Paused).
  { label: 'Pause', icon: 'circle-pause', shows: 'icon', open: 'row', in: 'drawer', face: { field: 'state', is: ['Paused'], label: 'Resume', icon: 'circle-play' } },
  // The client's own gear (`signs.gear`), drawn as a quiet icon as the others are (`GEAR` of `views/pressed.tsx`).
  { label: 'Details', icon: GEAR, shows: 'icon', open: 'row', in: 'drawer' },
];

/** Which of them a press of the `which`th button of the Actions column is, counted from 1. */
export const actionOf = (which: number): 'sync' | 'switch' | 'details' => (which === 1 ? 'sync' : which === 2 ? 'switch' : 'details');

/** The list's columns, in the order they stand. */
export const PIPELINE_FIELDS: Field[] = [
  field('title', 'text', { label_chosen: 'Name', required: true }),
  // What it does: what sets it off, and what it writes or runs (`doesOf`).
  field('does', 'text', { label_chosen: 'Does' }),
  field('source', 'records', { of: [SOURCES] }),
  field('fills', 'record', { of: [TABLES] }),
  field('state', 'choice', { of: [ON, PAUSED, ONCE, WAITS, CONNECTING, SYNCING] }),
  field('last', 'time'),
  field('today', 'number'),
  field('refused', 'number'),
  field('failed', 'number'),
  field('contract', 'number'),
  // A file kept in sync: when it syncs (`Every hour`, `At 02:00`, `When the file changes`), and when next by itself.
  field('syncs', 'text'),
  field('next', 'time'),
  // Pressed from a row: a file kept in sync read again now, one paused or resumed, and its details (`views/pipelines.tsx`),
  // three icon buttons side by side in one column, each called by its words (cards 882 and 1100).
  { ...field('actions', 'button', { label_chosen: 'Actions' }), button: ACTIONS },
];

/** What a pipeline that runs came to today, as `/api/pipelines/ran` says (`settings::ran`). */
export interface Tally {
  last: number | null;
  today: number;
  failed: number;
  latest: Mark[];
}

/** A pipeline that runs, as the page read it: its name, what starts it, and whether every row of its triggers is paused. */
export interface Running {
  name: string;
  /** What starts it, each as its triggers' rows say (`by hand`, `every 1h`): none where no row names it. */
  starts: string[];
  /** Whether rows of its triggers name it and every one is paused; `null` where none names it. */
  paused: boolean | null;
}

/** What a row of a pipeline is known by: its kind and its name. */
export function rowIdOf(kind: 'fill' | 'runs' | 'connect', name: string): string {
  return `${kind}:${name}`;
}

/** The source of a pipeline that fills, as a thing of `@sources`: its event, and who said it last where anybody has. */
export function fillSource(fill: Fill): { id: string; title: string } | null {
  // A table kept to its last days is set off by its timer or its time of day.
  const retain = fill.contract?.retain;
  if (retain) return { id: `timer:${retain.when}`, title: whenWords(retain.when) };
  // A file is its file, and its format where its contract says one.
  if (connectedOnce(fill) || keptInSync(fill)) {
    const path = fill.contract?.source.path ?? '';
    if (!path) return null;
    const format = fill.contract?.source.format;
    return { id: `file:${path}`, title: format ? `${path} (${format})` : path };
  }
  const topic = fill.contract?.source.topic ?? fill.contract?.source.path ?? '';
  if (!topic) return null;
  const by = saidBy(fill.steps.source.from);
  return { id: `event:${topic}${by ? `|${by}` : ''}`, title: by ? `${topic}, said by ${by}` : topic };
}

/** What a pipeline does, in a few words: what sets it off, and what it writes or runs (`build.ran → Build times`). */
export const doesOf = (setsOff: string, writes: string): string => `${setsOff || '…'} → ${writes || '…'}`;

/** What a pipeline that runs is started by, each a thing of `@sources`: by hand where nothing else starts it. */
export function runSources(one: Running): { id: string; title: string }[] {
  const said = one.starts.length > 0 ? one.starts : ['by hand'];
  return said.map((words) => ({ id: `starts:${words}`, title: `${words.charAt(0).toUpperCase()}${words.slice(1)}` }));
}

/** The rows, and what their relations name, of a project's pipelines of both kinds. */
export function pipelineRows(
  fills: readonly Fill[],
  running: readonly Running[],
  tallies: Readonly<Record<string, Tally>>,
  called: (table: string) => string,
  connects: readonly Connecting[] = [],
  zone = '',
): { rows: Row[]; named: Named } {
  const sources = new Map<string, Row>();
  const tables = new Map<string, Row>();
  const thing = (id: string, title: string): Row => ({ id, number: 0, data: { title }, position: 0, created: 0, updated: 0 });
  const rows: Row[] = [];
  const row = (id: string, data: Record<string, unknown>): Row => ({ id, number: rows.length + 1, data, position: rows.length, created: 0, updated: 0 });
  for (const fill of fills) {
    const source = fillSource(fill);
    if (source && !sources.has(source.id)) sources.set(source.id, thing(source.id, source.title));
    const table = fill.contract?.fills ?? null;
    if (table && !tables.has(table)) tables.set(table, thing(table, called(table)));
    const failed = Object.values(fill.failed).reduce((all, one) => all + one.count, 0);
    // A round of it under way: waiting for whoever began it, or syncing.
    const round = connects.find((one) => one.round && one.pipeline === fill.name && UNDER_WAY.includes(one.stage));
    const state = connectedOnce(fill) ? ONCE : round ? (round.waits || round.stage === 'waiting' ? WAITS : SYNCING) : fill.on ? ON : PAUSED;
    // A file's is its file, a retention's its timer; any other's the event it hears.
    const retain = fill.contract?.retain;
    const setsOff = retain ? whenWords(retain.when, zone) : fill.contract?.source.kind === 'file' ? (fill.contract.source.path ?? '') : (fill.contract?.source.topic ?? '');
    rows.push(
      row(rowIdOf('fill', fill.name), {
        title: fill.name,
        does: doesOf(setsOff, table ? called(table) : ''),
        source: source ? [source.id] : [],
        fills: table,
        state,
        last: fill.steps.source.last,
        // Connected once, what today came to is the rows its file was read as, whenever that was.
        today: connectedOnce(fill) ? (fill.rounds[0]?.rows ?? fill.steps.writes.added) : fill.steps.source.today,
        refused: fill.steps.reads.refused,
        failed,
        contract: fill.version,
        syncs: retain ? whenWords(retain.when, zone) : keptInSync(fill) ? whenWords(fill.contract?.sync.when ?? '', zone) : null,
        next: (keptInSync(fill) || retain) && fill.on ? (fill.next ?? null) : null,
      }),
    );
  }
  for (const one of running) {
    const tally = tallies[one.name];
    const starts = runSources(one);
    for (const source of starts) if (!sources.has(source.id)) sources.set(source.id, thing(source.id, source.title));
    rows.push(
      row(rowIdOf('runs', one.name), {
        title: shortName(one.name),
        does: doesOf(one.starts.length > 0 ? one.starts.join('; ') : 'by hand', shortName(one.name)),
        source: starts.map((source) => source.id),
        fills: null,
        state: one.paused === null ? null : one.paused ? PAUSED : ON,
        last: tally?.last ?? null,
        today: tally?.today ?? 0,
        refused: null,
        failed: tally?.failed ?? 0,
        contract: null,
      }),
    );
  }
  // A file still being connected is a row of its own until it is a pipeline that filled its table: so what waits for
  // whoever asked is on the page and not in their inbox alone.
  for (const one of connects) {
    if (one.round || !UNDER_WAY.includes(one.stage) || fills.some((fill) => fill.name === one.pipeline)) continue;
    const source = { id: `file:${one.path}`, title: one.path };
    if (!sources.has(source.id)) sources.set(source.id, thing(source.id, source.title));
    if (one.table && !tables.has(one.table)) tables.set(one.table, thing(one.table, called(one.table)));
    rows.push(
      row(rowIdOf('connect', one.instance), {
        title: one.pipeline ?? one.path.split('/').pop() ?? one.path,
        does: doesOf(one.path, one.table ? called(one.table) : ''),
        source: [source.id],
        fills: one.table,
        state: one.waits || one.stage === 'waiting' ? WAITS : CONNECTING,
        last: one.asked || null,
        today: null,
        refused: null,
        failed: null,
        contract: null,
      }),
    );
  }
  const title = [field('title', 'text', { required: true })];
  return { rows, named: { [SOURCES]: { fields: title, rows: [...sources.values()] }, [TABLES]: { fields: title, rows: [...tables.values()] } } };
}

/** Each pipeline that runs, with what starts it (`startsOf`'s words, `; ` between each) and whether every row of its triggers is paused. */
export function runningOf(names: readonly string[], starts: Readonly<Record<string, string>>, paused: Readonly<Record<string, boolean | null>>): Running[] {
  return names.map((name) => ({ name, starts: starts[name] ? starts[name].split('; ') : [], paused: paused[name] ?? null }));
}

/** Whether rows of a project's triggers name `name` and every one is paused; `null` where none names it. */
export function pausedOf(rows: readonly { data: Record<string, unknown> }[], name: string): boolean | null {
  const own = rows.filter((row) => row.data.pipeline === name);
  return own.length === 0 ? null : own.every((row) => row.data.paused === true);
}

/** What a list of `@sources` and `@tables` is called, in a legend: `Sources`, `Tables`. */
export function calledList(of: string): string {
  return of === SOURCES ? 'Sources' : of === TABLES ? 'Tables' : of;
}
