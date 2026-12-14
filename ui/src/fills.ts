// A project's pipelines that fill a table, as its Pipelines page and a
// table's Automations draw them (`views/fills.tsx`, `views/rowsource.tsx`):
// read once from `/api/fills` with what each step came to since the day
// began, and again as one of their rounds ends or their rows change.
// What each step says, what a round's diff is and which pipelines feed a
// table are functions of plain values here, with their cases in
// `fills.test.ts`.

import { call } from './api.ts';

/** Who said what a round was begun for: a person or a key by name, what it called itself (`--from`), and on which device. */
export interface SaidBy {
  who?: string;
  actor?: string | null;
  from?: string | null;
  device?: string | null;
}

export interface Round {
  run: string;
  /** The process whose run it is: a file's rounds are each a process of its own. A daemon from before says none. */
  instance?: string;
  at: number;
  status: string;
  error?: string | null;
  added: number;
  changed: number;
  removed: number;
  refused: number;
  none?: string;
  /** A file's round: how many rows the file had. */
  rows?: number | null;
  /** A file's round: what it came to (`loaded`, `synced`, `same`, `declined`, `expired`), rows written and kept, how long it took, rows written here it overwrote. */
  came?: string | null;
  written?: number | null;
  kept?: number | null;
  took?: number | null;
  overwritten?: number;
  /** A file's round begun by itself: what began it (`every`, `at`, `watch`), and why late where it was. */
  began?: string | null;
  late?: string | null;
  /** A retention pipeline's round: in how many windows its rows went. */
  windows?: number | null;
}

export interface Contract {
  name: string;
  fills: string;
  source: { kind: string; topic?: string; path?: string; format?: string };
  sync: { when: string; key?: string; history?: boolean; approve?: string; deletes?: string };
  fields: { from: string; to: string; kind: string; change?: string }[];
  shape?: { blueprint: string };
  /** A retention pipeline's (card 887): the table it keeps to its last days, how, and when; `fills` is that table. */
  retain?: Retain;
}

/** What a retention pipeline keeps: its table, how many days, the date field a row is aged by (none: when it was made), when, and whether the rest go to the Trash or for good. */
export interface Retain {
  table: string;
  days: number;
  field?: string;
  when: string;
  deletes: string;
}

/** A pipeline that fills a table, as `/api/fills` lists it. */
export interface Fill {
  id: string;
  name: string;
  on: boolean;
  runs: boolean;
  instance: string | null;
  says: string;
  /** `event`, filled as each is said; `connect`, a file made a table once (smart connect); `retain`, a table kept to its last days. */
  origin?: string;
  version: number;
  contract: Contract | null;
  steps: {
    source: { last: number | null; today: number; from: SaidBy | null };
    reads: { today: number; refused: number; none: number };
    shapes: { version: number };
    /** `kept`: the rounds whose rows are of a table not the reader's to read, so not counted for them. */
    writes: { added: number; changed: number; removed: number; kept?: number };
  };
  failed: Record<string, { count: number; why?: string | null; run: string }>;
  rounds: Round[];
  /** A file kept in sync by itself: when its next round begins, where that can be said (on a timer, at a time of day). */
  next?: number | null;
}

/** The table a project's pipelines that fill are kept in. */
export const FILLS_TABLE = 'fills';

/** When the day `now` is in began, where whoever looks is. */
export function midnight(now: number): number {
  const day = new Date(now);
  day.setHours(0, 0, 0, 0);
  return day.getTime();
}

/** A project's pipelines that fill a table, each with what its steps came to today. */
export function readFills(project: string, now = Date.now()): Promise<Fill[]> {
  return call<{ pipelines: Fill[] }>('GET', `/fills?project=${encodeURIComponent(project)}&since=${midnight(now)}`).then((read) => read.pipelines);
}

/** Who said it, in words: `the key insights, from capped.sh on argrgic-pc`. */
export function saidBy(said: SaidBy | null | undefined): string {
  if (!said) return '';
  const who = (said.who ?? '').replace(/^(.*) \(with the key (.*)\)$/, 'the key $2');
  return [who, said.from ? `from ${said.from}` : '', said.device ? `on ${said.device}` : ''].filter((one) => one !== '').join(' ').replace(/^(.*?) from/, '$1, from');
}

/** One of a pipeline's four steps as its card draws it. */
export interface Step {
  n: number;
  name: 'Source' | 'Reads' | 'Shapes' | 'Writes';
  words: string;
  /** What it came to today, beside its words. */
  more: string;
  /** Why it failed, where it did today: drawn red, in a sentence. */
  failed: string;
}

