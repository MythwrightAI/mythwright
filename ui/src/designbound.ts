// What a site draws from a project's tables, as the daemon has it
// (`design::bound`), case for case (`designsitecases.json`): a node's
// `repeat` and a page's `data` (a `table`, a `filter`, a `sort` and a
// `limit`, and a page's `by`), checked; `{{field}}` filled from a record;
// and which records are drawn.

import type { Json } from './designvalues.ts';
import { isMapping, isName, kindOf, listed, shown, sortedKeys } from './designvalues.ts';

export const SAID = ['table', 'filter', 'sort', 'limit', 'by'];
export const MOST = 1000;

export interface Data {
  table: string;
  filter: Record<string, Json>;
  sort: [string, boolean] | null;
  limit: number | null;
  by: string | null;
}

export type Record_ = Record<string, Json>;

const isTableName = (name: string): boolean => name.length <= 64 && /^[a-z][a-z0-9-]*$/.test(name);

class Refused extends Error {}
const refuse = (sentence: string): never => {
  throw new Refused(sentence);
};

/** What `value` says of a table, said by `who` as its `key`, or why it does not: `by` only where `withBy` (a page's). */
export function dataOf(who: string, key: string, value: unknown, withBy: boolean): Data | { wrong: string } {
  try {
    return checkedData(who, key, value, withBy);
  } catch (error) {
    if (error instanceof Refused) return { wrong: error.message };
    throw error;
  }
}

function checkedData(who: string, key: string, value: unknown, withBy: boolean): Data {
  const said = withBy ? SAID : SAID.slice(0, 4);
  const wrong = `${who}'s \`${key}\` is a mapping with the \`table\` it is drawn from, and its ${listed(said.slice(1), 'and')}.`;
  if (!isMapping(value)) refuse(wrong);
  const map = value as Record<string, Json>;
  const other = sortedKeys(map).find((one) => !said.includes(one));
  if (other !== undefined) refuse(`${who}'s \`${key}\` says \`${other}\`, which it does not: it says ${listed(said, 'and')}.`);
  if (!('table' in map)) refuse(wrong);
  const table = map.table;
  if (typeof table !== 'string' || !isTableName(table))
    refuse(`${who} is drawn from \`${shown(table)}\`, which is no table's name: a table is called by small letters, digits and \`-\`.`);
  const data: Data = { table: table as string, filter: {}, sort: null, limit: null, by: null };
  if (map.filter !== undefined) {
    if (!isMapping(map.filter)) refuse(`${who}'s \`filter\` is a mapping of fields to the value each is to be.`);
    const filter = map.filter as Record<string, Json>;
    for (const field of sortedKeys(filter)) {
      if (!isName(field)) refuse(`${who} is filtered by \`${field}\`, which is no field's name.`);
      const wanted = filter[field];
      if (Array.isArray(wanted) || isMapping(wanted)) refuse(`${who} is filtered by \`${field}\` being ${kindOf(wanted)}: a field is filtered by text, a number, \`true\` or \`false\`.`);
    }
    data.filter = filter;
  }
  if (map.sort !== undefined) {
    const text = typeof map.sort === 'string' ? map.sort : '';
    const back = text.startsWith('-');
    const field = back ? text.slice(1) : text;
    if (!isName(field)) refuse(`${who} is sorted by \`${shown(map.sort)}\`, which is no field: write a field's name, or \`-\` and its name to sort the other way.`);
    data.sort = [field, back];
  }
  if (map.limit !== undefined) {
    const limit = map.limit;
    if (typeof limit !== 'number' || !Number.isInteger(limit) || limit < 1 || limit > MOST) refuse(`${who}'s \`limit\` is a whole number from 1 to ${MOST}.`);
    data.limit = limit as number;
  }
  if (map.by !== undefined) {
    if (typeof map.by !== 'string' || !isName(map.by)) refuse(`${who} picks its record by \`${shown(map.by)}\`, which is no field's name.`);
    data.by = map.by as string;
  }
  return data;
}

/** A field's value as text, as it is drawn. */
export function textOf(value: Json | undefined): string {
  if (value === undefined || value === null) return '';
  if (typeof value === 'string') return value;
  if (Array.isArray(value)) return value.map(textOf).join(', ');
  if (isMapping(value)) {
    for (const key of ['name', 'title', 'path', 'url']) if (typeof value[key] === 'string') return value[key] as string;
    return '';
  }
  return JSON.stringify(value);
}

/** `text` with each `{{field}}` the field of `record`: unchanged where there is no record. */
export function fill(text: string, record: Record_ | null): string {
  if (!record) return text;
  return text.replace(/\{\{([^}]*)\}\}/g, (whole, inner: string) => (isName(inner.trim()) ? textOf(record[inner.trim()]) : whole));
}

const equal = (value: Json | undefined, wanted: Json): boolean => JSON.stringify(value) === JSON.stringify(wanted) || (typeof wanted === 'string' && textOf(value) === textOf(wanted));
const missing = (value: Json | undefined): boolean => value === undefined || value === null;

function ordered(a: Json | undefined, b: Json | undefined): number {
  if (missing(a) && missing(b)) return 0;
  if (missing(a)) return 1;
  if (missing(b)) return -1;
  if (typeof a === 'number' && typeof b === 'number') return a < b ? -1 : a > b ? 1 : 0;
  const [x, y] = [textOf(a), textOf(b)];
  return x < y ? -1 : x > y ? 1 : 0;
}

/** The records `data` draws of `records`: filtered, sorted (two the same kept in their order), and cut to its limit. */
export function chosen(data: Data, records: Record_[]): Record_[] {
  let kept = records.filter((record) => Object.entries(data.filter).every(([field, wanted]) => equal(record[field], wanted)));
  if (data.sort) {
    const [field, back] = data.sort;
    kept = kept
      .map((record, at) => ({ record, at }))
      .sort((a, b) => {
        const order = ordered(a.record[field], b.record[field]);
        const either = missing(a.record[field]) || missing(b.record[field]);
        return (back && !either ? -order : order) || a.at - b.at;
      })
      .map(({ record }) => record);
  }
  return data.limit === null ? kept : kept.slice(0, data.limit);
}

/** The record a page draws: the one whose `by` field is `param` where it is picked by one, else the first. */
export function picked(data: Data, records: Record_[], param: string | null): Record_ | null {
  const all = chosen({ ...data, limit: null }, records);
  if (data.by !== null && param !== null) return all.find((record) => textOf(record[data.by!]) === param) ?? null;
  return all[0] ?? null;
}
