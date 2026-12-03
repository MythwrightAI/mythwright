// How a field of a row is read where nobody writes it (`views/readfield.tsx`):
// a value that is more than words in a cell, by what it is. Nothing of the
// page, so that its tests can read it.

import type { Field } from './table.ts';

/** Words that are one address on the web, and nothing else: drawn as a link to it. */
const ADDRESS = /^https?:\/\/\S+$/;

/** How a value is read, where it is something more than words in a cell: what draws it, or nothing for the cell's own way. */
export function readAs(field: Pick<Field, 'kind'>, value: unknown): 'empty' | 'flag' | 'address' | 'long' | null {
  if (field.kind === 'flag') return 'flag';
  if (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0)) return 'empty';
  if (typeof value !== 'string' || (field.kind !== 'text' && field.kind !== 'document')) return null;
  if (ADDRESS.test(value.trim())) return 'address';
  return field.kind === 'document' || value.includes('\n') || value.length > 80 ? 'long' : null;
}
