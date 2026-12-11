// A word on a colour of its own: an option of a choice, one of the things a
// list holds. Wherever such a word is drawn (a table's cell, a card, a
// band's head, what a view is held to) it is this, so that it is the same
// colour everywhere: the colour its field says of it, where it is an
// option of a choice that says one (`hues.ts`), else the one its name
// comes to; and hovered, it says what its option means (`described.ts`).

import { useEffect, useRef } from 'preact/hooks';
import { titledWhereCut } from '../chiptitle.ts';
import { chipClass } from '../hues.ts';
import type { Hued } from '../hues.ts';
import { optionTitle } from '../described.ts';
import type { Described } from '../described.ts';
import type { Field } from '../table.ts';

/**
 * A word as a tag, in its option's colour or the one its name comes to; `small` where it sits in a line of other marks.
 * Hovered, it says its option's longer name and what it means, where its field says them (`described.ts`), and else its
 * words whole where they are cut: one longer than the room it is in is cut with an ellipsis on its one line, never broken
 * (card 1181), and one whole says nothing more than itself (`chiptitle.ts`).
 */
export function Tag({ of, small, field, said }: { of: unknown; small?: boolean; field?: (Hued & Described) | null; said?: string | null }) {
  const words = said ?? String(of);
  const described = optionTitle(field, of);
  const chip = useRef<HTMLSpanElement>(null);
  const inner = useRef<HTMLSpanElement>(null);
  // Said nothing of, a chip says its words only where they are cut (`chiptitle.ts`); what preact leaves of its title is
  // the observer's, and a description set later is preact's again.
  useEffect(() => (described === undefined && chip.current && inner.current ? titledWhereCut(chip.current, inner.current, words) : undefined), [described, words]);
  return (
    <span ref={chip} class={`${chipClass(field, of)}${small ? ' tag-small' : ''}`} title={described}>
      <span ref={inner} class="tag-words">
        {words}
      </span>
    </span>
  );
}

/** Whether what a field holds is words that are drawn as tags: not the ids of other records, nor people. */
export const worded = (field: Field | undefined): boolean => field?.kind === 'list' || field?.kind === 'choice';
