// Stop on an agent's turn in hand (card 715): offered on its line in a
// channel's list of agents at work (`agentspill.tsx`) and in its menu, where
// its Members and the Agents tab have it (`agentacts.tsx`), to whoever the
// daemon lets call it off (`turnstop.ts`). It asks first, in a dialog drawn
// once in the frame, and sends `POST /api/turns/{id}/stop`: what the agent
// is doing is stopped where it is, and it goes on to what waits for it.

import { signal } from '@preact/signals';
import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import { messages, threads } from '../said.ts';
import { me, toast, working } from '../store.ts';
import { askedFirst, calledOffSaid, mayCallOff } from '../turnstop.ts';
import { Modal } from '../ui.tsx';

/** The turn somebody pressed Stop on, until they say yes or no. */
const stopping = signal<{ agent: string; turn: string } | null>(null);

/** The turn `agent` has in hand, where whoever reads this may call it off: what Stop asks about. */
export function offeredStop(agent: string): (() => void) | null {
  const at = working.value[agent];
  const who = me.value;
  if (!at?.turn || !who) return null;
  const said = [...Object.values(messages.value), ...Object.values(threads.value)].flat();
  if (!mayCallOff(who.principal.scopes, who.actor, at.reply_to, said)) return null;
  const turn = at.turn;
  return () => (stopping.value = { agent, turn });
}

/** What is asked before a turn is called off, drawn once in the frame. */
export function TurnStopAsked() {
  const asked = stopping.value;
  return asked ? <StopTurn agent={asked.agent} turn={asked.turn} onClose={() => (stopping.value = null)} /> : null;
}

function StopTurn({ agent, turn, onClose }: { agent: string; turn: string; onClose: () => void }) {
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const stop = async (event: Event) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      await call<unknown>('POST', `/turns/${encodeURIComponent(turn)}/stop`, {});
      toast(calledOffSaid(agent));
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <Modal onClose={onClose} label={`Stop ${agent}'s turn`}>
      <form class="stack turn-stop" data-agent={agent} data-turn={turn} onSubmit={(event) => void stop(event)}>
        <h2>Stop {agent}'s turn?</h2>
        <p class="faint">{askedFirst(agent)}</p>
        {error && <p class="error-text">{error}</p>}
        <div class="row modal-foot">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" class="primary" disabled={busy}>
            Stop turn
          </button>
        </div>
      </form>
    </Modal>
  );
}
