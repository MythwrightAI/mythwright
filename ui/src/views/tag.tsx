// A word on a colour of its own: an option of a choice, one of the things a
// list holds. Wherever such a word is drawn (a table's cell, a card, a
// band's head, what a view is held to) it is this, so that it is the same
// colour everywhere: the colour its field says of it, where it is an
// option of a choice that says one (`hues.ts`), else the one its name
// comes to.

import { chipClass } from '../hues.ts';
import type { Hued } from '../hues.ts';
import type { Field } from '../table.ts';

/** A word as a tag, in its option's colour or the one its name comes to; `small` where it sits in a line of other marks. */
export function Tag({ of, small, field }: { of: unknown; small?: boolean; field?: Hued | null }) {
  return <span class={`${chipClass(field, of)}${small ? ' tag-small' : ''}`}>{String(of)}</span>;
}

/** Whether what a field holds is words that are drawn as tags: not the ids of other records, nor people. */
export const worded = (field: Field | undefined): boolean => field?.kind === 'list' || field?.kind === 'choice';
