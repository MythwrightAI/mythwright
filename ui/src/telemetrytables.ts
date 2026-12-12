// What a table filled from telemetry keeps, as its gear's Telemetry part and New table from telemetry say and change it
// (card 1206, `docs/design/telemetry-tables.md` §2.2): which signal its pipeline's contract hears, which services and
// which other items its `[source] where` keeps (conditions joined by and or by or, in groups: `filtergroups.ts`), the lowest log level it keeps, its columns (each a field of an item, an
// attribute among them) and which of them it keeps masked or hashed, and how many days it keeps a row. Plain values: a
// contract (as `/api/fills/<project>/<name>` says it) changed into the next one, which the gear sends whole; their cases
// are in `telemetrytables.test.ts`.

import type { Contract } from './fills.ts';
import { isGroup, leavesOf, listOf, topOf } from './filtergroups.ts';
import type { Clause, Join } from './filtergroups.ts';

/** One condition of a contract's `[source] where`: a field and one word. */
export interface Condition {
  field: string;
  is?: string | number | boolean;
  in?: (string | number | boolean)[];
  not?: string | number | boolean | (string | number | boolean)[];
  starts?: string;
  at_least?: string | number;
  at_most?: string | number;
}

/** One part of a `[source] where`: a condition, or a group of them (`{ any: [...] }`, `{ all: [...] }`). */
export type Part = Clause<Condition>;

/** A contract as the gear reads and writes it: a pipeline's, with what telemetry adds to it. */
export interface TelemetryContract extends Contract {
  source: Contract['source'] & { items?: string; where?: Part[] };
  keep?: { days: number; trash_days?: number };
}

/** The signals a table may fill from, each as its topic says it and as a person reads it. */
export const TELEMETRY_SIGNALS = [
  { signal: 'spans', called: 'Spans' },
  { signal: 'metrics', called: 'Metrics' },
  { signal: 'logs', called: 'Logs' },
] as const;
export type Signal = (typeof TELEMETRY_SIGNALS)[number]['signal'];

/** What an item of each signal says (`received::items`), each with the kind a column of it is, the first its title. */
export const ITEM_FIELDS: Record<Signal, { from: string; kind: string; change?: string }[]> = {
  spans: [
    { from: 'name', kind: 'text' },
    { from: 'id', kind: 'text' },
    { from: 'service', kind: 'text' },
    { from: 'instance', kind: 'text' },
    { from: 'route', kind: 'text' },
    { from: 'kind', kind: 'text' },
    { from: 'status', kind: 'text' },
    { from: 'ms', kind: 'number' },
    { from: 'start', kind: 'date', change: 'moment-from-ms' },
    { from: 'error', kind: 'text' },
    { from: 'trace', kind: 'text' },
    { from: 'span', kind: 'text' },
    { from: 'parent', kind: 'text' },
  ],
  metrics: [
    { from: 'name', kind: 'text' },
    { from: 'id', kind: 'text' },
    { from: 'service', kind: 'text' },
    { from: 'instance', kind: 'text' },
    { from: 'kind', kind: 'text' },
    { from: 'unit', kind: 'text' },
    { from: 'value', kind: 'number' },
    { from: 'count', kind: 'number' },
    { from: 'sum', kind: 'number' },
    { from: 'time', kind: 'date', change: 'moment-from-ms' },
    { from: 'stream', kind: 'text' },
    { from: 'attrs', kind: 'text' },
  ],
  logs: [
    { from: 'body', kind: 'text' },
    { from: 'id', kind: 'text' },
    { from: 'severity', kind: 'text' },
    { from: 'service', kind: 'text' },
    { from: 'instance', kind: 'text' },
    { from: 'time', kind: 'date', change: 'moment-from-ms' },
    { from: 'trace', kind: 'text' },
    { from: 'span', kind: 'text' },
  ],
};

/** Where an item keeps its attributes, a key each, after the project's redaction (T4). */
export const ATTRIBUTES = 'attributes';

/** The log levels, the least severe first, as a condition says them. */
export const LOG_LEVELS = ['trace', 'debug', 'info', 'warn', 'error', 'fatal'] as const;

