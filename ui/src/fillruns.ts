// A pipeline's Runs as one table of what each round wrote (card 1099; the owner, 2026-12-07: "a table of the runs that
// were added with the values they emitted would be ideal"), drawn in its drawer by `views/fillruns.tsx` from the rounds
// the daemon says a window at a time (`GET /fills/{project}/{name}/rounds`, `settings::fills::rounds`). A row for each
// row a round wrote: its columns the filled table's own (as many as fit, the title first), then when, whether it was
// added, changed (what it was before said on pointing at the cell) or removed, its source (who said it, from where),
// and Diff and Run. A round that wrote nothing, failed, or is not the reader's to see is one quiet line; one that wrote
// several rows is a line of its own with its rows under it, and past a few of them they are folded under a line that
// says how many more, which opened shows them. These are functions of plain values, with their cases in
// `fillruns.test.ts`.

import { BEGAN, roundWords, saidBy } from './fills.ts';
import type { Round, SaidBy } from './fills.ts';
import type { Button } from './buttons.ts';
import { titleField } from './table.ts';
import type { Field, Row } from './table.ts';

/** A row a round wrote, as the daemon says it. */
export interface Written {
  id: string;
  was: 'added' | 'changed' | 'removed';
  values?: Record<string, unknown> | null;
  /** Of a row changed: what each field it changed was before. */
  before?: Record<string, unknown> | null;
  /** Of a row removed: the value it was known by, and its entry in the Trash. */
  key?: unknown;
  trash?: string | null;
}

/** A round as the window says it: what `round` says, with its rows and who said what began it, where it is said whole. */
export interface RoundRead extends Round {
  kept_from?: boolean;
  /** The rows it wrote, where it is said whole: `rows` is what a file's round says of the file. */
  wrote?: Written[];
  unkept?: boolean;
  from?: SaidBy | null;
}

/** A window of rounds. */
export interface Window {
  pipeline: string;
  fills: string | null;
  rounds: RoundRead[];
  more: boolean;
}

/** How many rounds a window of them holds, as the drawer reads them. */
export const WINDOW_READ = 50;

/** How many rows of a round are drawn before the rest are folded under a line that says how many more. */
export const FEW = 3;

/** How many of the filled table's own columns stand before the round's: as many as fit a drawer, the title first. */
export const OWN = 3;

/** The columns the table adds to the filled table's own, by names no table's field is given. */
export const WHEN = 'round_when';
export const WROTE = 'round_wrote';
export const FROM = 'round_from';
export const ACTS = 'round_acts';
/** What a row is under, by its id: a round's rows under the round's own line. */
export const UNDER = 'round_under';

export const ADDED = 'Added';
export const CHANGED = 'Changed';
export const REMOVED = 'Removed';
export const NOTHING = 'Nothing';
export const FAILED = 'Failed';
export const ROUND = 'Round';
export const KEPT = 'Kept from you';

/** A round's Diff and Run, each a quiet icon called by its words: a drawer is narrow, and words took it whole. */
export const ROUND_ACTS: Button[] = [
  { label: 'Diff', icon: 'file-diff', open: 'row', in: 'drawer', shows: 'icon' },
  { label: 'Run', icon: 'square-arrow-out-up-right', open: 'row', in: 'same', shows: 'icon' },
];

/** Which of them a press of the `which`th button is, counted from 1. */
export const actOf = (which: number): 'diff' | 'run' => (which === 1 ? 'diff' : 'run');

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });

/**
 * How wide each column begins, narrower than a table's own: a drawer is narrow, and as much of a round as fits is seen
 * at once, its rows' own values first. A reader's own widths stand over these.
 */
export function runWidths(table: readonly Field[] | null, held?: ReadonlySet<string>): Record<string, number> {
  const [title, ...rest] = ownFields(table, held);
  return { [title!.name]: 120, ...Object.fromEntries(rest.map((one) => [one.name, 84])), [WHEN]: 84, [WROTE]: 96, [FROM]: 150 };
}

/** What the table's list is called among a project's lists, as its views are kept: one for each pipeline. */
export const runsList = (pipeline: string): string => `pipeline-runs:${pipeline}`;

/**
 * The filled table's own columns that stand first: what its rows are called by, then, as many as `OWN`, the next that
 * the rounds read wrote a value in (`held`, where it is said), in the table's order: a column nothing wrote says nothing.
 */
export function ownFields(table: readonly Field[] | null, held?: ReadonlySet<string>): Field[] {
  const kept = (table ?? []).filter((one) => one.kind !== 'button' && !one.hidden && ![WHEN, WROTE, FROM, ACTS, UNDER].includes(one.name));
  const title = titleField(kept);
  const rest = kept.filter((one) => one !== title);
  const said = held ? [...rest.filter((one) => held.has(one.name)), ...rest.filter((one) => !held.has(one.name))] : rest;
  return [title ?? field('title', 'text', { label_chosen: 'Title' }), ...said].slice(0, OWN);
}

/** The fields the rounds' rows wrote a value in. */
export function heldIn(rounds: readonly RoundRead[]): Set<string> {
  const held = new Set<string>();
  for (const round of rounds) {
    for (const one of round.wrote ?? []) {
      for (const [name, value] of Object.entries(one.values ?? {})) if (value !== null && value !== undefined && value !== '') held.add(name);
    }
  }
  return held;
}

/** The column a round's own line says what it wrote in: the one its rows are called by. */
export const titleOf = (table: readonly Field[] | null): string => ownFields(table)[0]!.name;

