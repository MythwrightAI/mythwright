// A table's rows studied as flashcards, one at a time (the Study layout,
// `views/study.tsx`): which rows are due, in what order, what answers
// each, and what the schedule applied to the table (`std/spaced`) calls
// the fields it goes by. Holds nothing of the page, so that its tests can
// read it.
//
// A row is due where its due day is today or before, or where it says
// none: a new card. Today is the reader's, in their zone. Those with a day
// come first, the earliest first, then the new ones as the table has them,
// as `mw study` asks them.

import type { Field, Row } from './table.ts';

/** The blueprint that gives a row graded its next day. */
export const SPACED = 'std/spaced';

/** The grades, from forgotten to easy, where the schedule names none. */
export const GRADES = ['again', 'hard', 'good', 'easy'];

/** What a table is studied by: the fields the schedule goes by, its grades, and the schedule itself where one is applied. */
export interface Studied {
  due: string;
  grade: string;
  grades: string[];
  /** The instance of the schedule applied to the table, where one is. */
  instance: string | null;
}

/** What the schedule applied to `table` among `running`, where one is, calls what it goes by; the usual names where none is. */
export function studiedBy(running: { id: string; blueprint: string; params: Record<string, unknown> }[], table: string): Studied {
  const found = running.find((one) => one.blueprint.split('@')[0] === SPACED && one.params.table === table);
  const named = (name: string) => {
    const said = found?.params[name];
    return typeof said === 'string' && said.trim() !== '' ? said : name;
  };
  const said = found?.params.grades;
  const grades = Array.isArray(said) && said.length === 4 && said.every((one) => typeof one === 'string') ? (said as string[]) : GRADES;
  return { due: named('due'), grade: named('grade'), grades, instance: found?.id ?? null };
}

/** The field that answers what a row asks: the one the view names, where it is a text; else `answer`, else `body`; none where the table has neither. */
export function answerOf(fields: Field[], asked: string | null | undefined): string | null {
  const text = (name: string | null | undefined) => fields.find((field) => field.name === name && (field.kind === 'text' || field.kind === 'document'))?.name ?? null;
  return text(asked) ?? text('answer') ?? text('body');
}

/** The fields a study may be answered by: every text but the one a row is known by. */
export function answering(fields: Field[], title: string | null): Field[] {
  return fields.filter((field) => (field.kind === 'text' || field.kind === 'document') && field.name !== title);
}

/** The day a row is due, where it says one. */
function dayOf(row: Row, due: string): string | null {
  const day = row.data[due];
  return typeof day === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(day) ? day : null;
}

/** The rows due on `today`: those with a day, the earliest first, then those with none, as they were handed. */
export function dueOf(rows: Row[], due: string, today: string): Row[] {
  const dated = rows.filter((row) => (dayOf(row, due) ?? '9999') <= today);
  dated.sort((a, b) => dayOf(a, due)!.localeCompare(dayOf(b, due)!));
  return [...dated, ...rows.filter((row) => dayOf(row, due) === null)];
}

/** The first day after `today` a row is due on; none where no row is due after today. */
export function nextDue(rows: Row[], due: string, today: string): string | null {
  const later = rows.map((row) => dayOf(row, due)).filter((day): day is string => day !== null && day > today);
  return later.length === 0 ? null : later.reduce((least, one) => (one < least ? one : least));
}

/** `2026-11-30` as it is said, in the reader's own calendar: `30 Nov`, with its year where that is not `today`'s. */
export function daySaid(day: string, today: string): string {
  const [year, month, date] = day.split('-').map(Number);
  const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  const said = `${date} ${months[(month ?? 1) - 1]}`;
  return today.slice(0, 4) === String(year) ? said : `${said} ${year}`;
}

/** The grade a key gives, by its place among the four: `1` to `4`; none for any other key. */
export function gradeOfKey(key: string): number | null {
  const at = ['1', '2', '3', '4'].indexOf(key);
  return at < 0 ? null : at;
}

/** What the head of a study says: `12 due · 3 done`. */
export function counted(due: number, done: number): string {
  return `${due} due · ${done} done`;
}

/** What the schedule is applied with to a table studied so, its days counted in the reader's zone. */
export function scheduling(project: string, table: string, zone: string) {
  return { project, blueprint: SPACED, key: `spaced-${table}`, params: { project, table, zone }, wait: true };
}

/** What a study has left to ask: the rows due, less those graded since it began, the one asked first. */
export function left(due: Row[], done: Set<string>): Row[] {
  return due.filter((row) => !done.has(row.id));
}
