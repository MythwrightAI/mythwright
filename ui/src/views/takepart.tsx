// A take an agent asked for (`mw blueprint take`, `told::taken`): drawn as
// the part of a told line that names it (`kind: take`), on the line's own
// page, with Approve and Decline for whoever applied what it moves. What a
// press does is the daemon's, and what it refuses is said in its sentence.
// Decline asks why, which may be left unsaid and is what the agent is told.
// What is worked out here is `takeasked.ts`, with its cases.

import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import { takeDecidedSaid, takeHead, takeOffered, takeRunsAs, takeStanding } from '../takeasked.ts';
import type { Take, TakePart } from '../takeasked.ts';
import { useKept } from './returned.tsx';

const at = (id: string) => encodeURIComponent(id);

/** The part of a told line that names a take asked for. */
export function TakeAskedPart({ part, again }: { part: TakePart; again: () => Promise<void> }) {
  const take = part.take;
  if (!take) return <p class="told-part told-refused faint">{part.refused ?? 'This take waits for nothing any more.'}</p>;
  return <TakeDecide take={take} again={again} />;
}

function TakeDecide({ take, again }: { take: Take; again: () => Promise<void> }) {
  const [declining, setDeclining] = useState(false);
  const [why, setWhy] = useKept<string>(`decline:${take.ask}`, '');
  const [refused, setRefused] = useState<string | null>(null);
  const [done, setDone] = useState<string | null>(null);
  const offer = takeOffered(take);
  const decide = async (how: 'approve' | 'decline') => {
    setRefused(null);
    try {
      const answer = await call<Take>('POST', `/asked/${at(take.ask)}/${how}`, how === 'decline' ? { why } : {});
      setWhy('');
      setDeclining(false);
      setDone(takeDecidedSaid(answer));
      await again();
    } catch (error) {
      setRefused(error instanceof Error ? error.message : String(error));
    }
  };
  return (
    <section class="told-part told-go told-take" data-ask={take.ask} data-status={take.status}>
      <h2 class="inbox-page-label">{takeHead(take)}</h2>
      <p class="told-go-says">{takeRunsAs(take)}</p>
      <p class="told-go-standing faint" role="status">
        {takeStanding(take)}
      </p>
      {offer.decide ? (
        <div class="told-go-acts">
          <button type="button" onClick={() => void decide('approve')}>
            Approve
          </button>
          <button type="button" class="ghost" aria-expanded={declining} onClick={() => setDeclining(!declining)}>
            Decline
          </button>
        </div>
      ) : (
        offer.why && <p class="told-go-whynot faint">{offer.why}</p>
      )}
      {declining && offer.decide && (
        <div class="told-fail">
          <label class="told-fail-label">
            Why not (the agent is told it)
            <textarea rows={2} value={why} onInput={(event) => setWhy(event.currentTarget.value)} />
          </label>
          <div class="told-fail-acts">
            <button type="button" class="danger" onClick={() => void decide('decline')}>
              Decline it
            </button>
            <button type="button" class="ghost" onClick={() => setDeclining(false)}>
              Cancel
            </button>
          </div>
        </div>
      )}
      {refused && (
        <p class="told-refused" role="alert">
          {refused}
        </p>
      )}
      {done && (
        <p class="told-done" role="status">
          {done}
        </p>
      )}
    </section>
  );
}