const plural = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

/** A pipeline's four steps, each with what it came to today; `ago` says when. */
export function stepsOf(fill: Fill, ago: (at: number) => string): Step[] {
  const { source, reads, writes } = fill.steps;
  const contract = fill.contract;
  const failed = (step: string) => {
    const one = fill.failed[step];
    return one ? `${plural(one.count, 'round')} failed today${one.why ? `: ${one.why}` : ''}` : '';
  };
  const by = saidBy(source.from);
  const topic = contract?.source.topic ?? '';
  const retain = contract?.retain;
  if (retain) {
    return [
      { n: 1, name: 'Source', words: whenWords(retain.when), more: source.last === null ? 'Not kept yet' : `Kept ${ago(source.last)} · ${source.today} today`, failed: '' },
      { n: 2, name: 'Reads', words: `${plural(reads.today, 'round')} today`, more: `Rows past ${plural(retain.days, 'day')}, ${retain.field ? `by ${retain.field}` : 'by when each was made'}`, failed: '' },
      { n: 3, name: 'Shapes', words: `Contract v${fill.version} · keeps the last ${plural(retain.days, 'day')}`, more: retain.deletes === 'forever' ? 'The rest let go for good' : 'The rest to the Trash', failed: fill.says || failed('shapes') },
      { n: 4, name: 'Writes', words: `−${writes.removed} removed`, more: `${fill.failed.writes?.count ?? 0} failed`, failed: failed('writes') },
    ];
  }
  if (keptInSync(fill)) {
    const round = fill.rounds.find((one) => one.status !== 'running');
    return [
      { n: 1, name: 'Source', words: `File ${contract?.source.path ?? ''}, kept in sync by ${contract?.sync.key ?? ''}`, more: source.last === null ? 'Not synced yet' : `Synced ${ago(source.last)} · ${source.today} today`, failed: '' },
      { n: 2, name: 'Reads', words: plural(round?.rows ?? 0, 'row'), more: `${plural(reads.refused, 'value')} left out${round?.took != null ? ` · took ${round.took} ms` : ''}`, failed: '' },
      { n: 3, name: 'Shapes', words: contract ? `Contract v${fill.version} · ${plural(contract.fields.length, 'field')}` : `Contract v${fill.version}`, more: '', failed: fill.says || failed('shapes') },
      { n: 4, name: 'Writes', words: `+${writes.added} added  ~${writes.changed} changed  −${writes.removed} removed`, more: `${fill.failed.writes?.count ?? 0} failed`, failed: failed('writes') },
    ];
  }
  if (once(fill)) {
    const round = fill.rounds[0];
    return [
      { n: 1, name: 'Source', words: `File ${contract?.source.path ?? ''}, connected once`, more: source.last === null ? '' : `Read ${ago(source.last)}`, failed: '' },
      { n: 2, name: 'Reads', words: plural(round?.rows ?? 0, 'row'), more: `${plural(reads.refused, 'value')} left out`, failed: '' },
      { n: 3, name: 'Shapes', words: contract ? `Contract v${fill.version} · ${plural(contract.fields.length, 'field')}` : `Contract v${fill.version}`, more: '', failed: fill.says },
      { n: 4, name: 'Writes', words: `+${writes.added} added`, more: '', failed: failed('writes') },
    ];
  }
  return [
    {
      n: 1,
      name: 'Source',
      words: contract ? `Event ${topic}${by ? `, said by ${by}` : ''}` : 'Its contract cannot be read',
      more: `${source.last === null ? 'Nothing heard yet' : `Last ${ago(source.last)}`} · ${source.today} today`,
      failed: '',
    },
    {
      n: 2,
      name: 'Reads',
      words: plural(reads.today, 'event'),
      more: `${plural(reads.refused, 'value')} refused${reads.none ? ` · ${reads.none} left out` : ''}`,
      failed: '',
    },
    {
      n: 3,
      name: 'Shapes',
      words: contract ? `Contract v${fill.version} · ${plural(contract.fields.length, 'field')}${contract.shape ? ` · shaped by ${contract.shape.blueprint}` : ''}` : `Contract v${fill.version}`,
      more: '',
      failed: fill.says || failed('shapes'),
    },
    {
      n: 4,
      name: 'Writes',
      words: `+${writes.added} added  ~${writes.changed} changed  −${writes.removed} removed`,
      more: `${fill.failed.writes?.count ?? 0} failed${writes.kept ? ` · ${plural(writes.kept, 'round')} kept from you` : ''}`,
      failed: failed('writes'),
    },
  ];
}

