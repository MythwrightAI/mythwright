// What colours a view's rows and cells, as Notion's conditional colour:
// rules kept with the view (`colours`, `typed::coloured`), in order, each a
// condition of the view filter's own kind (`filtering.ts`: a column, what it
// is to be, what it is given), a colour of the theme's own quiet set and,
// where it colours one cell and not the row, that cell's column. The first
// rule a row meets colours the row; of the rules that colour a cell, the
// first it meets colours that cell, over the row's colour.
//
// What a row comes to is worked out once for each row as rows are read,
// and kept for that row (`tinter`): a table scrolled draws what it has
// worked out, and works out only the rows it reads in. It is said in words
// too, for whoever reads by a screen reader (`Tinting.said`).
//
// Nothing here imports from the page.

import { conditionSaid, passes, testOf } from './filtering.ts';
import type { Reader, Test } from './filtering.ts';
import { stampsOf, valueOf } from './stamps.ts';
import { heading } from './table.ts';
import type { Field, Row } from './table.ts';
import type { Condition } from './viewfilter.ts';

/**
 * The colours a rule colours with, each the theme's own tint of its place (`.tint-<name>` in `tints.css`), read in
 * light and dark, as the daemon has them (`typed::coloured::TINTS`). The accent is none of them: it is what the page
 * asks of the reader.
 */
export const TINTS = ['grey', 'amber', 'green', 'blue', 'red', 'purple', 'rose', 'olive'] as const;
export type Tint = (typeof TINTS)[number];

/** Each colour as a person reads it. */
export const TINT_NAMES: Record<Tint, string> = { grey: 'Grey', amber: 'Amber', green: 'Green', blue: 'Blue', red: 'Red', purple: 'Purple', rose: 'Rose', olive: 'Olive' };

/** How many rules a view keeps at most, as the daemon holds it to (`typed::coloured::MOST`). */
export const MOST_RULES = 20;

/** One rule of a view's colours: its condition, its colour and, to colour one cell and not the row, that cell's column. */
export interface Colouring extends Condition {
  colour: string;
  cell?: string | null;
}

/** What colours a row or a cell: its colour, and in words which rule coloured it. */
export interface Tinting {
  colour: Tint;
  said: string;
}

/** What a row comes to: the colour of the row, where a rule colours it, and of each cell a rule colours, by its column. */
export interface Tinted {
  row: Tinting | null;
  cells: Record<string, Tinting>;
}

/** What a row nothing colours comes to: the same for every such row, so that it is never drawn again for it. */
export const PLAIN: Tinted = Object.freeze({ row: null, cells: Object.freeze({}) as Record<string, Tinting> });

/** Whether a word is one of the colours. */
export function isTint(colour: unknown): colour is Tint {
  return (TINTS as readonly unknown[]).includes(colour);
}

/** The colour a new rule is given: the first of the set the view's rules do not use yet, after grey, else red. */
export function nextTint(rules: Colouring[]): Tint {
  return TINTS.slice(1).find((one) => !rules.some((rule) => rule.colour === one)) ?? 'red';
}

/** A rule's condition in words, as its line says it: `Result is failed`, `Seconds > 300`, `Labels is any of ui, ops`. */
export function ruleSaid(rule: Condition, fields: Field[], say: (field: string, thing: string) => string): string {
  const field = [...fields, ...stampsOf(fields)].find((one) => one.name === rule.field);
  const name = field ? heading(field) : rule.field;
  const words = conditionSaid(field?.kind ?? 'text', rule, (thing) => say(rule.field, thing));
  // Of one thing, `is any of` says no more than `is`; `conditionSaid` gives the things alone for `any`.
  if (rule.is === 'any') {
    const things = Array.isArray(rule.value) ? rule.value.length : rule.value === undefined || rule.value === null || rule.value === '' ? 0 : 1;
    return things === 0 ? `${name} is any of…` : `${name} ${things === 1 ? 'is' : 'is any of'} ${words}`;
  }
  return `${name} ${words}`;
}

