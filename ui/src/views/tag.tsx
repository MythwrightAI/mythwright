// A word on a colour of its own: an option of a choice, one of the things a
// list holds. Wherever such a word is drawn (a table's cell, a card, a
// band's head, what a view is held to) it is this, so that it is the same
// colour everywhere: the colour its field says of it, where it is an
// option of a choice that says one (`hues.ts`), else the one its name
// comes to; and hovered, it says what its option means (`described.ts`).

import { chipClass } from '../hues.ts';
import type { Hued } from '../hues.ts';
import { optionTitle } from '../described.ts';
import type { Described } from '../described.ts';
import type { Field } from '../table.ts';

/**
 * A word as a tag, in its option's colour or the one its name comes to; `small` where it sits in a line of other marks.
 * Hovered, it says its option's longer name and what it means, where its field says them (`described.ts`), and else its
 * words whole: one longer than the room it is in is cut with an ellipsis on its one line, never broken (card 1181).
 */
export function Tag({ of, small, field, said }: { of: unknown; small?: boolean; field?: (Hued & Described) | null; said?: string | null }) {
  const words = said ?? String(of);
  return (
    <span class={`${chipClass(field, of)}${small ? ' tag-small' : ''}`} title={optionTitle(field, of) ?? words}>
      <span class="tag-words">{words}</span>
    </span>
  );
}

/** Whether what a field holds is words that are drawn as tags: not the ids of other records, nor people. */
export const worded = (field: Field | undefined): boolean => field?.kind === 'list' || field?.kind === 'choice';
