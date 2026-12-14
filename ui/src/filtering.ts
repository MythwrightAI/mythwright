// A view's filter, as Notion has one: conditions a row is to meet to be
// shown, all of them, each a column, what it is to be (`is`) and what it is
// given (`value`). What each kind of column offers and the days a date may
// be said by are one table the daemon reads too (`filtering.json`); what each
// condition means is here and in `windowed::window::filter`, both held to
// the cases of `filtercases.json`. The daemon filters a table it reads a
// window at a time; this filters the rows a page has in hand.
//
// A day said by a word (`today`, `past_week`) is the days it comes to in the
// reader's time zone on the day they look, so a view saved held to today
// shows today's rows tomorrow too. A condition given nothing to go by holds
// nothing back, as a filter just added does not. What a view was held to
// before it could say more (`only`) reads as conditions (`fromOnly`).

import DEFINED from './filtering.json' with { type: 'json' };
import { heading, idsOf, said } from './table.ts';
import type { Field, Row, View } from './table.ts';
import { worn } from './clock.ts';
import { REACHES, ME, reading, stampsOf, valueOf } from './stamps.ts';
import { fromOnly } from './viewfilter.ts';
import type { Condition, FilterPart } from './viewfilter.ts';
import { holds, isGroup, joinOf, partsOf } from './filtergroups.ts';

export type { Condition, FilterPart } from './viewfilter.ts';

/** A condition a kind of column has: what it is called, how it reads, what it is given. */
export interface Offered {
  is: string;
  says: string;
  takes?: string;
  offered?: boolean;
}

/** Days said by a word. */
export interface Days {
  is: string;
  says: string;
  unit: string;
  from: number;
  to: number;
  rolling?: boolean;
}

const TABLE = DEFINED as { week_starts: string; families: Record<string, string>; conditions: Record<string, Offered[]>; days: Days[] };

/** The days a date may be said by, in the order they are offered. */
export const DAYS: Days[] = TABLE.days;

/** The family of conditions a column of `kind` has, where it has one. */
export function familyOf(kind: string): string | null {
  return TABLE.families[kind] ?? null;
}

/** Every condition a column of `kind` has, those kept from before (not offered) too. */
export function conditionsOf(kind: string): Offered[] {
  const family = familyOf(kind);
  return family ? (TABLE.conditions[family] ?? []) : [];
}

/** The conditions a new filter of a column of `kind` is offered, the first what it starts with. */
export function offeredFor(kind: string): Offered[] {
  return conditionsOf(kind).filter((one) => one.offered !== false);
}

/** Whether a view can be filtered by a column of this kind. */
export function filterable(field: Pick<Field, 'kind'>): boolean {
  return offeredFor(field.kind).length > 0;
}

/** The condition `is` of a column of `kind`, as the table has it. */
export function conditionCalled(kind: string, is: string): Offered | undefined {
  return conditionsOf(kind).find((one) => one.is === is);
}

/** The kind of a column of a table with these fields: a field's, or of what every row has. */
export function kindIn(fields: Field[], name: string): string | undefined {
  return (fields.find((field) => field.name === name) ?? stampsOf(fields).find((stamp) => stamp.name === name))?.kind;
}

/** What a view is filtered by: its filter, and what it was held to before (`only`) beside it. */
export function filterOf(view: Pick<View, 'filter' | 'only'> | null | undefined, fields: Field[]): FilterPart[] {
  return [...(view?.filter ?? []), ...fromOnly(view?.only, (name) => kindIn(fields, name))];
}

/** Whoever reads: when, in which time zone, and who (as an actor, for `me`). */
export interface Reader {
  now: number;
  zone: string;
  me: string | null;
}

/** Whoever reads this page, now: in the zone their account says (`clock.ts`), as who the store knows them as. */
export function readerNow(): Reader {
  return { now: Date.now(), zone: worn.value.zone, me: reading.actor };
}

const two = (number: number) => String(number).padStart(2, '0');
const written = (date: Date) => `${String(date.getUTCFullYear()).padStart(4, '0')}-${two(date.getUTCMonth() + 1)}-${two(date.getUTCDate())}`;
const DAY = 86_400_000;

/** A day written as a date is (`2026-12-01`), as a moment of UTC at its start; NaN for anything else. */
function utcOf(day: string): number {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) return NaN;
  const [year, month, date] = day.split('-').map(Number) as [number, number, number];
  const at = Date.UTC(year, month - 1, date);
  return written(new Date(at)) === day ? at : NaN;
}

