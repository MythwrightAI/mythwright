// A view laid out as a chart (`views/chartlayout.tsx`): the columns it is
// drawn from, and what it draws, kept with the view by its fields' names
// (`chart` of a view, `typed::charted`) and read as a chart's choice by its
// columns' names (`charts.ts`). Plain functions with cases
// (`chartviews.test.ts`).
//
// The column along its x axis is a row's time where the table says one: a
// date, joined with the text column that says the time of day on it where
// the view names one (`time`), or when the row was made or last edited.
// Nothing is guessed from what a column is called: which text is the time
// of day is the view's to say.

import { choiceOf, guessed } from './charts.ts';
import type { Choice, Column } from './charts.ts';
import { clockOf, joined, momentSaid, wallOf } from './charttime.ts';
import { endOf, endSaid, keptNumber } from './chartzoom.ts';
import type { Held, Range } from './chartzoom.ts';
import { rowColumns } from './rowcharts.ts';
import { heading } from './table.ts';
import type { ChartSaid, Field, Row } from './table.ts';

/** How many rows a chart of a table too large to read whole reads at most, the most recent by its x axis (`useChartRows`). */
export const CHART_MOST = 2_000;

/** What every row has that is a time, and what of a row says it. */
const TIMES: Record<string, (row: Row) => number | null | undefined> = { created: (row) => row.created, edited: (row) => row.edited ?? row.updated };

/**
 * The columns a chart of these rows is drawn from: a field each, as a
 * chart of a table's rows has them (`rowColumns`), and when a row was made
 * and last edited as times. Where the chart reads its x axis's day with a
 * time of day (`time`), that column's times are the two joined, said as a
 * person says a time, and the time of day is no column of its own.
 */
export function chartColumns(fields: Field[], rows: Row[], said: ChartSaid | null | undefined, offset?: number): Column[] {
  const own = fields.filter((field) => !field.stamp);
  const columns = rowColumns(own, rows);
  const date = own.find((field) => field.name === said?.x && field.kind === 'date');
  const time = date ? own.find((field) => field.name === said?.time && field.kind === 'text') : undefined;
  const out: Column[] = [];
  for (const column of columns) {
    if (time && column.field === time.name) continue;
    if (!date || !time || column.field !== date.name) {
      out.push(column);
      continue;
    }
    const times = rows.map((row) => joined(String(row.data[date.name] ?? ''), String(row.data[time.name] ?? '')));
    const clocked = rows.some((row) => clockOf(String(row.data[time.name] ?? '')) !== null);
    out.push({ ...column, times, clocked });
  }
  for (const field of fields.filter((one) => one.stamp && TIMES[one.name])) {
    const times = rows.map((row) => {
      const at = TIMES[field.name]!(row);
      return typeof at === 'number' && at > 0 ? wallOf(at, offset) : null;
    });
    const texts = times.map((at) => (at === null ? '' : momentSaid(at, true)));
    out.push({ name: heading(field), texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'date', times, clocked: true, field: field.name });
  }
  return out;
}

/** A column's name, by the field it is. */
const nameOf = (columns: Column[], field: string | null | undefined) => (field ? (columns.find((one) => one.field === field)?.name ?? null) : null);
/** A field's name, by the column it is. */
const fieldOf = (columns: Column[], name: string | null | undefined) => (name ? (columns.find((one) => one.name === name)?.field ?? null) : null);

/**
 * The first guess of how a chart view is drawn, where it says nothing yet:
 * a time along the x axis where the table has one, points of its first
 * number up the y axis coloured by its first choice, as a build's seconds
 * are read over the days; else as any table is first drawn (`guessed`).
 */
export function chartGuess(columns: Column[]): Choice {
  const time = columns.find((one) => one.times !== undefined && one.kind === 'date' && !TIMES[one.field ?? '']) ?? columns.find((one) => one.times !== undefined);
  // A number field before text written as numbers, as the chart's settings offer them (`offerColumns`).
  const number = columns.find((one) => one.numeric && one.kind === 'number') ?? columns.find((one) => one.numeric);
  if (!time || !number) return guessed(columns);
  const colour = columns.find((one) => one.kind === 'choice');
  return { kind: 'scatter', x: time.name, series: [number.name], log: false, count: false, colour: colour?.name ?? null };
}

/** What a chart view draws, as a chart's choice by its columns' names: what it says, held to what the columns are now; the first guess where it says nothing. */
export function choiceFor(said: ChartSaid | null | undefined, columns: Column[]): Choice {
  if (!said || (!said.kind && !said.x)) return chartGuess(columns);
  const y = (said.y ?? []).map((one) => nameOf(columns, one)).filter((one): one is string => one !== null);
  const kept = { kind: said.kind ?? undefined, x: nameOf(columns, said.x) ?? undefined, series: y.length > 0 ? y : undefined, count: said.count ?? false, log: said.log ?? false, colour: nameOf(columns, said.colour) };
  const choice = choiceOf(kept, columns);
  return said.order === 'value' ? { ...choice, order: 'value' } : choice;
}

