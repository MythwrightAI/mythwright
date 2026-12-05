// Under a conversation's last comment, how the agents asked there stand
// (`replying.ts`): waiting its turn; answering, with a moving mark and how
// long so far; nothing once it has answered; why it could not, with Try
// again, which asks it again in the same words. And where the last thing
// said names agents none of whom will answer, that at once. Drawn under a
// card in a topic's margin and in its drawer's Comments, under a card's
// comments and at the foot of a channel's thread.

import { useEffect, useState } from 'preact/hooks';
import { noneWillAnswer, standing } from '../replying.ts';
import { letGo, replying } from '../replyingkept.ts';
import { agents } from '../store.ts';
import { useAwayRef } from '../away.ts';

/**
 * `thread`: the conversation, as a turn says it; `last`: the last thing said there by a person, whose names say who
 * is asked; `again`: says `words` there again, which asks the agents it names again.
 */
export function TurnsUnder({
  thread,
  last,
  again,
  typingSays,
}: {
  thread: string;
  last?: string | null;
  again?: (words: string) => Promise<unknown>;
  /** Where a line of its own already says who is writing (a channel's thread): answering is said there, and not again here. */
  typingSays?: boolean;
}) {
  const here = replying.value.filter((one) => one.thread === thread && !(typingSays && one.stage === 'answering'));
  // How long so far, said again each second while one is answering: a clock of the page's own, which asks nothing.
  const [now, setNow] = useState(() => Date.now());
  const awayRef = useAwayRef();
  const answering = here.some((one) => one.stage === 'answering');
  useEffect(() => {
    if (!answering) return;
    setNow(Date.now());
    const tick = window.setInterval(() => awayRef.current || setNow(Date.now()), 1000);
    return () => window.clearInterval(tick);
  }, [answering]);
  const silent = here.length === 0 && last ? noneWillAnswer(last, agents.value) : null;
  if (here.length === 0 && !silent) return null;
  return (
    <div class="turns-under" role="status" aria-live="polite">
      {here.map((one) => (
        <p key={one.turn} class={`turn-under is-${one.stage}`} data-slot={one.slot}>
          {one.stage === 'answering' && <span class="turn-under-mark" aria-hidden="true" />}
          <span class="turn-under-said">{standing(one, Math.max(now, one.since))}</span>
          {one.stage === 'failed' && again && last && (
            <button
              type="button"
              class="ghost link turn-under-again"
              onMouseDown={(event) => event.stopPropagation()}
              onClick={() => {
                letGo(thread, one.slot);
                void again(last);
              }}
            >
              Try again
            </button>
          )}
        </p>
      ))}
      {silent && <p class="turn-under is-silent">{silent}</p>}
    </div>
  );
}
