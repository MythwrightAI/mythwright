// Smart connect (card 808): a file of a project made a table once, from a
// contract an agent proposes and the person who asked approves
// (`views/connect.tsx`, `/api/connect`). What a file may be, what each
// stage is called, what a connect read and came to in words: functions of
// plain values here, with their cases in `connect.test.ts`.

import { call } from './api.ts';

/** The endings of the files that can be connected. */
export const CONNECTABLE = ['csv', 'tsv', 'json', 'jsonl', 'ndjson', 'txt'];

/** Where a file from somebody's computer is put in the project before it is connected. */
export const IMPORTS = 'imports';

/**
 * The files Smart connect offers: those of the project's folder that can be connected, as read, with each already
 * offered (`was`): a file brought from this computer while the read was under way is offered still, and stays chosen.
 */
export function offeredFiles(read: readonly { path: string; dir: boolean }[], was: readonly string[] | null): string[] {
  return [...new Set([...read.filter((one) => !one.dir && connectable(one.path)).map((one) => one.path), ...(was ?? [])])].sort();
}

/** Whether a file can be connected, by the end of its name. */
export function connectable(path: string): boolean {
  const at = path.lastIndexOf('.');
  return at > 0 && CONNECTABLE.includes(path.slice(at + 1).toLowerCase());
}

/** A column of the file, as reading it found it. */
export interface Column {
  name: string;
  filled: number;
  distinct: number;
  longest: number;
  guess: { kind: string; of?: string[]; change?: string };
}

/** What a connect read of its file. */
export interface Read {
  path: string;
  format: string;
  encoding: string;
  separator?: string;
  header?: boolean | null;
  rows: number;
  columns: Column[];
  names_only?: boolean;
  private?: boolean;
}

/** What a connect came to, as its run said it ending. */
export interface Came {
  came?: string;
  added?: number;
  changed?: number;
  removed?: number;
  kept?: number;
  took?: number;
  overwritten?: string[];
  refused_count?: number;
  refused?: { row?: number; field?: string; why?: string }[];
  rows?: number;
  why?: string;
}

/** One file being connected (or connected lately), as `/api/connect` shows it. */
export interface Connect {
  instance: string;
  project: string;
  path: string;
  stage: string;
  waits: boolean;
  by: string;
  asked: number;
  error: string | null;
  pipeline: string | null;
  table: string | null;
  agent: string | null;
  floor: boolean;
  came: Came | null;
  read?: Read | null;
  text?: string | null;
  changed?: string[];
  wrong?: string[];
  /** What it waits for whoever asked to approve: a contract, a round's changes, or its removals past its guard. */
  asks?: 'contract' | 'changes' | 'removals' | null;
  /** Whether it is a round of a file kept in sync, and whether it keeps one in sync. */
  round?: boolean;
  sync?: boolean;
  /** Kept in sync, when it is read again; a round's, what began it (`asked`, `every`, `at`, `watch`) and why late where it was. */
  when?: string | null;
  began?: string | null;
  late?: string | null;
  /** A round's: what changed of the file's shape, the version in force, and what it is to write. */
  reshaped?: string[];
  was_text?: string | null;
  plan?: Plan | null;
}

/** What a round is to write, before it writes. */
export interface Plan {
  rows: number;
  adds: number;
  changes: number;
  removes: number;
  total: number;
  guarded: boolean;
  why: string;
  removing: { id: string; key: unknown }[];
  overwritten: string[];
}

/** The file of `project` at `path` asked to be made a table: once, or kept in sync and read again `when` its contract is to say (`asked`, `every 1h`, `at 02:00 Europe/Zagreb`, `watch`). */
export function ask(project: string, path: string, namesOnly: boolean, agent = '', sync = false, when = 'asked'): Promise<{ instance: string }> {
  return call('POST', '/connect', { project, path, names_only: namesOnly, agent, sync, ...(sync ? { when } : {}) });
}

export function readConnect(instance: string): Promise<Connect> {
  return call<Connect>('GET', `/connect/${encodeURIComponent(instance)}`);
}

/** Approves the proposal, as it is (`contract` nothing) or as changed; or declines it with why. */
export function decide(instance: string, approve: boolean, contract: string, why = ''): Promise<unknown> {
  return call('POST', `/connect/${encodeURIComponent(instance)}`, approve ? { approve: true, contract } : { decline: true, why });
}