/** Whether a pipeline is a file made a table once (smart connect): where its table came from, which nothing runs again. */
export function once(fill: Fill): boolean {
  return (fill.origin === 'connect' || fill.contract?.source.kind === 'file') && (fill.contract?.sync.when ?? 'once') === 'once';
}

/** Whether a pipeline is a file kept in sync (smart connect): read again by its key each time somebody asks, Sync now. */
export function keptInSync(fill: Fill): boolean {
  return fill.contract?.source.kind === 'file' && fill.contract.sync.when !== 'once';
}

/** What a table kept in sync says of a hand edit, plainly: whose its rows are, and what becomes of a change made here. */
export function syncedWords(fill: Fill): string {
  const path = fill.contract?.source.path ?? 'its file';
  const key = fill.contract?.sync.key ?? '';
  const when = whenOf(fill.contract?.sync.when ?? '');
  const itself = when.kind === 'every' || when.kind === 'at' || when.kind === 'watch' ? ` It is synced ${whenGoesOn(fill.contract?.sync.when ?? '')}, as well as each Sync now.` : '';
  return `Kept in sync with ${path} by ${key}: its rows are the file's. Sync now makes each row what the file says, so a change made to a row here is overwritten by the next sync, and named in what that sync wrote; a row the file has not got goes to the Trash.${itself}`;
}

/** How a file kept in sync is read again: when somebody asks (Sync now), every so long, at a time of day, or as it changes. */
export type WhenKind = 'once' | 'asked' | 'every' | 'at' | 'watch';

/** A contract's `[sync] when` taken apart: its kind, how long for `every` (`1h`), and the time and zone for `at` (`02:00`, `Europe/Zagreb`, and the days before it where not every day). */
export interface When {
  kind: WhenKind;
  every: string;
  at: string;
  zone: string;
  days: string;
}

/** What a contract's `[sync] when` says, taken apart; `asked` where it is none of a file's. */
export function whenOf(said: string): When {
  const words = said.trim().split(/\s+/).filter(Boolean);
  const none: When = { kind: 'asked', every: '', at: '', zone: '', days: '' };
  switch (words[0]) {
    case 'once':
    case 'asked':
    case 'watch':
      return { ...none, kind: words[0] };
    case 'every':
      return { ...none, kind: 'every', every: words.slice(1).join('') };
    case 'at': {
      const rest = words.slice(1);
      const days = rest.length === 3 ? (rest[0] ?? '') : '';
      const [at, zone] = rest.length === 3 ? rest.slice(1) : rest;
      return { ...none, kind: 'at', at: at ?? '', zone: zone ?? '', days };
    }
    default:
      return none;
  }
}

/** A contract's `[sync] when` put together again from its parts, as the daemon reads it. */
export function whenText(when: When): string {
  switch (when.kind) {
    case 'every':
      return `every ${when.every.trim()}`;
    case 'at':
      return ['at', when.days.trim(), when.at.trim(), when.zone.trim()].filter(Boolean).join(' ');
    default:
      return when.kind;
  }
}

const SECONDS: Record<string, number> = { ms: 0.001, s: 1, m: 60, h: 3600, d: 86400 };
const DAYS: Record<string, string> = { mon: 'Mondays', tue: 'Tuesdays', wed: 'Wednesdays', thu: 'Thursdays', fri: 'Fridays', sat: 'Saturdays', sun: 'Sundays' };

/** Every so long, in words: `1h` is every hour, `1h30m` every 90 minutes, `2d` every 2 days. */
function everyWords(text: string): string {
  const parts = [...text.matchAll(/(\d+(?:\.\d+)?)\s*(ms|[a-z])[a-z]*/g)];
  const seconds = parts.reduce((all, [, amount, unit]) => all + Number(amount) * (SECONDS[unit ?? ''] ?? 0), 0);
  for (const [name, size] of [['day', 86400], ['hour', 3600], ['minute', 60]] as const) {
    if (seconds >= size && seconds % size === 0) return seconds === size ? `Every ${name}` : `Every ${seconds / size} ${name}s`;
  }
  return `Every ${text}`;
}

