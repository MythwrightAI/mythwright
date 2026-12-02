// What stopping an agent asks where something waits for it
// (`agentstop.ts`): fail it, keep it until the agent is back, or hand it
// to another of its role. What is sent is that word (`DELETE
// /api/agents/<name>?queue=`), and what the daemon refuses is said in its
// sentence, with the question staying.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Slot } from '../api.ts';
import { WAYS, firstWay, stoppedSaid, waySaid, type Way } from '../agentstop.ts';
import { refreshAgents, toast } from '../store.ts';
import { Modal } from '../ui.tsx';

export function StopAgent({ slot, waits, onClose }: { slot: Slot; waits: number; onClose: () => void }) {
  const [way, setWay] = useState<Way>(firstWay(slot.on_stop));
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const stop = async (event: Event) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      const answer = (await api.stopAgent(slot.name, way)) as Parameters<typeof stoppedSaid>[1];
      await refreshAgents();
      toast(stoppedSaid(slot.name, answer ?? {}));
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <Modal onClose={onClose}>
      <form class="stack agent-stop" data-agent={slot.name} onSubmit={(event) => void stop(event)}>
        <h2>Stop {slot.name}</h2>
        <p class="faint">
          {waits === 1 ? 'One thing waits' : `${waits} things wait`} for it. What it is doing now is stopped where it is.
        </p>
        <fieldset class="stack">
          <legend>What waits for it</legend>
          {WAYS.map((one) => (
            <label key={one} class="row">
              <input type="radio" name="queue" value={one} checked={way === one} onChange={() => setWay(one)} />
              {waySaid(one, waits)}
            </label>
          ))}
        </fieldset>
        {error && <p class="error-text">{error}</p>}
        <div class="row modal-foot">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" class="primary" disabled={busy}>
            Stop it
          </button>
        </div>
      </form>
    </Modal>
  );
}