/** A chart's choice as its view keeps it, by fields' names; `time` is the text column of the time of day, where the x axis is a date. */
export function saidOf(choice: Choice, columns: Column[], time: string | null): ChartSaid {
  const x = columns.find((one) => one.name === choice.x);
  // Counted, the y axis is the rows' count: no column of the table.
  const y = choice.count ? [] : choice.series.map((name) => fieldOf(columns, name)).filter((one): one is string => one !== null);
  const said: ChartSaid = { kind: choice.kind, x: x?.field ?? null };
  if (time && x?.kind === 'date' && !TIMES[x.field ?? '']) said.time = time;
  if (y.length > 0) said.y = y;
  const colour = fieldOf(columns, choice.colour);
  if (colour && !choice.count) said.colour = colour;
  if (choice.count) said.count = true;
  if (choice.log) said.log = true;
  if (choice.order === 'value') said.order = 'value';
  return said;
}

/** The range a chart view holds its axes to, as it says it: only what it says. */
export function heldOf(said: ChartSaid | null | undefined): Pick<ChartSaid, 'y_from' | 'y_to' | 'x_from' | 'x_to'> {
  const held: Pick<ChartSaid, 'y_from' | 'y_to' | 'x_from' | 'x_to'> = {};
  for (const key of ['y_from', 'y_to', 'x_from', 'x_to'] as const) if (said?.[key] !== undefined && said[key] !== null) (held as Record<string, unknown>)[key] = said[key];
  return held;
}

/** What a chart view holds its axes to, as a chart draws it (`chartzoom.ts`): each end where it says one, a time read as its rows' are. */
export function heldFor(said: ChartSaid | null | undefined): Held {
  const end = (value: number | string | null | undefined) => endOf(value);
  const held: Held = {};
  if (said?.y_from != null || said?.y_to != null) held.y = { lo: end(said?.y_from), hi: end(said?.y_to) };
  if (said?.x_from != null || said?.x_to != null) held.x = { lo: end(said?.x_from), hi: end(said?.x_to) };
  return held;
}

/** A zoom kept as the range a chart view holds its axes to: along a time, a day and the time of day; else numbers. */
export function keptRange(range: { x?: Range; y?: Range }, time: boolean): Partial<ChartSaid> {
  const kept: Partial<ChartSaid> = {};
  if (range.y) Object.assign(kept, { y_from: keptNumber(range.y.lo), y_to: keptNumber(range.y.hi) });
  if (range.x) Object.assign(kept, time ? { x_from: endSaid(range.x.lo), x_to: endSaid(range.x.hi) } : { x_from: keptNumber(range.x.lo), x_to: keptNumber(range.x.hi) });
  return kept;
}

/** What a reader may draw a chart's x axis along, its y axis by, and colour its points by, of these fields: what the chart's settings offer. */
export function chartOffers(fields: Field[]): { x: Field[]; time: Field[]; y: Field[]; colour: Field[] } {
  const drawn = fields.filter((field) => field.kind !== 'record' && field.kind !== 'records' && (!field.stamp || TIMES[field.name]));
  return {
    x: drawn,
    time: fields.filter((field) => field.kind === 'text' && !field.stamp),
    y: fields.filter((field) => field.kind === 'number' && !field.stamp),
    colour: fields.filter((field) => ['choice', 'text', 'actor', 'flag'].includes(field.kind) && !field.stamp),
  };
}

/** The sort a chart of a table too large to read whole reads its most recent rows in: by its x axis, latest first, and its time of day after. */
export function latestFirst(said: ChartSaid | null | undefined, fields: Field[]): { field: string; down: boolean }[] {
  const x = fields.find((field) => field.name === said?.x);
  if (!x || (x.kind !== 'date' && !TIMES[x.name])) return [];
  const time = said?.time && fields.some((field) => field.name === said.time) ? [{ field: said.time, down: true }] : [];
  return [{ field: x.name, down: true }, ...time];
}


/**
 * The columns a chart's settings choose among, of the fields alone with no rows read: a number field is a column of
 * numbers whatever its rows say, so that the settings and the drawing resolve what a view draws alike (`chartGuess`
 * takes a number field before text written as numbers).
 */
export function offerColumns(fields: Field[], said: ChartSaid | null | undefined): Column[] {
  return chartColumns(fields, [], said).map((column) => (fields.find((field) => field.name === column.field)?.kind === 'number' ? { ...column, numeric: true } : column));
}

/** What a chart view draws once `change` is made to it: what it says as resolved (its first guess, where it says nothing), with the change over it. */
export function changedChart(was: ChartSaid | null | undefined, fields: Field[], change: Partial<ChartSaid>): ChartSaid {
  const columns = offerColumns(fields, was);
  const now = saidOf(choiceFor(was, columns), columns, was?.time ?? null);
  const next: ChartSaid = { ...now, ...heldOf(was), ...change };
  // A new x axis is drawn along on its own: what it was counted by, the time of day and the range of the one before go with it.
  if (change.x !== undefined && change.x !== now.x) {
    if (change.time === undefined) delete next.time;
    if (change.count === undefined) delete next.count;
    if (change.x_from === undefined) delete next.x_from;
    if (change.x_to === undefined) delete next.x_to;
  }
  // A log scale holds no axis at nothing or less.
  if (next.log && ((next.y_from ?? 1) <= 0 || (next.y_to ?? 1) <= 0)) {
    delete next.y_from;
    delete next.y_to;
  }
  // Counted, the y axis is how many rows there are, and the bars are no points to colour.
  if (next.count) {
    delete next.y;
    delete next.colour;
  }
  // Bars in the order of the axis is what saying none is.
  if (next.order === 'axis') delete next.order;
  for (const key of Object.keys(next) as (keyof ChartSaid)[]) if (next[key] === null || next[key] === false || (Array.isArray(next[key]) && next[key].length === 0)) delete next[key];
  return next;
}
