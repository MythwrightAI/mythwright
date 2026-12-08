// A project's table as columns a chart is drawn from (`charts.ts`): the
// rows its view shows, in the order it shows them, each field a column as
// its kind says. A number is a number; a date is its day, so that rows are
// counted by the day and in order, and placed by it where points and lines
// are drawn over time (`charttime.ts`); a choice is counted, each of its values
// a bar in the order its table declares them, even where no row chose it,
// each in the colour its option is drawn in where one is said. A list
// (a card's labels) is counted by each of its values, a row under each it
// holds (card 946).
// A field that names other records, or somebody, is counted by what each is
// called where the table says what that is (`say`, as its cells do: a card's
// kind, its assignee), and is otherwise left out: an id is nothing to plot.

import { columnOf, numberOf } from './charts.ts';
import type { Column } from './charts.ts';
import { dayAt, wallOf } from './charttime.ts';
import { isMoment } from './days.ts';
import { hueOf } from './hues.ts';
import { optionLabel, optionTitle } from './described.ts';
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

/** What a thing a field names is called: a record by its title, somebody by name (`viewfind.ts` `thingCalled`). */
export type Say = (field: string, thing: string) => string;

/** Fields that name things: counted by what each is called, where that can be said. */
const NAMING = ['record', 'records', 'actor'];

/** The columns a chart of rows is drawn from, a field each, in the order the fields are given. */
export function rowColumns(fields: Field[], rows: Row[], say?: Say): Column[] {
  const known = titleField(fields)?.name;
  return fields
    .filter((field) => say !== undefined || !NAMING.includes(field.kind) || field.kind === 'actor')
    .map((field): Column => ({ ...columnFor(field, rows, say), field: field.name, ...(field.name === known ? { title: true } : {}) }));
}

/** A cell's values, each a thing a list or a field naming things holds. */
function thingsOf(value: unknown): string[] {
  if (Array.isArray(value)) return value.filter((one) => one !== null && one !== undefined && one !== '').map(String);
  return value === null || value === undefined || value === '' ? [] : [String(value)];
}

/** One field's column. */
function columnFor(field: Field, rows: Row[], say?: Say): Column {
  const name = heading(field);
  const values = rows.map((row) => row.data[field.name]);
  if (field.kind === 'list' || field.kind === 'records') {
    const lists = values.map((value) => thingsOf(value).map((one) => (say && field.kind === 'records' ? say(field.name, one) : one)));
    return { name, texts: lists.map((one) => one.join(', ')), values: lists.map(() => null), numeric: false, unit: '', kind: 'list', lists };
  }
  if (say && NAMING.includes(field.kind)) {
    const texts = values.map((value) => thingsOf(value).map((one) => say(field.name, one)).join(', '));
    return { name, texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'choice' };
  }
  if (field.kind === 'number') {
    const numbers = values.map(valueOf);
    return { name, texts: values.map((value) => said(value)), values: numbers, numeric: numbers.some((value) => value !== null), unit: '', kind: 'number' };
  }
  const texts = values.map((value) => (field.kind === 'date' ? dayOf(value) : said(value)));
  if (field.kind === 'choice') {
    // Each option's colour, where one is said, which a chart coloured by it draws its points in (`hues.ts`).
    const hues = Object.fromEntries(field.of.map((option) => [option, hueOf(field, option)]).filter(([, hue]) => hue !== null));
    // And what each says of itself, which its line in the legend says (`described.ts`).
    const about = Object.fromEntries(field.of.map((option) => [option, optionTitle(field, option)]).filter(([, title]) => title !== undefined));
    const labels = Object.fromEntries(field.of.map((option) => [option, optionLabel(field, option)]).filter(([, label]) => label !== null));
    return { name, texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'choice', order: field.of, ...(Object.keys(hues).length > 0 ? { hues } : {}), ...(Object.keys(about).length > 0 ? { about } : {}), ...(Object.keys(labels).length > 0 ? { labels } : {}) };
  }
  if (field.kind === 'date' && values.some(isMoment)) {
    // A day with its time is placed at its time, as the reader's clock says it (card 1093), and counted by its day.
    const times = values.map((value, at) => (isMoment(value) ? wallOf(Date.parse(value)) : dayAt(texts[at]!)));
    return { name, texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'date', times, clocked: true };
  }
  if (field.kind === 'date') return { name, texts, values: texts.map(() => null), numeric: false, unit: '', kind: 'date', times: texts.map(dayAt) };
  // Words may still be numbers as people write them (`958 ms`): a text column is read as a written table's is.
  return { ...columnOf(name, texts), kind: 'text' };
}
