// What a card waits on of other boards and what of other boards waits on it, in its form (card 1079): read as the
// card is opened, and again as a card moves or what a card waits on is changed, never on a timer. Only the waiting
// card holds the link, so what of other boards waits on this one is read from the daemon as it is asked for; a card
// the person may not read is said only as that (`crossboard.ts`).

import { useEffect, useMemo, useState } from 'preact/hooks';
import { coalesce } from '../events.ts';
import { acrossSaid, readAcross } from '../crossboard.ts';
import type { Across, CardAcross } from '../crossboard.ts';
import { useEvents } from '../ui.tsx';
import { openNamed } from './relation.tsx';

/** What `card` waits on of other boards and what of them waits on it; nothing until it is read. */
export function useAcross(card: string): CardAcross | null {
  const [across, setAcross] = useState<CardAcross | null>(null);
  const read = useMemo(() => coalesce(() => void readAcross(card).then(setAcross, () => undefined), 50), [card]);
  useEffect(read, [read]);
  useEvents(['board.item.moved', 'board.item.updated', 'board.item.removed', 'board.item.created'], read, [read]);
  return across;
}

/** One card of another board, as a line of the form lists it. */
function Line({ one }: { one: Across }) {
  const { words, beside } = acrossSaid(one);
  if (one.hidden || !one.id) return <li class="faint">{words}</li>;
  return (
    <li>
      <button type="button" class="link" onClick={() => openNamed(one.project ?? '', 'board', one.id!)}>
        <span class="id">{one.id}</span> {words}
      </button>{' '}
      <span class="faint">
        of {beside}, in {one.status}
      </span>
    </li>
  );
}

/** The cards of other boards that wait on this one, where any do: its Blocking from beyond its board. */
export function AcrossBlocking({ across }: { across: CardAcross | null }) {
  if (!across || across.blocking.length === 0) return null;
  const count = across.blocking.length;
  return (
    <div class="card-asks card-across" role="group" aria-label="Blocking on other boards">
      <span class="faint">Blocking {count === 1 ? 'a card' : `${count} cards`} of other boards</span>
      <ul class="blocked-list">
        {across.blocking.map((one, at) => (
          <Line key={one.id ?? `hidden-${at}`} one={one} />
        ))}
      </ul>
    </div>
  );
}
