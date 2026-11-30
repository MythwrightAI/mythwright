// What a card's review is under, in its Process tab: a line saying how many look,
// how many have to approve, how the seats are taken and when it is
// decided, each with where it came from (the card's own policy, its
// column's, or the default), so that nobody has to guess why a card got a
// council. It is the daemon's laying out (`cardreview.ts`), read when the
// form opens and again when the card's history gains a line or a row of a
// project's table is changed, the last reading asked for being the one
// kept. Nothing is drawn where the card is reviewed as every card is. The
// same reading says, in each review field the card leaves empty, what
// applies instead (`cardfields.ts`), so it is read once for both.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { reviewLine, worthSaying } from '../cardreview.ts';
import type { CardReview as Laid } from '../cardreview.ts';
import { coalesce } from '../events.ts';
import { useEvents } from '../ui.tsx';

/** What a card's review is under, read when it is opened and again whenever that may have changed; nothing until it is read. */
export function useReview(id: string, project: string): Laid | null {
  const [laid, setLaid] = useState<Laid | null>(null);
  const asked = useRef(0);
  const read = useMemo(() => {
    const now = () => {
      const mine = (asked.current += 1);
      void call<Laid>('GET', `/board/items/${encodeURIComponent(id)}/review`).then(
        (got) => mine === asked.current && setLaid(got),
        () => mine === asked.current && setLaid((before) => before),
      );
    };
    return { now, soon: coalesce(now, 200) };
  }, [id]);
  useEffect(() => read.now(), [read]);
  useEvents(
    ['collection.history', 'record.updated'],
    (event) => (event.data?.record === id || event.data?.project === project) && read.soon(),
    [id, project, read],
  );
  return laid;
}

export function CardReview({ laid }: { laid: Laid | null }) {
  if (!laid || !worthSaying(laid)) return null;
  return (
    <p class="faint card-review" aria-label="How it is reviewed">
      Review: {reviewLine(laid)}
    </p>
  );
}