/** The words a filter offers, each as it is read; at least and at most compare a number, or a log level (card 1219). */
export const WORDS: { word: 'is' | 'not' | 'starts' | 'in' | 'at_least' | 'at_most'; says: string }[] = [
  { word: 'is', says: 'is' },
  { word: 'not', says: 'is not' },
  { word: 'starts', says: 'starts with' },
  { word: 'in', says: 'is one of' },
  { word: 'at_least', says: 'is at least' },
  { word: 'at_most', says: 'is at most' },
];

/** What the value box of a filter shows before anything is typed, for `word`. */
export const valueHint = (word: string): string => (word === 'in' ? 'a, b' : word === 'at_least' || word === 'at_most' ? '20' : 'error');

/** The signal a contract hears, where it is one of a project's telemetry topics (`otel.<signal>.<project>`). */
export function signalOf(contract: Pick<Contract, 'source'> | null | undefined): Signal | null {
  const parts = (contract?.source.topic ?? '').split('.');
  if (parts[0] !== 'otel' || parts.length < 3) return null;
  return TELEMETRY_SIGNALS.some((one) => one.signal === parts[1]) ? (parts[1] as Signal) : null;
}

/** A value of a condition as words. */
const words = (value: unknown): string => (Array.isArray(value) ? value.map(String).join(', ') : String(value));

/** A condition as a person reads it: `status is error`, `route starts with /checkout`, `service is one of a, b`. */
export function conditionSaid(condition: Condition): string {
  if (condition.is !== undefined) return `${condition.field} is ${words(condition.is)}`;
  if (condition.in !== undefined) return `${condition.field} is one of ${words(condition.in)}`;
  if (condition.not !== undefined) return `${condition.field} is not ${words(condition.not)}`;
  if (condition.starts !== undefined) return `${condition.field} starts with ${condition.starts}`;
  if (condition.at_least !== undefined) return `${condition.field} is at least ${words(condition.at_least)}`;
  if (condition.at_most !== undefined) return `${condition.field} is at most ${words(condition.at_most)}`;
  return condition.field;
}

// Which services and which level are conditions every item is held to, never ones inside a group.
const isServices = (one: Part): one is Condition => !isGroup(one) && one.field === 'service' && one.in !== undefined;
const isLevel = (one: Part): one is Condition => !isGroup(one) && one.field === 'severity' && one.at_least !== undefined;

/** The services a contract keeps, or none where it keeps every one. */
export function servicesOf(contract: TelemetryContract): string[] {
  return (contract.source.where ?? []).filter(isServices).flatMap((one) => (one.in ?? []).map(String));
}

/** The least severe log a logs table keeps, where it says one. */
export function levelOfTable(contract: TelemetryContract): string | null {
  const one = (contract.source.where ?? []).find(isLevel);
  return one ? String(one.at_least).toLowerCase() : null;
}

/** What its Keeps only builder shows: the parts other than which services and which level, and how they are joined (a
 * list of one group any of is that group's parts, any of them; else every part). */
export function keptOf(contract: TelemetryContract): { join: Join; parts: Part[] } {
  return topOf((contract.source.where ?? []).filter((one) => !isServices(one) && !isLevel(one)));
}

/** The contract keeping, beside its services and its level, what the builder's lines say, joined as `join`. */
export function withKept(contract: TelemetryContract, join: Join, parts: Part[]): TelemetryContract {
  const where = contract.source.where ?? [];
  return withWhere(contract, [...where.filter(isServices), ...listOf(join, parts), ...where.filter(isLevel)]);
}

/** A part as a person reads it: a condition as `conditionSaid` says it, a group as `any of (status is error; ms is at least 2000)`. */
export function partSaid(part: Part): string {
  if (!isGroup(part)) return conditionSaid(part);
  const parts = 'any' in part ? part.any : part.all;
  return `${'any' in part ? 'any' : 'all'} of (${parts.map(partSaid).join('; ')})`;
}

