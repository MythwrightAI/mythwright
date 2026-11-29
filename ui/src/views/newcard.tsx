// A card being added: the form the board's Add card opens in the drawer beside the board (`board.tsx`), as
// the gear's "Add a card" does. It asks what a card's own form asks (`cardinputs.tsx`), standing in the
// board's first column until another is chosen, and has nothing else of that form: there is nothing said on
// a card that is not one yet, no history, no review, no cost and no rows about it.
//
// Nothing is said to the board until Add is pressed. Cancel, Escape and the drawer's own button put the form
// away and add nothing. What was written is kept by the tab the drawer was opened beside, as a card's form
// is (`returned.tsx`): put away because another tab was shown, it comes back as it was left.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Item } from '../api.ts';
import { covers } from '../holds.ts';
import { addable, adding, blank, givenAfter } from '../newcard.ts';
import type { Filled } from '../newcard.ts';
import { attempt, drawer, me } from '../store.ts';
import type { Drawer } from '../store.ts';
import { flagColumn } from '../table.ts';
import { CardInputs } from './cardinputs.tsx';
import type { About } from './cardform.tsx';
import { useKept } from './returned.tsx';

/**
 * The form of a card to be added to `project`'s board, standing in `column` until another is chosen.
 * `onAdded` is what is done once it is a card (drawn on the board, and the board read again), `onDone` once the form is finished
 * with, added or not (the drawer put away). It is shown and closed to whoever may not change a card
 * (`board:write`), who is told what adding one takes and offered nothing to press.
 */
export function NewCardForm({ project, column, about, onAdded, onDone }: { project: string; column: string; about: About; onAdded: (card: Item) => void; onDone: () => void }) {
  const changes = covers(me.value?.principal.scopes ?? [], 'board:write');
  const [filled, setFilled] = useKept<Filled>(`card.new:${column}`, () => blank(column));
  // While it is being added: pressed twice, it is one card.
  const [busy, setBusy] = useState(false);

  const add = async (event: Event) => {
    event.preventDefault();
    if (busy || !changes || !addable(filled)) return;
    setBusy(true);
    const made = await attempt(() => api.addItem(project, adding(filled)));
    if (!made) {
      // It was refused, and said why: the form stays, with what was written.
      setBusy(false);
      return;
    }
    // Whom it is assigned to and its day are a card's own, which adding takes none of: given it now that it is
    // one. Refused (an agent of another workspace), that is said, and the card is there all the same.
    const after = givenAfter(filled, about.dated);
    if (after) await attempt(() => api.changeItem(made.id, after));
    onAdded(made);
    onDone();
  };

  return (
    <form class="stack card-form" aria-label="New card" onSubmit={add} style={flagColumn(about.extras) ? { '--flag-column': flagColumn(about.extras) } : undefined}>
      <CardInputs project={project} about={about} changes={changes} filled={filled} onFill={(change) => setFilled((was) => ({ ...was, ...change }))} stands={column} has={null} focused />
      {changes ? (
        <div class="row">
          <span class="grow" />
          <button type="button" onClick={onDone}>
            Cancel
          </button>
          <button class="primary" type="submit" disabled={busy}>
            {busy ? 'Adding' : 'Add'}
          </button>
        </div>
      ) : (
        <p class="faint">
          Adding a card takes <code>board:write</code>, which you do not hold.
        </p>
      )}
    </form>
  );
}

/**
 * Opens the form of a card to be added in the drawer, standing in `column` (the board's first) until another
 * is chosen there. Asked for again while it is open, it stays as it is, with what was written. `added` is
 * what is done once it is a card.
 */
export function openNewCard(project: string, column: string, about: About, added: (card: Item) => void): void {
  const opened: Drawer = {
    title: 'New card',
    body: () => (
      <NewCardForm
        key={column}
        project={project}
        column={column}
        about={about}
        onAdded={added}
        onDone={() => {
          // Only this drawer: whatever was opened in its place while the card was being added stays.
          if (drawer.peek() === opened) drawer.value = null;
        }}
      />
    ),
  };
  drawer.value = opened;
}
