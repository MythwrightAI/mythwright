// A project's table as columns a chart is drawn from (`charts.ts`): the
// rows its view shows, in the order it shows them, each field a column as
// its kind says. A number is a number; a date is its day, so that rows are
// counted by the day and in order, and placed by it where points and lines
// are drawn over time (`charttime.ts`); a choice is counted, each of its values
// a bar in the order its table declares them, even where no row chose it,
// each in the colour its option is drawn in where one is said.
// A field that names other records is left out: an id is nothing to plot.

import { columnOf, numberOf } from './charts.ts';
import type { Column } from './charts.ts';
import { dayAt } from './charttime.ts';
import { hueOf } from './hues.ts';
import { heading, said, titleField } from './table.ts';
import type { Field, Row } from './table.ts';

/** What a date field's value is drawn by: its day, where it says one. */
function dayOf(value: unknown): string {
  const text = said(value);
  return /^\d{4}-\d{2}-\d{2}/.test(text) ? text.slice(0, 10) : text;
}

/** A field's value as a number, where it is one. */
function valueOf(value: unknown): number | null {
  if (typeof value === 'number') return Number.isFinite(value) ? value : null;
  if (typeof value === 'string' && value.trim()) return numberOf(value)?.value ?? null;
  return null;
}

/** The columns a chart of rows is drawn from, a field each, in the order the fields are given. */
export function rowColumns(fields: Field[], rows: Row[]): Column[] {
  const known = titleField(fields)?.name;
  return fields
    .filter((field) => field.kind !== 'record' && field.kind !== 'records')
    .map((field): Column => ({ ...columnFor(field, rows), field: field.name, ...(field.name === known ? { title: true } : {}) }));
}

/** One field's column. */
function columnFor(field: Field, rows: Row[]): Column {
  const name = heading(field);
  const values = rows.map((row) => row.data[field.name]);
  if (field.kind === 'number') {
    const numbers = values.map(valueOf);
    return { name, texts: values.map((value) => said(value)), values: numbers, numeric: numbers.some((value) => value !== null), unit: '', kind: 'number' };
  }
  const texts = values.map((value) => (field.kind === 'date' ? dayOf(value) : said(value)));
  if (field.kind === 'choice') {
    // Each option's colour, where one is said, which a chart coloured by it draws its points in (`hues.ts`).
    const hues = Object.fromEntries(field.of.map((option) => [option, hueOf(field, option)]).filter(([, hue]) => hue !== null));
    return { name, texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'choice', order: field.of, ...(Object.keys(hues).length > 0 ? { hues } : {}) };
  }
  if (field.kind === 'date') return { name, texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'date', times: texts.map(dayAt) };
  // Words may still be numbers as people write them (`958 ms`): a text column is read as a written table's is.
  return { ...columnOf(name, texts), kind: 'text' };
}
