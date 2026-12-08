// A row being made (card 1131), as Notion makes a database's: it is there once it has its title. Where its table asks
// more of every row (a required field besides its title), it is not there until it says that too, as the daemon
// would refuse it otherwise: it is held in the drawer as its properties are given, each required one that says
// nothing said so beside it, and made the moment the last of them is given, with no Save. Holds nothing of the page,
// so that its tests can read it.

import { filled } from './table.ts';
import type { Field } from './table.ts';

/** Whether a field's value says something: not nothing, as the daemon reads it (`typed::fields::nothing`), nor an empty list. */
export function says(value: unknown): boolean {
  if (value === null || value === undefined) return false;
  if (typeof value === 'string') return value.trim() !== '';
  if (Array.isArray(value)) return value.length > 0;
  return true;
}

/** The fields a row of `fields` cannot be made without that `data` does not give yet, in their order. */
export function stillNeeded(fields: Field[], data: Record<string, unknown>): Field[] {
  return filled(fields).filter((field) => field.required && field.kind !== 'button' && !says(data[field.name]));
}

/** Whether a row made by its title alone (`title`, the field it is called by) would be refused: its table asks more. */
export function asksMore(fields: Field[], title: string | null): boolean {
  return stillNeeded(fields, title ? { [title]: 'x' } : {}).length > 0;
}

/** What a row being made is given: what was given that says something, and nothing else. */
export function given(data: Record<string, unknown>): Record<string, unknown> {
  return Object.fromEntries(Object.entries(data).filter(([, value]) => says(value)));
}