/** Where a stage stands, in words. */
export function stageWords(one: Pick<Connect, 'stage' | 'error' | 'table' | 'came'> & { asks?: Connect['asks'] }): string {
  switch (one.stage) {
    case 'syncing':
      return 'Syncing its rows';
    case 'synced':
      return `Synced ${one.table ?? 'the table'}: ${syncedWords(one.came)}`;
    case 'same':
      return 'The file is as it was when it was last synced: nothing written';
    case 'reading':
      return 'Reading the file';
    case 'proposing':
      return 'Asking an agent for a contract';
    case 'waiting':
      return one.asks === 'removals' ? 'Waits for you: rows to take away' : one.asks === 'changes' ? 'Waits for you to approve what it writes' : 'Waits for you to approve it';
    case 'making':
      return 'Making the table';
    case 'loading':
      return 'Loading its rows';
    case 'loaded':
      return `Made ${one.table ?? 'the table'}: ${madeWords(one.came)}`;
    case 'declined':
      return 'Declined: nothing was made';
    case 'expired':
      return 'Nobody approved it in time: nothing was made';
    case 'stopped':
      return 'Stopped: nothing more was made';
    case 'failed':
      return `It did not go on: ${(one.error ?? 'it failed').replace(/^(step \S+ failed: )+/, '').replaceAll('`', '')}`;
    default:
      return one.stage;
  }
}

const plural = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString()} ${n === 1 ? one : many}`;

/** What loading came to, in a line: rows added and values left out. */
export function madeWords(came: Came | null | undefined): string {
  const added = came?.added ?? 0;
  const left = came?.refused_count ?? came?.refused?.length ?? 0;
  return `${plural(added, 'row')} added${left ? `, ${plural(left, 'value')} left out` : ''}`;
}

/** What a round wrote, in a line: rows added, changed, removed and kept, and how long it took. */
export function syncedWords(came: Came | null | undefined): string {
  const kept = came?.kept ? `, ${plural(came.kept, 'row')} kept as asked` : '';
  const took = came?.took !== undefined ? ` · took ${came.took.toLocaleString()} ms` : '';
  return `+${came?.added ?? 0} added, ~${came?.changed ?? 0} changed, −${came?.removed ?? 0} removed${kept}${took}`;
}

/** What a round is to write, in a line. */
export function planWords(plan: Plan): string {
  return `${plural(plan.adds, 'row')} to add, ${plural(plan.changes, 'row')} to change and ${plural(plan.removes, 'row')} to take away, of the table's ${plan.total.toLocaleString()}`;
}

/** The file read, in a line: what it is and how much of it there is. */
export function readWords(read: Read | null | undefined): string {
  if (!read) return '';
  const format = read.format === 'jsonl' ? 'JSON Lines' : read.format.toUpperCase();
  const separator = read.format === 'csv' && read.separator && read.separator !== ',' ? ` parted by ${read.separator === '\t' ? 'tabs' : read.separator}` : '';
  return `${format}${separator}, ${read.encoding.toUpperCase()} · ${plural(read.rows, 'row')} · ${plural(read.columns.length, 'column')}`;
}

/** Who proposed what is shown. */
export function proposedBy(one: Pick<Connect, 'floor' | 'agent'>): string {
  return one.floor || !one.agent ? "No agent proposed a contract: this is the factory's own guess." : `Proposed by ${one.agent}.`;
}

/** A column's kind as a person reads it: `date (read as date:%d/%m/%Y)`, `choice of free, pro`. */
export function kindWords(column: Column): string {
  const { kind, of, change } = column.guess;
  if (kind === 'choice' && of?.length) return `choice of ${of.join(', ')}`;
  return change ? `${kind} (read as ${change})` : kind;
}

/** The connect a told line opens (`connect:<instance>`), where it opens one. */
export function connectOf(place: string): string | null {
  return place.startsWith('connect:') && place.length > 8 ? place.slice(8) : null;
}

/** Whether a pipeline came from a file connected once: what a table says it came from. */
export function cameFrom(fill: { origin?: string; contract: { source: { kind: string; path?: string } } | null }): string | null {
  return fill.origin === 'connect' || fill.contract?.source.kind === 'file' ? (fill.contract?.source.path ?? null) : null;
}
