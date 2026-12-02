// What moving a card that waits on cards not done to Doing asks first and says
// after, by every door of the client that moves a card (a card let go on the
// board, moved by keys, its column changed in its drawer), as the board says
// (`blocked.ts`): asked first where it says `warn`, told after where it allows
// it, and sent as it is where it refuses, for the daemon to refuse with a
// sentence naming what it waits on.

import { signal } from '@preact/signals';
import { BEGUN, beginning, begunSaid } from '../blocked.ts';
import type { Blocker, Depends } from '../blocked.ts';
import { toast } from '../store.ts';
import { Modal } from '../ui.tsx';

/** The card being asked about, and what answers. */
const asking = signal<{ card: string; title: string; blockers: Blocker[]; answer: (go: boolean) => void } | null>(null);

/** Asks whoever moves `card` whether it is to go to Doing while it is blocked: whether it is. */
function asked(card: { id: string; title: string }, blockers: Blocker[]): Promise<boolean> {
  return new Promise((resolve) => {
    asking.value?.answer(false);
    asking.value = {
      card: card.id,
      title: card.title,
      blockers,
      answer: (go) => {
        asking.value = null;
        resolve(go);
      },
    };
  });
}

/**
 * Moves `card` to `to` by `move`, asking first or saying after as the board says of a card that is blocked: what the
 * move answered, or nothing where it was not made (not asked to, or refused).
 */
export async function moveBlocked<T>(card: { id: string; title: string; status: string }, to: string, depends: Depends | null, blockers: Blocker[], move: () => Promise<T | undefined>): Promise<T | undefined> {
  const comes = beginning(depends, card.status, to, blockers);
  if (comes === 'ask' && !(await asked(card, blockers))) return undefined;
  const done = await move();
  if (done !== undefined && comes === 'tell') toast(begunSaid(card.id, blockers));
  return done;
}

/** The question, over whatever moved the card, while one is asked. */
export function BlockedAsk() {
  const now = asking.value;
  if (!now) return null;
  return (
    <Modal onClose={() => now.answer(false)}>
      <div class="stack blocked-ask" role="alertdialog" aria-label={`Move ${now.card} to ${BEGUN}`} data-card={now.card}>
        <h2>
          Move {now.card} to {BEGUN}?
        </h2>
        <p>
          {now.title} waits on {now.blockers.length === 1 ? 'a card' : `${now.blockers.length} cards`} not done yet. This board asks before a card that is blocked
          is begun.
        </p>
        <ul class="blocked-list">
          {now.blockers.map((one) => (
            <li key={one.id}>
              <span class="id">{one.id}</span> {one.title} <span class="faint">in {one.column}</span>
            </li>
          ))}
        </ul>
        <div class="row modal-foot">
          <button type="button" onClick={() => now.answer(false)}>
            Cancel
          </button>
          <button type="button" class="primary" onClick={() => now.answer(true)}>
            Move it anyway
          </button>
        </div>
      </div>
    </Modal>
  );
}
