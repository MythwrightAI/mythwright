// A card's conversation with agents, over what was said on it: who is
// writing an answer there just now, in the line a channel says it in
// (`typing.tsx`), and which agents follow what is said on it, each with a
// way to tell it to stop, which says so on the card as anybody would
// (`@<agent> stop`). Who follows is read from the daemon when the card
// opens and again as a line of its history is written, the last reading
// asked for being the one kept.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import { followLine, stopping, typingOn } from '../cardtalk.ts';
import type { Talking } from '../cardtalk.ts';
import { coalesce } from '../events.ts';
import { attempt, working } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { Typing } from './typing.tsx';

/** What the daemon says of a card's conversation: read when it opens, and again as a line of its history is written or it moves, the last reading asked for being the one kept. */
export function useTalking(id: string): Talking | null {
  const [talking, setTalking] = useState<Talking | null>(null);
  const asked = useRef(0);
  const read = useMemo(() => {
    const now = () => {
      const mine = (asked.current += 1);
      void call<Talking>('GET', `/board/items/${encodeURIComponent(id)}/talking`).then(
        (got) => mine === asked.current && setTalking(got),
        () => mine === asked.current && setTalking((before) => before),
      );
    };
    return { now, soon: coalesce(now, 200) };
  }, [id]);
  useEffect(() => read.now(), [read]);
  useEvents(['collection.history', 'comment.*', 'board.item.moved'], (event) => (event.data?.record === id || event.data?.id === id) && read.soon(), [id, read], read.soon);
  return talking;
}

export function CardTalk({ id, may, onSaid }: { id: string; may: boolean; onSaid: () => void }) {
  const talking = useTalking(id);
  const says = followLine(talking);
  const stop = async (agent: string) => {
    if (await attempt(() => api.say(id, stopping(agent), false))) onSaid();
  };
  return (
    <div class="card-talk">
      <Typing names={typingOn(working.value, id)} />
      {says && (
        <p class="faint card-following" aria-label="Who follows this card">
          {says}
          {may &&
            talking!.following.map((agent) => (
              <button key={agent} type="button" class="ghost link card-unfollow" title={`Says ${stopping(agent)} on the card, and ${agent} answers here only where it is named`} onClick={() => stop(agent)}>
                Stop {agent}
              </button>
            ))}
        </p>
      )}
    </div>
  );
}
