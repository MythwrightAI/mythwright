// System resources (card 852): what the daemon's parts, each project, each agent's turn, hosted service and step spend
// of the machine, as the rows of one table laid out by the one table view (`views/spent.tsx`, as Card times is, its
// views kept in this browser, `listviews.ts`): a row a thing that spends, with its part and state (choices, gathered and
// filtered by), its project, and what it spent a minute and holds (numbers, sorted and summed as numbers). Recorded,
// never written: nobody adds or changes a row.
//
// What the daemon hands (`GET /api/metrics/resources`, followed at `/api/metrics/resources/follow`) and what it comes
// to, as functions of plain values, with their cases in `spentrows.test.ts`.

import type { Field, Row } from './table.ts';

/** One row as the daemon says it (`kernel::spent::Row`). */
export interface Spent {
  part: 'daemon' | 'project' | 'turn' | 'service' | 'step' | 'program';
  part_said: string;
  what: string;
  project: string | null;
  state: 'rest' | 'flight';
  processes: number;
  threads: number;
  cpu_ms: number | null;
  wakes: number | null;
  memory_mb: number | null;
  peak_mb: number | null;
  disk_mb: number | null;
  read_mb: number | null;
  written_mb: number | null;
  said: string | null;
}

/** This machine, as the daemon reads it (`hosting::Resources`). */
export interface Machine {
  cpus: number;
  load1: number | null;
  total_mem_mb: number;
  free_mem_mb: number;
  free_disk_mb: number | null;
  os: string;
}

/** The daemon as a whole (`kernel::spent::Whole`). */
export interface Whole {
  memory_mb: number | null;
  peak_mb: number | null;
  threads: number;
  cpu_ms: number | null;
  wakes: number | null;
}

/** What the daemon hands for a page: its rows, or why the system gives none. */
export interface SpentTable {
  given: boolean;
  said?: string;
  at?: number;
  over_ms?: number | null;
  every_ms?: number;
  daemon?: Whole | null;
  machine?: Machine | null;
  rows: Spent[];
}

/** What the list of System resources is called, as its views are kept (`listviews.ts`). */
export const SPENT_LIST = '@system-resources';

/** How wide what spends begins, so that its figures are in sight beside it. */
export const SPENT_WIDTHS = { what: 220 };

const PARTS = ['Daemon', 'Project', 'Agent turn', 'Service', 'Step', 'Other program'];
const STATES = ['At rest', 'In flight'];

const field = (name: string, kind: string, label: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, label_chosen: label, ...more });

/** The list's columns: what spends, its part, project and state, then what it spends a minute and what it holds. */
export function spentFields(): Field[] {
  return [
    field('what', 'text', 'What', { required: true }),
    field('part', 'choice', 'Part', { of: PARTS, colours: { Daemon: 'grey', Project: 'blue', 'Agent turn': 'purple', Service: 'green', Step: 'amber', 'Other program': 'olive' } }),
    field('project', 'text', 'Project'),
    field('state', 'choice', 'State', { of: STATES, colours: { 'At rest': 'grey', 'In flight': 'green' } }),
    field('cpu', 'number', 'Processor, ms a minute'),
    field('memory', 'number', 'Memory, MB'),
    field('peak', 'number', 'Most memory, MB', { hidden: true }),
    field('disk', 'number', 'Disk, MB'),
    field('written', 'number', 'Written, MB a minute'),
    field('read', 'number', 'Read, MB a minute', { hidden: true }),
    field('wakes', 'number', 'Wakes a minute'),
    field('processes', 'number', 'Programs'),
    field('threads', 'number', 'Threads', { hidden: true }),
    field('said', 'text', 'Not measured'),
  ];
}

/** A row's id: its part, project and what it is, which the daemon gives no two rows alike. */
export const spentId = (one: Spent) => `${one.part}:${one.project ?? ''}:${one.what}`;

/** Each row as a row of the list, in the order the daemon said them. */
export function spentRows(rows: readonly Spent[]): Row[] {
  return rows.map((one, at) => ({
    id: spentId(one),
    number: at + 1,
    data: {
      what: one.what,
      part: one.part_said,
      project: one.project,
      state: one.state === 'flight' ? 'In flight' : 'At rest',
      cpu: one.cpu_ms,
      memory: one.memory_mb,
      peak: one.peak_mb,
      disk: one.disk_mb,
      written: one.written_mb,
      read: one.read_mb,
      wakes: one.wakes,
      processes: one.processes,
      threads: one.threads,
      said: one.said,
    },
    position: at,
    created: 0,
    updated: 0,
  }));
}

const mb = (value: number) => (value >= 1024 ? `${(value / 1024).toFixed(1)} GB` : `${Math.round(value)} MB`);

/** The line over the table: the machine and the daemon as a whole, where the page is the factory's; else nothing. */
export function spentHead(table: SpentTable): string[] {
  const lines: string[] = [];
  const machine = table.machine;
  if (machine) {
    const load = machine.load1 != null ? `, load ${machine.load1.toFixed(2)}` : '';
    const disk = machine.free_disk_mb != null ? `, ${mb(machine.free_disk_mb)} free on its disk` : '';
    lines.push(`This machine: ${machine.cpus} processors${load}, ${mb(machine.free_mem_mb)} of ${mb(machine.total_mem_mb)} memory free${disk}.`);
  }
  const daemon = table.daemon;
  if (daemon) {
    const held = daemon.memory_mb != null ? `${mb(daemon.memory_mb)} held${daemon.peak_mb != null ? ` (at most ${mb(daemon.peak_mb)})` : ''}` : 'its memory not said';
    const cpu = daemon.cpu_ms != null ? `, ${daemon.cpu_ms} ms of a processor a minute` : '';
    lines.push(`The daemon: ${held}, ${daemon.threads} threads${cpu}.`);
  }
  return lines;
}

/** Over how long what is spent a minute was spent, in words. */
export function spentOver(table: SpentTable): string {
  if (!table.given) return '';
  const every = Math.round((table.every_ms ?? 5000) / 1000);
  const over = table.over_ms == null ? 'since each began' : `over the last ${Math.max(1, Math.round(table.over_ms / 1000))} s`;
  return `a minute's worth ${over}, sampled every ${every} s while this page is open`;
}