/** The parts of a moment where the zone is: year, month, day, hour, minute, second. */
function partsAt(ms: number, zone: string): number[] {
  const said = new Intl.DateTimeFormat('en-US', { timeZone: zone, hourCycle: 'h23', year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric', second: 'numeric' }).formatToParts(new Date(ms));
  const part = (type: string) => Number(said.find((one) => one.type === type)?.value ?? 0);
  return [part('year'), part('month'), part('day'), part('hour'), part('minute'), part('second')];
}

/** The day it is at `now` in the zone, written as a date is. */
export function todayIn(now: number, zone: string): string {
  const [year, month, date] = partsAt(now, zone) as [number, number, number];
  return written(new Date(Date.UTC(year, month - 1, date)));
}

/** How far the zone's clocks are ahead of UTC at a moment, in milliseconds. */
function aheadAt(ms: number, zone: string): number {
  const [year, month, date, hour, minute, second] = partsAt(ms, zone) as [number, number, number, number, number, number];
  return Date.UTC(year, month - 1, date, hour, minute, second) - Math.floor(ms / 1000) * 1000;
}

/** The moment a day begins in the zone. */
export function dayBegins(day: string, zone: string): number {
  const at = utcOf(day);
  const guess = at - aheadAt(at, zone);
  return at - aheadAt(guess, zone);
}

/** A day so many days, weeks or months after another, a month's last day where the month is shorter. */
function shifted(day: number, unit: string, by: number): number {
  if (unit === 'day') return day + by * DAY;
  if (unit === 'week') return day + by * 7 * DAY;
  const date = new Date(day);
  const month = date.getUTCMonth() + by;
  const last = new Date(Date.UTC(date.getUTCFullYear(), month + 1, 0)).getUTCDate();
  return Date.UTC(date.getUTCFullYear(), month, Math.min(date.getUTCDate(), last));
}

/** The first day of the week a day is in. */
function weekOf(day: number): number {
  const first = { sunday: 0, saturday: 6 }[TABLE.week_starts] ?? 1;
  return day - ((new Date(day).getUTCDay() - first + 7) % 7) * DAY;
}

/** The days, first and last, a day said by `said` comes to on `today`: a day as a date is written, or a word of the table. */
export function span(said: string, today: string): [string, string] | null {
  const trimmed = said.trim();
  const exact = utcOf(trimmed);
  if (!Number.isNaN(exact)) return [trimmed, trimmed];
  const days = TABLE.days.find((one) => one.is === trimmed);
  const now = utcOf(today);
  if (!days || Number.isNaN(now)) return null;
  const from = shifted(now, days.unit, days.from);
  const to = shifted(now, days.unit, days.to);
  if (days.rolling) return [written(new Date(from + DAY)), written(new Date(to))];
  if (days.unit === 'week') return [written(new Date(weekOf(from))), written(new Date(weekOf(to) + 6 * DAY))];
  if (days.unit === 'month') {
    const first = new Date(from);
    const end = new Date(to);
    return [written(new Date(Date.UTC(first.getUTCFullYear(), first.getUTCMonth(), 1))), written(new Date(Date.UTC(end.getUTCFullYear(), end.getUTCMonth() + 1, 0)))];
  }
  return [written(new Date(from)), written(new Date(to))];
}

/** The day after a day. */
const after = (day: string) => written(new Date(utcOf(day) + DAY));

/** What one column of a row is checked for, worked out for whoever reads (`windowed::window::filter::Test`). */
export type Test =
  | { any: string[]; none?: false }
  | { none: string[] }
  | { empty: boolean }
  | { contains: string; yes: boolean }
  | { is: string; yes: boolean }
  | { cmp: string; than: number }
  | { days: [string | null, string | null] }
  | { moments: [number | null, number | null] }
  | { ticked: boolean };

/** A value as a number, where it is one or words that are one. */
function numberOf(value: unknown): number | null {
  if (typeof value === 'number' && Number.isFinite(value)) return value;
  if (typeof value === 'string' && /^\s*[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?\s*$/.test(value)) return Number(value);
  return null;
}

const UNITS: [string[], number][] = [
  [['ms', 'msec', 'millis', 'millisecond', 'milliseconds'], 1],
  [['s', 'sec', 'secs', 'second', 'seconds'], 1_000],
  [['m', 'min', 'mins', 'minute', 'minutes'], 60_000],
  [['h', 'hr', 'hrs', 'hour', 'hours'], 3_600_000],
  [['d', 'day', 'days'], 86_400_000],
];

/** A length of time as people write it (`2h`, `90m`, `1d 4h`), in milliseconds, as the daemon reads one (`kernel::duration`); null for anything else. */
export function lengthOf(written: string): number | null {
  const parts = [...written.trim().matchAll(/(\d+(?:\.\d*)?|\.\d+)\s*([A-Za-z]+)\s*/gy)];
  if (parts.length === 0 || parts.map((part) => part[0]).join('').trim() !== written.trim()) return null;
  let total = 0;
  for (const [, amount, unit] of parts) {
    const scale = UNITS.find(([names]) => names.includes(unit!.toLowerCase()))?.[1];
    if (scale === undefined) return null;
    total += Number(amount) * scale;
  }
  return Math.round(total);
}

/** Letters folded as the daemon folds them: A to Z alone. */
const folded = (text: string) => text.replace(/[A-Z]+/g, (upper) => upper.toLowerCase());
const BLANKS = /^[ \t\n\r]+|[ \t\n\r]+$/g;

/** Things given as a list, or one alone, each trimmed and none empty. */
function thingsOf(value: unknown): string[] {
  const all = Array.isArray(value) ? value : value === undefined || value === null ? [] : [value];
  return all.map((one) => said(one).trim()).filter((one) => one !== '');
}

/** What `condition` of a column checks, for `reader`; null where it holds nothing back. */
export function testOf(field: Pick<Field, 'kind' | 'stamp'>, condition: Condition, reader: Reader): Test | null {
  const value = condition.value ?? null;
  const words = value === null ? '' : folded(said(value).trim());
  const mine = (all: string[]) => all.map((one) => (one === ME && reader.me ? reader.me : one));
  // A moment, as what every row has and a list's own times are (a pipeline's last run): never a day a row was given.
  const moment = field.kind === 'time';
  const days = (): [string, string] | null => (typeof value === 'string' ? span(value, todayIn(reader.now, reader.zone)) : null);
  const bounds = (from: string | null, below: string | null): Test => (moment ? { moments: [from === null ? null : dayBegins(from, reader.zone), below === null ? null : dayBegins(below, reader.zone)] } : { days: [from, below] });
  switch (condition.is) {
    case 'any': {
      const any = mine(thingsOf(value));
      return any.length > 0 ? { any } : null;
    }
    case 'none': {
      const none = mine(thingsOf(value));
      return none.length > 0 ? { none } : null;
    }
    case 'empty':
      return { empty: true };
    case 'filled':
      return { empty: false };
    case 'contains':
    case 'lacks':
      return words ? { contains: words, yes: condition.is === 'contains' } : null;
    case 'is_not':
      return words ? { is: words, yes: false } : null;
    case 'checked':
    case 'unchecked':
      return { ticked: condition.is === 'checked' };
    case 'since': {
      const reach = REACHES.find((one) => one.word === value);
      return reach ? { moments: [reader.now - reach.ms, null] } : null;
    }
  }
  if (condition.is === 'is' && familyOf(field.kind) === 'words') return words ? { is: words, yes: true } : null;
  const range = days();
  switch (condition.is) {
    case 'is':
      return range && bounds(range[0], after(range[1]));
    case 'before':
      return range && bounds(null, range[0]);
    case 'after':
      return range && bounds(after(range[1]), null);
    case 'on_or_before':
      return range && bounds(null, after(range[1]));
    case 'on_or_after':
      return range && bounds(range[0], null);
  }
  const cmp = ['eq', 'ne', 'gt', 'lt', 'ge', 'le'].includes(condition.is) ? condition.is : null;
  // A length is given as people write one, and compared as the milliseconds the column holds.
  const than = familyOf(field.kind) === 'length' ? (typeof value === 'string' ? lengthOf(value) : null) : numberOf(value);
  return cmp && than !== null ? { cmp, than } : null;
}

/** What a row holds in a column as things: each of what a column of several holds, what one of one says; none empty. */
function heldIn(field: Pick<Field, 'kind'>, value: unknown): string[] {
  const several = field.kind === 'list' || field.kind === 'records';
  const all = several ? idsOf(value).map((one) => said(one)) : [said(value)];
  return [...new Set(all.map((one) => one.trim()).filter((one) => one !== ''))];
}

/** A value as a day: the first ten letters of words written as a date is. */
function dayOf(value: unknown): string | null {
  return typeof value === 'string' && /^\d{4}-\d{2}-\d{2}/.test(value) ? value.slice(0, 10) : null;
}

/** Whether `value`, what a row holds in a column, passes `test`. */
export function passes(field: Pick<Field, 'kind'>, test: Test, value: unknown): boolean {
  if ('any' in test) return heldIn(field, value).some((thing) => test.any.includes(thing));
  if ('none' in test) return !heldIn(field, value).some((thing) => test.none.includes(thing));
  if ('empty' in test) return (heldIn(field, value).length === 0) === test.empty;
  if ('contains' in test) return folded(said(value)).includes(test.contains) === test.yes;
  if ('is' in test) return (folded(said(value)).replace(BLANKS, '') === test.is) === test.yes;
  if ('cmp' in test) {
    if (typeof value !== 'number') return test.cmp === 'ne';
    const { cmp, than } = test;
    return cmp === 'eq' ? value === than : cmp === 'ne' ? value !== than : cmp === 'gt' ? value > than : cmp === 'lt' ? value < than : cmp === 'ge' ? value >= than : value <= than;
  }
  if ('days' in test) {
    const day = dayOf(value);
    const [from, below] = test.days;
    return day !== null && (from === null || day >= from) && (below === null || day < below);
  }
  if ('moments' in test) {
    const [from, below] = test.moments;
    return typeof value === 'number' && Number.isInteger(value) && (from === null || value >= from) && (below === null || value < below);
  }
  return (value === true) === test.ticked;
}

/** The rows that meet every part of the filter, a group as it is joined (`filtergroups.ts`), worked out for `reader`; a
 * condition of a column the table has not, or given nothing to go by, is left out. */
export function filtered(rows: Row[], parts: FilterPart[], fields: Field[], reader: Reader): Row[] {
  if (parts.length === 0) return rows;
  const all = [...fields, ...stampsOf(fields)];
  const tests = new Map<Condition, { field: Field; test: Test } | null>();
  const testFor = (condition: Condition) => {
    if (!tests.has(condition)) {
      const field = all.find((one) => one.name === condition.field);
      const test = field ? testOf(field, condition, reader) : null;
      tests.set(condition, field && test ? { field, test } : null);
    }
    return tests.get(condition) ?? null;
  };
  return rows.filter((row) =>
    holds(parts, (condition) => {
      const one = testFor(condition);
      return one ? passes(one.field, one.test, valueOf(row, one.field)) : null;
    }),
  );
}

/** Whether a condition holds anything back as it is: one given nothing to go by does not. */
export function holdsBack(field: Pick<Field, 'kind' | 'stamp'>, condition: Condition, reader: Reader): boolean {
  return testOf(field, condition, reader) !== null;
}

/** A day a filter is given, as it is read: a word of the table as the table says it (`Today`), a day as `1 Dec 2026`. */
export function daySaid(day: string): string {
  const word = DAYS.find((one) => one.is === day);
  if (word) return word.says;
  const at = utcOf(day);
  return Number.isNaN(at) ? day : new Date(at).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
}

/** What a condition is given, in words, as its chip says it after the condition: nothing where it is given nothing it goes by. */
export function valueSaid(kind: string, condition: Condition, say: (thing: string) => string): string {
  const takes = conditionCalled(kind, condition.is)?.takes;
  const value = condition.value;
  if (!takes || value === undefined || value === null) return '';
  if (takes === 'things') return thingsOf(value).map(say).join(', ');
  if (takes === 'day') return typeof value === 'string' ? daySaid(value) : '';
  if (takes === 'reach') return REACHES.find((one) => one.word === value)?.says.replace(/^in the last /, '') ?? '';
  return said(value).trim();
}

/** A condition in words, as its chip says it: `is before Today`, `contains door`, or of things only the things (`ui, ops`). */
export function conditionSaid(kind: string, condition: Condition, say: (thing: string) => string): string {
  const offered = conditionCalled(kind, condition.is);
  const value = valueSaid(kind, condition, say);
  if (condition.is === 'any' && value) return value;
  return [offered?.says ?? condition.is, value].filter((one) => one !== '').join(' ');
}

/** The condition a new filter of a column starts with: the first its kind is offered, given nothing yet. */
export function begun(field: Pick<Field, 'name' | 'kind'>): Condition {
  return { field: field.name, is: offeredFor(field.kind)[0]?.is ?? 'any' };
}

/** The same condition as another of its column: what it is given kept where the other takes the same, else nothing. */
export function becomes(kind: string, condition: Condition, is: string): Condition {
  const was = conditionCalled(kind, condition.is)?.takes;
  const now = conditionCalled(kind, is)?.takes;
  return was && was === now && condition.value !== undefined ? { field: condition.field, is, value: condition.value } : { field: condition.field, is };
}

/** A part of a view's filter in words: a condition as its chip says it after its column's name, a group as `any of
 * (Status: failed; Points: is greater than 6)`. */
export function partSaid(fields: Field[], part: FilterPart, say: (field: string, thing: string) => string): string {
  if (isGroup(part)) return `${joinOf(part) === 'any' ? 'any' : 'all'} of (${partsOf(part).map((one) => partSaid(fields, one, say)).join('; ')})`;
  const field = fields.find((one) => one.name === part.field);
  return `${heading(field ?? { name: part.field })}: ${conditionSaid(field?.kind ?? 'text', part, (thing) => say(part.field, thing))}`;
}
