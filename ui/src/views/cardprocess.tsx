// A card's Stages tab (`PROCESS_TAB`): how it is worked, apart from what it is (its Details). At its top its path drawn, where it
// has been, where it is and where it is expected to go (`cardpath.tsx`), each stage opening what happened there from
// the path and the card's history the drawer holds (`cardstage.tsx`); under that what its review is under, the
// inputs of how it is worked (its own review policy and where what its worker asks goes, the fields of `PROCESS`),
// how often it was sent back and given more rounds, how long it took (`cardtimes.tsx`), and what each round of it cost. Each of those inputs left
// empty says what applies instead and whose that is, its column's or by default. The inputs are the form's own,
// kept with what else is written in it, and saved with it: changing one redraws what is expected at once, with what
// was changed tried over the card, before anything is saved. A round of the cost a node of the path stands for is
// brought into view and marked there.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { coalesce } from '../events.ts';
import { useEvents } from '../ui.tsx';
import { POLICY } from '../cardreview.ts';
import type { CardReview as Laid } from '../cardreview.ts';
import { triedQuery } from '../cardpath.ts';
import type { HistoryLine, Item } from '../api.ts';
import type { Filled } from '../newcard.ts';
import { sentBack } from '../table.ts';
import { CardCost } from './cardcost.tsx';
import type { About } from './cardform.tsx';
import { ExtraInputs } from './cardinputs.tsx';
import { PathGraph, usePath } from './cardpath.tsx';
import { CardReview } from './cardreview.tsx';
import { CardTimesPart } from './cardtimes.tsx';

/** Where what a card's worker asks or reports for a person goes, which the card may say for itself. */
export const ASKS = ['asks_first', 'asks_wait', 'asks_then', 'asks_lead'];

/** The fields of a card that say how it is worked, held in its Stages tab and not its Details. */
export const PROCESS = [...POLICY, ...ASKS];

/** Where what a card's worker asks goes, field by field and whose each is, as the daemon lays it out (`GET /api/board/items/{id}/asks`). */
interface Asked {
  cells: { name: string; value: string; from: string }[];
}

/** Where what the card's worker asks goes, read when the tab opens and again as that may have changed; nothing until it is read. */
function useAsks(id: string, project: string): Asked | null {
  const [laid, setLaid] = useState<Asked | null>(null);
  const asked = useRef(0);
  const read = useMemo(() => {
    const now = () => {
      const mine = (asked.current += 1);
      void call<Asked>('GET', `/board/items/${encodeURIComponent(id)}/asks`).then(
        (got) => mine === asked.current && setLaid(got),
        () => undefined,
      );
    };
    return { now, soon: coalesce(now, 200) };
  }, [id]);
  useEffect(() => read.now(), [read]);
  useEvents(['collection.history', 'record.updated'], (event) => (event.data?.record === id || event.data?.project === project) && read.soon(), [id, project, read]);
  return laid;
}

export function CardProcess({ item, about, changes, filled, onFill, kept, review, onSave, lines }: { item: Item; about: About; changes: boolean; filled: Filled; onFill: (change: Partial<Filled>) => void; kept: (name: string) => unknown; review: Laid | null; onSave: (event: Event) => void; lines: HistoryLine[] | null }) {
  const path = usePath(item.id, item.project, triedQuery(filled.more));
  const [rounds, setRounds] = useState<number[]>([]);
  const [at, setAt] = useState<{ round: number; asked: number } | null>(null);
  const fields = about.extras.filter((field) => PROCESS.includes(field.name));
  // What applies in each field it leaves empty, and whose that is: of its review, and of where its worker asks.
  const asks = useAsks(item.id, item.project);
  const applies = { cells: [...(review?.cells ?? []), ...(asks?.cells ?? [])] };
  const sent = sentBack(item.more);
  const given = item.given ?? 0;
  return (
    <form class="stack card-form card-process" onSubmit={onSave}>
      {path ? (
        <section class="card-path-part" aria-label="How it goes">
          <PathGraph path={path} rounds={rounds} onRound={(round) => setAt({ round, asked: (at?.asked ?? 0) + 1 })} lines={lines}>
            <p class="faint card-path-key">
              <span class="card-path-solid" aria-hidden="true" /> where it has been <span class="card-path-dashed" aria-hidden="true" /> where it is expected to go, as its board's rules and what is set below say
              {Object.keys(path.tried).length > 0 && ', as it would be with what is changed here'}
            </p>
          </PathGraph>
        </section>
      ) : (
        <p class="faint card-path-part">Reading where it has been and where it goes</p>
      )}
      {path && <CardTimesPart times={path.times} columns={path.columns} status={path.status} />}
      <CardReview laid={review} />
      <fieldset class="card-fields" disabled={!changes}>
        <ExtraInputs project={item.project} about={about} changes={changes} filled={filled} onFill={onFill} kept={kept} self={item.id} review={applies} fields={fields} />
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