/** A rule the builder holds that is not yet one: a field and no word (`conditionOf` refused what was typed). */
export function unfinished(parts: Part[]): boolean {
  return leavesOf(parts).some((one) => WORDS.every(({ word }) => one[word] === undefined));
}

/** A condition as the filter's three boxes show it again: its field, its word, and what it is given as typed. */
export function boxesOf(condition: Condition): { field: string; word: string; value: string } {
  const word = WORDS.find((one) => condition[one.word] !== undefined)?.word ?? 'is';
  const value = condition[word];
  return { field: condition.field, word, value: value === undefined ? '' : words(value) };
}

function withWhere(contract: TelemetryContract, where: Part[]): TelemetryContract {
  const { where: _, ...rest } = contract.source;
  return { ...contract, source: where.length ? { ...rest, where } : rest };
}

/** The contract keeping only `services` (every one where none). */
export function withServices(contract: TelemetryContract, services: string[]): TelemetryContract {
  const rest = (contract.source.where ?? []).filter((one) => !isServices(one));
  const kept = [...new Set(services.map((one) => one.trim()).filter((one) => one !== ''))];
  return withWhere(contract, kept.length ? [{ field: 'service', in: kept }, ...rest] : rest);
}

/** The contract keeping logs at `level` and above (every log the project keeps where none). */
export function withLevel(contract: TelemetryContract, level: string | null): TelemetryContract {
  const rest = (contract.source.where ?? []).filter((one) => !isLevel(one));
  return withWhere(contract, level ? [...rest, { field: 'severity', at_least: level }] : rest);
}

const LEVELS_SAID = `${LOG_LEVELS.slice(0, -1).join(', ')} or ${LOG_LEVELS.at(-1)}`;

/** What `at_least` or `at_most` of the field `named` is given: a number, or a log level; why not, where it is neither or not
 * what the field is (a number field of `signal` takes a number, a log's severity a level). */
function boundOf(named: string, value: string, signal: Signal | null): string | number | { wrong: string } {
  const kind = signal ? ITEM_FIELDS[signal].find((one) => one.from === named)?.kind : undefined;
  const said = value.trim();
  const number = said === '' ? NaN : Number(said);
  const level = LOG_LEVELS.find((one) => one === said.toLowerCase());
  if (kind === 'number') return Number.isFinite(number) ? number : { wrong: `${named} is a number: say one, as 20.` };
  if (named === 'severity') return level ?? { wrong: `severity is a log level: ${LEVELS_SAID}.` };
  if (Number.isFinite(number)) return number;
  return level ?? { wrong: `Say a number, or a log level: ${LEVELS_SAID}.` };
}

/** A condition as the filter's three boxes say it, of an item of `signal` where it is known; why not, where it cannot be one. */
export function conditionOf(field: string, word: string, value: string, signal: Signal | null = null): Condition | { wrong: string } {
  const named = field.trim();
  if (named === '') return { wrong: 'Say which field: name, status, route, or an attribute.' };
  if (value.trim() === '' && word !== 'starts') return { wrong: 'Say what it is.' };
  if (word === 'at_least' || word === 'at_most') {
    const bound = boundOf(named, value, signal);
    if (typeof bound === 'object') return bound;
    return word === 'at_least' ? { field: named, at_least: bound } : { field: named, at_most: bound };
  }
  if (word === 'in') {
    const many = value.split(',').map((one) => one.trim()).filter((one) => one !== '');
    return many.length ? { field: named, in: many } : { wrong: 'Say what it may be, a comma between each.' };
  }
  if (word === 'not') return { field: named, not: value.trim() };
  if (word === 'starts') return { field: named, starts: value };
  return { field: named, is: value.trim() };
}


/** The contract keeping a row `days` days (and a day in the Trash after, as the three that ship). */
export function withKeep(contract: TelemetryContract, days: number): TelemetryContract {
  return { ...contract, keep: { days, trash_days: contract.keep?.trash_days ?? 1 } };
}

