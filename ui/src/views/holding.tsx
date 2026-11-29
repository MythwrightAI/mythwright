// Who has a card just now, drawn on its face and in its form under whom it
// is assigned to (`holding.ts`): read once for the board, and followed.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { FleetEvent } from '../api.ts';
import { Arriving } from '../arrived.ts';
import { coalesce } from '../events.ts';
import { NOBODY, heard, holdSaid, holdWords, holdingFrom, holdsOf, rereads } from '../holding.ts';
import type { Hold, Holding } from '../holding.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';

const TURNS = ['agent.turn.queued', 'agent.turn.started', 'agent.turn.finished'];
const WORK = ['instance.started', 'instance.finished'];

/**
 * Who has each card of `project`'s board: read once, again when the stream was lost or work that is no agent's begins or ends, and followed.
 * Nothing is asked while `there` says the project has no board (it has nobody on a card, and the daemon has no board to answer for);
 * it is read as soon as it has one.
 */
export function useHolding(project: string, there = true): Holding {
  const [now, setNow] = useState<Holding>(NOBODY);
  const latest = useRef(now);
  latest.current = now;
  const arriving = useRef(new Arriving<FleetEvent>()).current;
  const read = useMemo(() => {
    let left = false;
    const again = coalesce(() => {
      if (!there) return;
      void arriving
        .during(project, () => api.holding(project))
        .then(([read, arrived]) => !left && setNow(holdingFrom(read, arrived)))
        .catch(() => undefined);
    }, 50);
    return { again, leave: () => (left = true) };
  }, [project, there]);
  useEffect(() => {
    read.again();
    return read.leave;
  }, [read]);
  useEvents(
    TURNS,
    (event) => {
      arriving.arrive(project, event);
      setNow((before) => heard(before, event));
    },
    [project],
    read.again,
  );
  useEvents(WORK, (event) => rereads(latest.current, event, project) && read.again(), [project]);
  return now;
}

/** Each way a card is had, a line like whom it is assigned to: the words, and the agents' names in the agents' colour. */
export function Holds({ holds, class: extra }: { holds: Hold[]; class?: string }) {
  return (
    <>
      {holds.map((hold) => {
        const words = holdWords(hold);
        return (
          <span key={hold.how} class={classes('card-held', extra)} data-held={hold.how} title={holdSaid(hold)}>
            <span class="faint">{words.said}</span>
            {words.names.map((name, nth) => (
              <span key={name}>
                {nth > 0 ? ', ' : ' '}
                <span class="assignee-name agent">{name}</span>
              </span>
            ))}
            {words.after && <span class="faint"> {words.after}</span>}
          </span>
        );
      })}
    </>
  );
}

/** Who has a card now, as its form says it under whom it is assigned to: nothing where nobody has it. */
export function HeldNow({ project, card }: { project: string; card: string }) {
  const holds = holdsOf(useHolding(project), card);
  if (holds.length === 0) return null;
  return (
    <p class="card-held-now" data-held-card={card}>
      <Holds holds={holds} />
    </p>
  );
}