/** Where a rule colours, as a person reads it: the row, or the cell of a column. */
export function whereSaid(rule: Pick<Colouring, 'cell'>, fields: Field[]): string {
  if (!rule.cell) return 'Whole row';
  const field = [...fields, ...stampsOf(fields)].find((one) => one.name === rule.cell);
  return `${field ? heading(field) : rule.cell} cell`;
}

/** What a row or a cell coloured by `rule` says of it to a screen reader: which colour, by which rule. */
export function tintSaid(rule: Colouring, fields: Field[], say: (field: string, thing: string) => string): string {
  const colour = isTint(rule.colour) ? TINT_NAMES[rule.colour].toLowerCase() : rule.colour;
  const by = ruleSaid(rule, fields, say);
  if (!rule.cell) return `Row coloured ${colour}: ${by}`;
  const field = [...fields, ...stampsOf(fields)].find((one) => one.name === rule.cell);
  return `${field ? heading(field) : rule.cell} coloured ${colour}: ${by}`;
}

/**
 * What colours each row by `rules`, for a table with these fields (what every row has among them), worked out for
 * `reader`: a function of a row, each row worked out once and kept; nothing where no rule colours anything. A rule
 * given nothing to go by, or of a column or a cell the table has not, or of a colour there is not, colours nothing.
 */
export function tinter(rules: Colouring[] | null | undefined, fields: Field[], reader: Reader, say: (field: string, thing: string) => string): ((row: Row) => Tinted) | null {
  const all = [...fields, ...stampsOf(fields)];
  const ready = (rules ?? []).flatMap((rule) => {
    const field = all.find((one) => one.name === rule.field);
    const test: Test | null = field ? testOf(field, rule, reader) : null;
    const cell = rule.cell ?? null;
    if (!field || !test || !isTint(rule.colour) || (cell !== null && !all.some((one) => one.name === cell))) return [];
    return [{ field, test, cell, tinting: { colour: rule.colour, said: tintSaid(rule, fields, say) } }];
  });
  if (ready.length === 0) return null;
  const kept = new WeakMap<Row, Tinted>();
  return (row) => {
    const was = kept.get(row);
    if (was) return was;
    let tinted: Tinted = PLAIN;
    for (const rule of ready) {
      // First match wins: a row already coloured, or a cell, is not asked of again.
      const taken = rule.cell === null ? tinted.row !== null : rule.cell in tinted.cells;
      if (taken || !passes(rule.field, rule.test, valueOf(row, rule.field))) continue;
      tinted = rule.cell === null ? { ...tinted, row: rule.tinting } : { ...tinted, cells: { ...tinted.cells, [rule.cell]: rule.tinting } };
    }
    kept.set(row, tinted);
    return tinted;
  };
}

/** The class a row, card or cell coloured so is drawn with (`tints.css`); none where nothing colours it. */
export function tintClass(tinting: Tinting | null | undefined, kind: 'row' | 'cell'): string | undefined {
  return tinting ? `${kind === 'row' ? 'tinted' : 'tinted-cell'} tint-${tinting.colour}` : undefined;
}

/**
 * What a row or card says of its colours to a screen reader, where one thing stands for the row (a list's line, a
 * card): its own colour's rule, then that of each cell it shows (`shown`, by column); nothing where nothing colours it.
 */
export function tintsSaid(tinted: Tinted | null | undefined, shown: string[] = []): string {
  if (!tinted) return '';
  return [tinted.row, ...shown.map((name) => tinted.cells[name])].flatMap((one) => (one ? [one.said] : [])).join('. ');
}

/** The rules with one moved from `from` to `to`, as its arrows move it. */
export function ruleMoved(rules: Colouring[], from: number, to: number): Colouring[] {
  const next = [...rules];
  const [one] = next.splice(from, 1);
  if (one) next.splice(Math.max(0, Math.min(to, next.length)), 0, one);
  return next;
}

/** The rules a view carries to another way of laying it out: those of columns it still has (what every row has among them). */
export function rulesKept(rules: Colouring[] | null | undefined, there: (name: string) => boolean): Colouring[] | null {
  const kept = (rules ?? []).filter((rule) => there(rule.field) && (!rule.cell || there(rule.cell)));
  return kept.length > 0 ? kept : null;
}