/** The table's columns: the filled table's own first, then the round's. */
export function runFields(table: readonly Field[] | null, held?: ReadonlySet<string>): Field[] {
  return [
    ...ownFields(table, held),
    field(WHEN, 'time', { label_chosen: 'When' }),
    field(WROTE, 'choice', { label_chosen: 'Wrote', of: [ADDED, CHANGED, REMOVED, ROUND, NOTHING, FAILED, KEPT] }),
    field(FROM, 'text', { label_chosen: 'Source' }),
    { ...field(ACTS, 'button', { label_chosen: 'Actions' }), button: ROUND_ACTS },
  ];
}

/**
 * Where a round came from, for its Source: who said what began it and from where, or, for a round begun by itself or a
 * press (a file kept in sync: on its timer, at its time of day, as the file changed, Sync now), what began it, and that
 * it was late where the factory was stopped. Said in its round's words before this table (`roundWords`), and lost from
 * a round that wrote rows, which are drawn without them.
 */
export function sourceOf(round: Pick<RoundRead, 'from' | 'began' | 'late'>): string {
  const said = saidBy(round.from);
  if (said || !round.began || !BEGAN[round.began]) return said;
  return `${BEGAN[round.began]}${round.late ? ', late' : ''}`;
}

/** A round's own line: what it wrote in a few words. */
function roundLine(round: RoundRead, called: string, title: string, wrote: string): Row {
  return {
    id: round.run,
    number: 0,
    position: 0,
    created: round.at,
    updated: round.at,
    data: { [called]: title, [WHEN]: round.at, [WROTE]: wrote, [FROM]: sourceOf(round), [UNDER]: null },
  };
}

/** What a round that wrote no rows it can show says: why nothing, that nothing changed, or only its counts. */
export function quietWords(round: RoundRead): string {
  const wrote = round.added + round.changed + round.removed;
  if (wrote > 0) return `${roundWords(round)} · this pipeline keeps no history, so only its counts`;
  if (!round.none && !round.began && !round.came) return round.refused > 0 ? `Nothing changed · ${round.refused} ${round.refused === 1 ? 'value' : 'values'} refused` : 'Nothing changed';
  return roundWords(round);
}

/** What a row a round wrote says in the filled table's own columns. */
function valuesOf(one: Written, called: string): Record<string, unknown> {
  if (one.was !== 'removed') return { ...(one.values ?? {}) };
  const key = one.key === undefined || one.key === null || one.key === '' ? one.id : String(one.key);
  return { [called]: key };
}

/**
 * The table's rows, the latest round first: each round's rows, or its one line where it wrote one row or none; a
 * round's rows past `FEW` folded under a line saying how many more, where `opened` has not got the round. What a line
 * says is in the column `called`, the one the filled table's rows are called by.
 */
export function runRows(rounds: readonly RoundRead[], opened: ReadonlySet<string>, called = 'title'): Row[] {
  const rows: Row[] = [];
  for (const round of rounds) {
    if (round.kept_from) {
      rows.push(roundLine(round, called, 'What this round wrote is not yours to read', KEPT));
      continue;
    }
    if (round.status === 'failed' || round.status === 'running') {
      rows.push(roundLine(round, called, roundWords(round), round.status === 'failed' ? FAILED : NOTHING));
      continue;
    }
    const written = round.wrote ?? [];
    if (written.length === 0) {
      rows.push(roundLine(round, called, quietWords(round), NOTHING));
      continue;
    }
    const each = (one: Written, at: number, under: string | null): Row => ({
      id: `${round.run}/${at}`,
      number: 0,
      position: 0,
      created: round.at,
      updated: round.at,
      data: { ...valuesOf(one, called), [WHEN]: round.at, [WROTE]: one.was === 'added' ? ADDED : one.was === 'changed' ? CHANGED : REMOVED, [FROM]: sourceOf(round), [UNDER]: under },
    });
    if (written.length === 1) {
      rows.push(each(written[0]!, 0, null));
      continue;
    }
    rows.push(roundLine(round, called, `${written.length} rows`, ROUND));
    const shown = opened.has(round.run) || written.length <= FEW + 1 ? written : written.slice(0, FEW);
    shown.forEach((one, at) => rows.push(each(one, at, round.run)));
    if (shown.length < written.length) {
      const more = written.length - shown.length;
      rows.push({ id: `${round.run}/more`, number: 0, position: 0, created: round.at, updated: round.at, data: { [called]: `${more} more ${more === 1 ? 'row' : 'rows'} of this round`, [WROTE]: null, [UNDER]: round.run } });
    }
  }
  return rows;
}

/** What a row is under: a round's rows its own line. */
export const underRound = (row: Row): string | null => (typeof row.data[UNDER] === 'string' ? (row.data[UNDER] as string) : null);

/** The round a row is of, by its run's id: the round's line, each of its rows, and the line of its rows folded. */
export const roundOf = (row: Row): string => row.id.split('/')[0]!;

/** Whether a row is the line of a round's rows folded, which opened shows them. */
export const folded = (row: Row): boolean => row.id.endsWith('/more');

/** What a row changed was before, by field, where it is one: what the cell says on pointing at it. */
export function beforeOf(rounds: readonly RoundRead[], row: Row): Record<string, unknown> | null {
  const [run, at] = row.id.split('/');
  const round = rounds.find((one) => one.run === run);
  const written = round?.wrote ?? [];
  const one = at === undefined ? (written.length === 1 ? written[0] : undefined) : written[Number(at)];
  return one?.was === 'changed' ? (one.before ?? null) : null;
}
