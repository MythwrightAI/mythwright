// Time along a chart's x axis (`charts.ts`): a row's time read from what
// it says (a day, `2026-11-23`; a day and the time of day written beside
// it in a column of its own, `6:00:00 PM CET`; when it was made), and a
// scale of it ruled at what a person reads: minutes, hours, days, weeks,
// months or years, as the span asks (seconds too, card 1183). Plain functions with cases
// (`charttime.test.ts`).
//
// A time is kept as milliseconds of the wall clock it was written on,
// counted as if that clock were UTC: a day and a time of day written
// in a table are read as written, the zone said after them (`CET`) left
// as words, so that a point stands at the hour its cell says and the axis
// is ruled in the hours the table is written in. A time the daemon keeps
// as an instant (when a row was made) is brought to the reader's clock
// first (`wallOf`).

import type { Scale } from './charts.ts';

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
export const DAY = 24 * HOUR;

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** A day written `2026-11-23` (anything after it, as a time stamp has, is not read here) as the time it begins. */
export function dayAt(text: string): number | null {
  const found = /^(\d{4})-(\d{2})-(\d{2})/.exec(text.trim());
  if (!found) return null;
  const [year, month, day] = [Number(found[1]), Number(found[2]), Number(found[3])];
  if (month < 1 || month > 12 || day < 1 || day > 31) return null;
  return Date.UTC(year, month - 1, day);
}

/**
 * A time of day as people write one, as how long after midnight it is:
 * `18:05`, `18:05:12`, `6:05 PM`, `6:00:00 PM CET`, `6 pm`, `T18:05:12.5Z`.
 * What follows it (a zone) is not read. Nothing for what is no time of day.
 */
export function clockOf(text: string): number | null {
  const found = /^\s*T?(\d{1,2})(?::(\d{2})(?::(\d{2})(?:[.,](\d{1,3}))?)?)?(?:\s*([ap])\.?\s?m\b\.?)?(?![\d:])/i.exec(text);
  if (!found) return null;
  const meridiem = found[5]?.toLowerCase();
  // An hour alone is a time only with its half of the day said: `6` is a number, `6 pm` a time.
  if (found[2] === undefined && !meridiem) return null;
  let hour = Number(found[1]);
  const minute = Number(found[2] ?? 0);
  const second = Number(found[3] ?? 0);
  const milli = Number((found[4] ?? '').padEnd(3, '0') || 0);
  if (minute > 59 || second > 60) return null;
  if (meridiem) {
    if (hour < 1 || hour > 12) return null;
    hour = (hour % 12) + (meridiem === 'p' ? 12 : 0);
  } else if (hour > 23) return null;
  return hour * HOUR + minute * MINUTE + second * 1000 + milli;
}

/** A day and the time of day written beside it as one time; the day's start where the time says none, nothing where the day says none. */
export function joined(day: string, clock: string): number | null {
  const start = dayAt(day);
  if (start === null) return null;
  return start + (clockOf(clock) ?? 0);
}

/** An instant (when a row was made) as the wall clock `offset` minutes ahead of UTC says it, counted as UTC; the reader's own where none is given. */
export function wallOf(instant: number, offset: number = -new Date(instant).getTimezoneOffset()): number {
  return instant + offset * MINUTE;
}

/** A step a time scale is ruled at: how long it is, or for months and years how many of them. */
export interface Step {
  unit: 'second' | 'minute' | 'hour' | 'day' | 'week' | 'month' | 'year';
  every: number;
}

/** The steps there are, shortest first. */
const STEPS: Step[] = [
  // Seconds, for what is sent over less than a few minutes (card 1183: telemetry's half a minute had no ruling at all).
  { unit: 'second', every: 1 },
  { unit: 'second', every: 5 },
  { unit: 'second', every: 15 },
  { unit: 'second', every: 30 },
  { unit: 'minute', every: 1 },
  { unit: 'minute', every: 5 },
  { unit: 'minute', every: 15 },
  { unit: 'minute', every: 30 },
  { unit: 'hour', every: 1 },
  { unit: 'hour', every: 3 },
  { unit: 'hour', every: 6 },
  { unit: 'hour', every: 12 },
  { unit: 'day', every: 1 },
  { unit: 'day', every: 2 },
  { unit: 'week', every: 1 },
  { unit: 'week', every: 2 },
  { unit: 'month', every: 1 },
  { unit: 'month', every: 3 },
  { unit: 'month', every: 6 },
  { unit: 'year', every: 1 },
];

/** How long a step is, about: a month thirty days, a year 365. */
function lengthOf(step: Step): number {
  const of = { second: SECOND, minute: MINUTE, hour: HOUR, day: DAY, week: 7 * DAY, month: 30 * DAY, year: 365 * DAY }[step.unit];
  return of * step.every;
}

