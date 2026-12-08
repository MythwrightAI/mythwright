// A day as the client's own date picker works with it (`views/daypick.tsx`,
// card 849): a day is `YYYY-MM-DD`, as a date field keeps it. A date field
// may keep a day with its time too (`2026-12-07T18:17:00+01:00`, card
// 1093), which is said in the reader's zone (`isMoment`, `dayWritten`). A month is drawn as six weeks from
// Monday, as the calendar view draws one; what is typed is read in the ways
// people write a day (`dayRead`). Pure functions with their cases
// (`days.test.ts`).

/** A day as a date field keeps it. */
const DAY = /^(\d{4})-(\d{2})-(\d{2})$/;

/** Whether `said` is a day that is on the calendar: `2026-02-30` is not. */
export function isDay(said: unknown): said is string {
  if (typeof said !== 'string') return false;
  const found = DAY.exec(said);
  if (!found) return false;
  const [year, month, date] = [Number(found[1]), Number(found[2]), Number(found[3])];
  return month >= 1 && month <= 12 && date >= 1 && date <= daysIn(year, month - 1);
}

/** A day with its time as a date field keeps one: seconds, a fraction and the zone where said. */
const MOMENT = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d{1,9})?)?(Z|[+-]\d{2}:\d{2})?$/;

/** Whether `said` is a day with its time, as a date field keeps one (`2026-12-07T18:17:00+01:00`). */
export function isMoment(said: unknown): said is string {
  return typeof said === 'string' && MOMENT.test(said) && isDay(said.slice(0, 10)) && !Number.isNaN(Date.parse(said));
}

/** How many days the month has (`month` from 0). */
export function daysIn(year: number, month: number): number {
  return new Date(Date.UTC(year, month + 1, 0)).getUTCDate();
}

const pad = (n: number, width = 2) => String(n).padStart(width, '0');

/** The day of a year, a month (from 0) and a date, as kept. */
export function dayOf(year: number, month: number, date: number): string {
  const at = new Date(Date.UTC(year, month, date));
  return `${pad(at.getUTCFullYear(), 4)}-${pad(at.getUTCMonth() + 1)}-${pad(at.getUTCDate())}`;
}

/** The day it is where the reader is, at `now`. */
export function todayAt(now: Date): string {
  return dayOf(now.getFullYear(), now.getMonth(), now.getDate());
}

/** A day's year, month (from 0) and date. */
export function partsOf(day: string): { year: number; month: number; date: number } {
  const [year, month, date] = day.split('-').map(Number);
  return { year: year!, month: month! - 1, date: date! };
}

/** The day `n` days after `day` (before, where `n` is less than nothing). */
export function daysAfter(day: string, n: number): string {
  const { year, month, date } = partsOf(day);
  return dayOf(year, month, date + n);
}

/** The same date `n` months after `day`, or the month's last where it has no such date: Jan 31 and a month is Feb 28. */
export function monthsAfter(day: string, n: number): string {
  const { year, month, date } = partsOf(day);
  const first = partsOf(dayOf(year, month + n, 1));
  return dayOf(first.year, first.month, Math.min(date, daysIn(first.year, first.month)));
}

/** Monday of the week `day` is in, and its Sunday. */
export function weekOf(day: string): { first: string; last: string } {
  const { year, month, date } = partsOf(day);
  const weekday = (new Date(Date.UTC(year, month, date)).getUTCDay() + 6) % 7;
  return { first: daysAfter(day, -weekday), last: daysAfter(day, 6 - weekday) };
}

/** A month as it is drawn: six weeks from the Monday on or before its first, each day and whether it is of the month. */
export function monthGrid(year: number, month: number): { day: string; inMonth: boolean }[] {
  const start = weekOf(dayOf(year, month, 1)).first;
  return Array.from({ length: 42 }, (_, at) => {
    const day = daysAfter(start, at);
    return { day, inMonth: partsOf(day).month === partsOf(dayOf(year, month, 1)).month };
  });
}

const MONTHS = ['january', 'february', 'march', 'april', 'may', 'june', 'july', 'august', 'september', 'october', 'november', 'december'];

/** The month a word names, from 0: a month's name or its first three letters, or nothing. */
function monthNamed(word: string): number | null {
  const said = word.toLowerCase().replace(/\.$/, '');
  if (said.length < 3) return null;
  const at = MONTHS.findIndex((name) => name.startsWith(said));
  return at < 0 ? null : at;
}

/**
 * The day `typed` says, as people write one, where `today` is: `2026-12-03` and `2026/12/03`; `Dec 3, 2026`, `3 Dec
 * 2026`, `December 3 2026`; `Dec 3` and `3 Dec` (this year); `today`, `tomorrow`, `yesterday`. Nothing where it says no
 * day there is (`Feb 30`), or nothing a day is written as. Numbers alone in another order (`3/12/2026`) are no day:
 * which is the month differs by the reader.
 */
export function dayRead(typed: string, today: string): string | null {
  const said = typed.trim().toLowerCase().replace(/\s+/g, ' ');
  if (said === 'today') return today;
  if (said === 'tomorrow') return daysAfter(today, 1);
  if (said === 'yesterday') return daysAfter(today, -1);
  const iso = /^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})$/.exec(said);
  if (iso) return checked(Number(iso[1]), Number(iso[2]) - 1, Number(iso[3]));
  const words = said.replace(/,/g, ' ').split(' ').filter(Boolean);
  const year = partsOf(today).year;
  if (words.length === 2 || words.length === 3) {
    const [first, second, third] = words as [string, string, string | undefined];
    const yearSaid = third === undefined ? year : /^\d{4}$/.test(third) ? Number(third) : null;
    if (yearSaid === null) return null;
    const monthFirst = monthNamed(first);
    if (monthFirst !== null && /^\d{1,2}(st|nd|rd|th)?$/.test(second)) return checked(yearSaid, monthFirst, parseInt(second, 10));
    const monthSecond = monthNamed(second);
    if (monthSecond !== null && /^\d{1,2}(st|nd|rd|th)?$/.test(first)) return checked(yearSaid, monthSecond, parseInt(first, 10));
  }
  return null;
}

function checked(year: number, month: number, date: number): string | null {
  if (month < 0 || month > 11 || date < 1 || date > daysIn(year, month)) return null;
  return dayOf(year, month, date);
}

/**
 * A day as it is read: `Dec 3, 2026` where the reader writes so; one with its time, with the time in the reader's zone:
 * `Dec 7, 2026, 6:17 PM`. What is no day is said as it is.
 */
export function dayWritten(day: string, locale?: string): string {
  if (isMoment(day)) return new Date(Date.parse(day)).toLocaleString(locale, { day: 'numeric', month: 'short', year: 'numeric', hour: 'numeric', minute: '2-digit' });
  if (!isDay(day)) return day;
  const { year, month, date } = partsOf(day);
  return new Date(Date.UTC(year, month, date)).toLocaleDateString(locale, { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
}

/** A month as its head says it: `December 2026`. */
export function monthWritten(year: number, month: number, locale?: string): string {
  return new Date(Date.UTC(year, month, 1)).toLocaleDateString(locale, { month: 'long', year: 'numeric', timeZone: 'UTC' });
}