/** When a file kept in sync syncs, in words, as a pipeline's row and drawer say it: `Every hour`, `At 02:00`, `When the file changes`; the zone said where it is not `zone`, the one whoever reads is in. */
export function whenWords(said: string, zone = ''): string {
  const when = whenOf(said);
  switch (when.kind) {
    case 'once':
      return 'Once';
    case 'every':
      return everyWords(when.every);
    case 'at': {
      const days = when.days ? `${when.days.split(',').map((day) => DAYS[day] ?? day).join(' and ')} at` : 'At';
      return `${days} ${when.at}${when.zone && when.zone !== zone ? ` (${when.zone})` : ''}`;
    }
    case 'watch':
      return 'When the file changes';
    default:
      return 'When you press Sync now';
  }
}

/** When a file kept in sync syncs, in words as a sentence goes on: `every hour`, `at 02:00 (UTC)`, `when the file changes`. */
export function whenGoesOn(said: string, zone = ''): string {
  const words = whenWords(said, zone);
  return words.charAt(0).toLowerCase() + words.slice(1);
}

/** Whether a file kept in sync syncs by itself: on a timer, at a time of day, or as it changes. */
export function syncsByItself(fill: Fill): boolean {
  return keptInSync(fill) && ['every', 'at', 'watch'].includes(whenOf(fill.contract?.sync.when ?? '').kind);
}

/** What began a round by itself, as its pipeline's Runs says it. */
export const BEGAN: Record<string, string> = { every: 'On its timer', at: 'At its time of day', watch: 'As the file changed', asked: 'Sync now' };

/** Whether Sync now is offered: where the source is pulled from, which an event never is, nor a file connected once. */
export function syncs(fill: Fill): boolean {
  return !!fill.contract && !fill.contract.retain && fill.contract.source.kind !== 'event' && !once(fill);
}

/** Whether a pipeline keeps a table to its last days, rather than filling one (card 887). */
export function retains(fill: Fill): boolean {
  return !!fill.contract?.retain;
}

/** The retention pipelines that keep `table` of a project to its last days, as its Automations says after what feeds it. */
export function keptBy(fills: readonly Fill[], table: string): Fill[] {
  return fills.filter((one) => one.contract?.retain?.table === table);
}

/** What a retention pipeline keeps, in a few words: `Keeps its last 30 days, the rest to the Trash`. */
export function keepsWords(retain: Retain): string {
  return `Keeps its last ${plural(retain.days, 'day')}${retain.field ? ` by ${retain.field}` : ''}, the rest ${retain.deletes === 'forever' ? 'let go for good' : 'to the Trash'}`;
}

/** The round a pipeline's Diff › opens: the latest that wrote something, else the latest. */
export function diffRound(fill: Fill): Round | null {
  return fill.rounds.find((one) => one.added + one.changed + one.removed > 0) ?? fill.rounds[0] ?? null;
}

/** The pipelines that fill `table` of a project, as its Automations says first. */
export function fedBy(fills: readonly Fill[], table: string): Fill[] {
  return fills.filter((one) => one.contract?.fills === table && !one.contract.retain);
}

/** A value as a diff shows it. */
export function shown(value: unknown): string {
  if (value === null || value === undefined || value === '') return 'nothing';
  if (Array.isArray(value)) return value.length === 0 ? 'nothing' : value.map(String).join(', ');
  return typeof value === 'object' ? JSON.stringify(value) : String(value);
}

/** What a round wrote, as its Diff shows it: rows added with their fields, changed with each field's was and now, removed. */
export interface Diff {
  added: { id: string; fields: { name: string; value: string }[] }[];
  changed: { id: string; fields: { name: string; was: string; now: string }[] }[];
  removed: { id: string; trash: string | null; key?: string }[];
  refused: { field: string; why: string }[];
  none: string;
  /** Whether the pipeline keeps no history, so its counts are all there is. */
  unkept: boolean;
}

/** What a round's run said as it ended, as far as its diff goes. */
export interface Said {
  added?: number;
  changed?: number;
  removed?: number;
  none?: string;
  refused?: { field?: string; why?: string }[];
  diff?: {
    added?: { id?: string; fields?: Record<string, unknown> }[];
    changed?: { id?: string; fields?: Record<string, { was?: unknown; now?: unknown }> }[];
    removed?: { id?: string; trash?: string; key?: unknown }[];
  };
}

