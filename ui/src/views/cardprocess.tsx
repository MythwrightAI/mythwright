// A card's Process tab: how it is worked, apart from what it is (its Details). At its top its path drawn, where it
// has been, where it is and where it is expected to go (`cardpath.tsx`); under that what its review is under, the
// inputs of how it is worked (its own review policy and where what its worker asks goes, the fields of `PROCESS`),
// how often it was sent back and given more rounds, and what each round of it cost. The inputs are the form's own,
// kept with what else is written in it, and saved with it: changing one redraws what is expected at once, with what
// was changed tried over the card, before anything is saved. A round of the cost a node of the path stands for is
// brought into view and marked there.

import { useState } from 'preact/hooks';
import { POLICY, reviewLine, worthSaying } from '../cardreview.ts';
import type { CardReview as Laid } from '../cardreview.ts';
import { triedQuery } from '../cardpath.ts';
import type { Item } from '../api.ts';
import type { Filled } from '../newcard.ts';
import { sentBack } from '../table.ts';
import { CardCost } from './cardcost.tsx';
import type { About } from './cardform.tsx';
import { ExtraInputs } from './cardinputs.tsx';
import { PathGraph, usePath } from './cardpath.tsx';

/** Where what a card's worker asks or reports for a person goes, which the card may say for itself. */
export const ASKS = ['asks_first', 'asks_wait', 'asks_then', 'asks_lead'];

/** The fields of a card that say how it is worked, held in its Process tab and not its Details. */
export const PROCESS = [...POLICY, ...ASKS];

/** The tab of a card's Process, as its tabs keep which shows: a word no table is called. */
export const PROCESS_TAB = '@process';

export function CardProcess({ item, about, changes, filled, onFill, kept, review, onSave }: { item: Item; about: About; changes: boolean; filled: Filled; onFill: (change: Partial<Filled>) => void; kept: (name: string) => unknown; review: Laid | null; onSave: (event: Event) => void }) {
  const path = usePath(item.id, item.project, triedQuery(filled.more));
  const [rounds, setRounds] = useState<number[]>([]);
  const [at, setAt] = useState<{ round: number; asked: number } | null>(null);
  const fields = about.extras.filter((field) => PROCESS.includes(field.name));
  const sent = sentBack(item.more);
  const given = item.given ?? 0;
  return (
    <form class="stack card-form card-process" onSubmit={onSave}>
      {path ? (
        <section class="card-path-part" aria-label="How it goes">
          <PathGraph path={path} rounds={rounds} onRound={(round) => setAt({ round, asked: (at?.asked ?? 0) + 1 })} />
          <p class="faint card-path-key">
            <span class="card-path-solid" aria-hidden="true" /> where it has been <span class="card-path-dashed" aria-hidden="true" /> where it is expected to go, as its board's rules and what is set below say
            {Object.keys(path.tried).length > 0 && ', as it would be with what is changed here'}
          </p>
        </section>
      ) : (
        <p class="faint card-path-part">Reading where it has been and where it goes</p>
      )}
      {worthSaying(review) && review && (
        <p class="faint card-review" aria-label="How it is reviewed">
          Review: {reviewLine(review)}
        </p>
      )}
      <fieldset class="card-fields" disabled={!changes}>
        <ExtraInputs project={item.project} about={about} changes={changes} filled={filled} onFill={onFill} kept={kept} self={item.id} review={review} fields={fields} />
      </fieldset>
      {(sent > 0 || given > 0) && (
        <p class="faint card-rounds">
          {sent > 0 ? `It has been sent back ${sent === 1 ? 'once' : `${sent} times`}` : 'It has not been sent back'}
          {given > 0 && `, and was given ${given === 1 ? 'one more round' : `${given} more rounds`} than its stage allows`}.
        </p>
      )}
      {changes && fields.length > 0 && (
        <div class="row">
          <span class="grow" />
          <button class="primary" type="submit">
            Save
          </button>
        </div>
      )}
      <CardCost id={item.id} at={at} onRounds={setRounds} />
    </form>
  );
}