/** Whether `days` may be how long a row is kept: a whole number of days, 1 to ten years. */
export function keepRefused(days: string): string | null {
  const n = Number(days.trim());
  return Number.isInteger(n) && n >= 1 && n <= 3650 ? null : 'A whole number of days, from 1 to 3650.';
}

/** The name a column of an attribute is given: its key in lowercase letters, digits and `_` (`customer.tier` → `customer_tier`). */
export function columnOf(key: string): string {
  const named = key
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '');
  return /^[a-z]/.test(named) ? named : `a_${named}`;
}

/** The contract with the column `to`, read from `from`, as a text unless it says. Refused where the table has a column of that name. */
export function withColumn(contract: TelemetryContract, from: string, to: string, kind = 'text', change?: string): TelemetryContract | { wrong: string } {
  if (contract.fields.some((one) => one.to === to)) return { wrong: `${contract.name} has a column ${to} already.` };
  return { ...contract, fields: [...contract.fields, change ? { from, to, kind, change } : { from, to, kind }] };
}

/** The contract without the column `to`: no longer written; the table keeps what was written. */
export function withoutColumn(contract: TelemetryContract, to: string): TelemetryContract {
  return { ...contract, fields: contract.fields.filter((one) => one.to !== to) };
}

/** How a column is masked in this table (T6): `mask`, `hash`, or not. */
export type Masking = 'mask' | 'hash' | '';

/** The masking of the column `to`. */
export function maskingOf(contract: TelemetryContract, to: string): Masking {
  const change = contract.fields.find((one) => one.to === to)?.change;
  return change === 'mask' || change === 'hash' ? change : '';
}

/** The contract keeping the column `to` masked, hashed, or as it comes; a column changed otherwise (a date) is left so. */
export function withMasking(contract: TelemetryContract, to: string, masking: Masking): TelemetryContract {
  return {
    ...contract,
    fields: contract.fields.map((one) => {
      if (one.to !== to || (one.change && one.change !== 'mask' && one.change !== 'hash')) return one;
      const { change: _, ...rest } = one;
      return masking ? { ...rest, kind: 'text', change: masking } : rest;
    }),
  };
}

/** What New table from telemetry asks: a name, a signal, which items, which columns and how long rows are kept. */
export interface Asked {
  name: string;
  signal: Signal;
  project: string;
  services: string[];
  /** Which other items it keeps: the builder's lines, and how they are joined. */
  kept: { join: Join; parts: Part[] };
  /** The item's fields kept as columns, by `from`; every one where none is said. */
  columns: string[];
  days: number;
  level?: string | null;
}

/** The contract New table from telemetry sets: its table called by its name, each item known by its `id`. */
export function madeContract(asked: Asked, fills: string): TelemetryContract {
  const offered = ITEM_FIELDS[asked.signal];
  const chosen = asked.columns.length ? offered.filter((one) => asked.columns.includes(one.from) || one.from === 'id') : offered;
  let contract: TelemetryContract = {
    name: asked.name.trim(),
    fills,
    source: { kind: 'event', topic: `otel.${asked.signal}.${asked.project}`, items: 'items' },
    sync: { when: 'each', key: 'id', history: false, approve: 'shape', deletes: 'trash' },
    fields: chosen.map((one) => (one.change ? { from: one.from, to: one.from, kind: one.kind, change: one.change } : { from: one.from, to: one.from, kind: one.kind })),
    keep: { days: asked.days, trash_days: 1 },
  };
  contract = withServices(contract, asked.services);
  contract = withKept(contract, asked.kept.join, asked.kept.parts);
  if (asked.signal === 'logs' && asked.level) contract = withLevel(contract, asked.level);
  return contract;
}

/** How many rounds a table on a signal runs a day at most: one an event, at the signal's events a minute. */
export function roundsADay(eventsPerMinute: number): number {
  return eventsPerMinute * 60 * 24;
}

/** The tables a project fills from `signal`, and whether one more may be made: at most `most` a signal. */
export function roomFor(tables: { signal: string }[], signal: string, most: number): { count: number; room: boolean } {
  const count = tables.filter((one) => one.signal === signal).length;
  return { count, room: count < most };
}