/** A round's diff, out of what its run said as it ended (`outputs`). */
export function diffOf(outputs: Said | null | undefined): Diff {
  const said = outputs ?? {};
  const diff = said.diff ?? {};
  return {
    added: (diff.added ?? []).map((one) => ({ id: String(one.id ?? ''), fields: Object.entries(one.fields ?? {}).map(([name, value]) => ({ name, value: shown(value) })) })),
    changed: (diff.changed ?? []).map((one) => ({
      id: String(one.id ?? ''),
      fields: Object.entries(one.fields ?? {}).map(([name, was]) => ({ name, was: shown(was?.was), now: shown(was?.now) })),
    })),
    removed: (diff.removed ?? []).map((one) => ({ id: String(one.id ?? ''), trash: typeof one.trash === 'string' ? one.trash : null, ...(one.key === undefined || one.key === null ? {} : { key: shown(one.key) }) })),
    refused: (said.refused ?? []).map((one) => ({ field: String(one.field ?? ''), why: String(one.why ?? '') })),
    none: typeof said.none === 'string' ? said.none : '',
    unkept: said.diff === undefined && !said.none && (said.added ?? 0) + (said.changed ?? 0) + (said.removed ?? 0) > 0,
  };
}

/** A round in a line, as its pipeline's Runs lists it. */
export function roundWords(round: Round): string {
  if (round.status === 'failed') return `Failed: ${round.error ?? 'it did not end well'}`;
  if (round.status === 'running') return 'Running now';
  // Begun by itself: what began it, and that it was late where the factory was stopped.
  const began = round.began && round.began !== 'asked' && BEGAN[round.began] ? `${BEGAN[round.began]}${round.late ? ', late' : ''} · ` : '';
  if (round.none) return `${began}Nothing written: ${round.none}`;
  if (round.came === 'declined' || round.came === 'expired') return round.came === 'declined' ? 'Declined: nothing written' : 'Nobody answered in time: nothing written';
  // A retention pipeline's round only removes: what it took away, and in how many windows.
  if (round.windows != null) return `${began}−${round.removed} removed${round.windows > 1 ? ` in ${round.windows} windows` : ''}`;
  const wrote = `+${round.added} added  ~${round.changed} changed  −${round.removed} removed`;
  const more = [
    round.refused ? `${plural(round.refused, 'value')} refused` : '',
    round.overwritten ? `${plural(round.overwritten, 'row')} written here overwritten` : '',
    round.kept ? `${plural(round.kept, 'row')} kept, as asked` : '',
  ].filter((one) => one !== '');
  return began + [wrote, ...more].join(' · ');
}

/** A contract to begin a new pipeline from. */
export const NEW_CONTRACT = `name = "Build times"
fills = "build-times"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"

[[fields]]
from = "title"
to = "title"
kind = "text"

[[fields]]
from = "seconds"
to = "seconds"
kind = "number"
`;

/** A contract to begin a new retention pipeline from: `table`'s last 30 days, kept each night. */
export function newRetention(table = ''): string {
  return `name = ${JSON.stringify(table ? `${table}, last 30 days` : 'Last 30 days')}

[retain]
table = ${JSON.stringify(table)}
days = 30
when = "at 03:00 UTC"
deletes = "trash"
`;
}

const at = (project: string, name: string) => `/fills/${encodeURIComponent(project)}/${encodeURIComponent(name)}`;

/** Sync now: a round of a pipeline kept in sync with a file, begun as whoever presses. */
export function syncNow(project: string, name: string): Promise<{ instance: string; run: string | null }> {
  return call('POST', `${at(project, name)}/sync`);
}

/** A pipeline connected once kept in sync from now on, each row known by the field `key`. */
export function keepInSync(project: string, name: string, key: string): Promise<unknown> {
  return call('POST', `${at(project, name)}/keep`, { key });
}

/** When a pipeline kept in sync syncs, changed: its contract's next version, with `[sync] when` saying `when`. */
export async function setWhen(project: string, name: string, when: string): Promise<unknown> {
  const one = await call<{ text?: string }>('GET', at(project, name));
  const text = (one.text ?? '').replace(/^when = .*$/m, `when = ${JSON.stringify(when)}`);
  return call('PUT', `/fills/${encodeURIComponent(project)}`, { contract: text });
}

/** A pipeline switched on, or paused. */
export function switchFill(project: string, name: string, on: boolean): Promise<unknown> {
  return call('PUT', `${at(project, name)}/on`, { on });
}

/** The field a table kept in sync is likely known by, of a contract's fields: one named as a key is, else the first. */
export function keyGuessed(fields: readonly { to: string }[]): string {
  const named = fields.find((one) => /(^|_)(id|key|email|code|number)$/.test(one.to));
  return (named ?? fields[0])?.to ?? '';
}
