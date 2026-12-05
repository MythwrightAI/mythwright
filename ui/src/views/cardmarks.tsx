// What a card says of itself in a line, wherever it is drawn small: on the
// board in its column, and in the order by what comes first.

import type { Item } from '../api.ts';
import type { Hold } from '../holding.ts';
import type { Talker } from '../present.ts';
import { asks, waitsFor } from '../table.ts';
import { blockersSaid } from '../blocked.ts';
import type { Blocker } from '../blocked.ts';
import { signs } from './signs.tsx';
import { Holds } from './holding.tsx';
import { CardHereLine } from './present.tsx';
import { Tag } from './tag.tsx';

/** Whether a card has anything to say under its title: where it has not, no line is kept for it. */
export function hasMarks(item: Item, holds: Hold[] = [], said: Talker[] = [], blockers: Blocker[] = []): boolean {
  return Boolean(asks(item.more) || waitsFor(item.more) || item.labels.length > 0 || item.assignee || holds.length > 0 || said.length > 0 || blockers.length > 0);
}

/** A card's marks: that something is asked on it, that it waits its turn or on cards not done, whose it is, who has it now, who talks on it, and its labels. */
export function CardMarks({ item, holds = [], said = [], blockers = [] }: { item: Item; holds?: Hold[]; said?: Talker[]; blockers?: Blocker[] }) {
  const blocked = `Blocked by ${blockersSaid(blockers)}, not done yet.`;
  return (
    <>
      {/* One that waits on cards not done: a quiet mark that names them as it is pointed at or has the keyboard, in a
          line of their own under the marks, which eases open and which nothing at a column's edge cuts off as a box
          over it would be (`blocked.ts`). The words are said once: by the line, and to the keyboard by the mark's
          label; no tooltip says them again. */}
      {blockers.length > 0 && (
        <span class="badge plain card-blocked" tabIndex={0} aria-label={blocked}>
          {signs.lock(12)}
          blocked
        </span>
      )}
      {blockers.length > 0 && (
        <span class="card-blocked-by" aria-hidden="true">
          <span>by {blockersSaid(blockers)}</span>
        </span>
      )}
      {/* A card waiting on an answer says so where it will be seen. */}
      {asks(item.more) && (
        <span class="badge warning" title="Something was asked on this card, and it is waiting on an answer. Open it to give one.">
          question
        </span>
      )}
      {/* And one whose turn has not come, with what it waits for. */}
      {waitsFor(item.more) && (
        <span class="badge plain" title={`This card waits its turn: ${waitsFor(item.more)}. It is taken when a card being worked is handed on, asks something or fails.`}>
          waiting
        </span>
      )}
      <span class="grow" />
      {/* Whom it is assigned to, a line of its own as a property, their face first, and whoever else is here
          on it joining that line: where the card is too narrow for one line the words go onto the next, and the
          name is never cut short. A card being talked over is seen from the board. */}
      <CardHereLine card={item.id} assignee={item.assignee ?? null} said={said} class="card-assigned" />
      {/* Who has it now, as the fleet's agents work it: beside whom it is given to, never in its place. */}
      <Holds holds={holds} class="card-assigned" />
      {/* Each label in the colour its name comes to, the same on every card, on a line of their own
          under the card's id: beside the id, a card with three read as a line of four things. */}
      {item.labels.length > 0 && (
        <span class="card-tags">
          {item.labels.map((label) => (
            <Tag key={label} of={label} small />
          ))}
        </span>
      )}
    </>
  );
}