/** The first Monday of time as it is counted (1970-01-05), from which weeks are ruled. */
const MONDAY = 4 * DAY;

/** The ticks of a step from `min` to `max`: each at a whole one of it (the hour, midnight, a Monday, the first of a month, of a year). */
function ticksOf(min: number, max: number, step: Step): number[] {
  const ticks: number[] = [];
  if (step.unit === 'month' || step.unit === 'year') {
    const months = step.unit === 'year' ? 12 * step.every : step.every;
    const from = new Date(min);
    let month = from.getUTCFullYear() * 12 + from.getUTCMonth();
    month = Math.ceil(month / months) * months;
    for (;;) {
      const at = Date.UTC(Math.floor(month / 12), month % 12, 1);
      if (at > max) break;
      if (at >= min) ticks.push(at);
      month += months;
    }
    return ticks;
  }
  const size = lengthOf(step);
  const base = step.unit === 'week' ? MONDAY : 0;
  for (let at = Math.ceil((min - base) / size) * size + base; at <= max; at += size) ticks.push(at);
  return ticks;
}

/** A time scale: its start and end, where it is ruled, what each ruling says, and the step it is ruled at. */
export interface TimeScale extends Scale {
  said: string[];
  step: Step;
}

/**
 * A scale of time from `lo` to `hi`, ruled at about `count` places (at most
 * so many) by the shortest step that keeps to that: a little room either
 * side, so that the first and the last point are not on its edge, and a
 * day's room round one time alone. Held to a range (`chartzoom.ts`), it is
 * from `lo` to `hi` exactly (`room` false).
 */
export function timeScale(lo: number, hi: number, count = 5, room = true): TimeScale {
  let [min, max] = lo === hi ? [lo - DAY / 2, hi + DAY / 2] : [lo, hi];
  const extra = room ? (max - min) * 0.03 : 0;
  min -= extra;
  max += extra;
  const most = Math.max(2, count);
  const step = STEPS.find((one) => (max - min) / lengthOf(one) <= most) ?? STEPS[STEPS.length - 1]!;
  let ticks = ticksOf(min, max, step);
  // Years far apart are ruled every so many years.
  if (step.unit === 'year' && ticks.length > most) {
    const every = Math.ceil(ticks.length / most);
    ticks = ticks.filter((tick) => new Date(tick).getUTCFullYear() % every === 0);
  }
  return { min, max, ticks, log: false, step, said: ticks.map((tick) => tickTime(tick, step)) };
}

/** An hour as the tables here write one: `6 PM`, `6:30 PM`, `12 AM` at midnight, and `6:05:30 PM` where it has seconds. */
function hourSaid(at: Date, minutes: boolean): string {
  const hour = at.getUTCHours();
  const twelve = hour % 12 === 0 ? 12 : hour % 12;
  const minute = at.getUTCMinutes();
  const second = at.getUTCSeconds();
  const seconds = second !== 0 ? `:${String(second).padStart(2, '0')}` : '';
  return `${twelve}${minutes || minute !== 0 || seconds ? `:${String(minute).padStart(2, '0')}` : ''}${seconds} ${hour < 12 ? 'AM' : 'PM'}`;
}

/** A day as a ruling says it: `Nov 23`. */
function daySaid(at: Date): string {
  return `${MONTHS[at.getUTCMonth()]} ${at.getUTCDate()}`;
}

/**
 * A ruling of a time scale as a person reads it at its step: the hour
 * (`6 PM`, `6:30 PM`) where the step is shorter than a day, and the day at
 * midnight (`Nov 23`); the day for days and weeks; the month (`Nov`), and
 * the year at January (`2027`); the year.
 */
export function tickTime(tick: number, step: Step): string {
  const at = new Date(tick);
  if (step.unit === 'year') return String(at.getUTCFullYear());
  if (step.unit === 'month') return at.getUTCMonth() === 0 ? String(at.getUTCFullYear()) : MONTHS[at.getUTCMonth()]!;
  if (step.unit === 'day' || step.unit === 'week') return daySaid(at);
  if (at.getUTCHours() === 0 && at.getUTCMinutes() === 0 && at.getUTCSeconds() === 0) return daySaid(at);
  return hourSaid(at, step.unit === 'minute' || step.unit === 'second');
}

/** A time as a point's row says it on pointing at it: `Nov 23, 2026`, and `6:05 PM` after it where it has a time of day. */
export function momentSaid(time: number, clocked: boolean): string {
  const at = new Date(time);
  const day = `${daySaid(at)}, ${at.getUTCFullYear()}`;
  return clocked ? `${day}, ${hourSaid(at, true)}` : day;
}
