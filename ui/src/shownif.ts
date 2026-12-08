// Where a field is shown in a row's form, as its table declares it (`shown_if`, card 1092): only where each field it
// names holds one of the words given, so that a row asks only what the way it is set up needs (a pipeline's row shows
// Every only where it runs every so long). A field whose value is said is shown still, so nothing a row holds is ever
// out of sight; and nothing is held to it: every column is a column of the table still. Nothing here imports from
// the page.

import type { Field } from './table.ts';

/** Whether a value says anything. */
const says = (value: unknown): boolean => value !== null && value !== undefined && value !== '' && !(Array.isArray(value) && value.length === 0);

/** Whether `field` is shown in the form of a row that holds `values`. */
export function shownFor(field: Pick<Field, 'name' | 'shown_if'>, values: Record<string, unknown>): boolean {
  const asks = field.shown_if;
  if (!asks || Object.keys(asks).length === 0 || says(values[field.name])) return true;
  return Object.entries(asks).every(([by, words]) => {
    const held = values[by];
    const heldWords = Array.isArray(held) ? held.map(String) : says(held) ? [String(held)] : [];
    return heldWords.some((one) => words.includes(one));
  });
}

/** The fields of a form shown for a row that holds `values`, in their order. */
export function shownOf<F extends Pick<Field, 'name' | 'shown_if'>>(fields: F[], values: Record<string, unknown>): F[] {
  return fields.filter((field) => shownFor(field, values));
}
