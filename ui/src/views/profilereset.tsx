// Another profile on this device started over, from Settings' list of
// them (`where.tsx`; card 634): asked twice, its name typed back and then
// yes, and the daemon does the rest (`POST /api/profiles/{name}/reset`):
// its factory stopped where it runs, and its data folder put aside, dated,
// beside where it was. Nothing is deleted. Offered to whoever manages this
// factory, for the others on the device and never this one.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { toast } from '../store.ts';
import { Modal } from '../ui.tsx';

/** The two questions, one after the other, and what came of it. */
export function StartOver({ name, onClose }: { name: string; onClose: () => void }) {
  const [typed, setTyped] = useState('');
  const [sure, setSure] = useState(false);
  const [busy, setBusy] = useState(false);
  const [wrong, setWrong] = useState<string | null>(null);
  const go = async () => {
    setBusy(true);
    try {
      const done = await api.resetProfile(name);
      toast(`${name} is started over: its data is at ${done.aside} now.`);
      onClose();
    } catch (err) {
      setWrong(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <Modal onClose={onClose}>
      <h2>Start {name} over?</h2>
      {!sure ? (
        <form
          class="stack"
          onSubmit={(event) => {
            event.preventDefault();
            if (typed.trim() === name) setSure(true);
          }}
        >
          <p>
            Its factory is stopped where it is running, and its data folder is put aside, dated, beside where it is: nothing is deleted. Its next start is a first start.
          </p>
          <label>
            Type {name} to go on
            <input value={typed} onInput={(event) => setTyped(event.currentTarget.value)} />
          </label>
          <div class="row" style="justify-content:flex-end">
            <button type="button" onClick={onClose}>
              Cancel
            </button>
            <button class="primary" type="submit" disabled={typed.trim() !== name}>
              Go on
            </button>
          </div>
        </form>
      ) : (
        <div class="stack">
          <p>Its accounts, resource groups, channels and agents go with it. Sure?</p>
          {wrong && (
            <p role="alert" class="error-text">
              {wrong}
            </p>
          )}
          <div class="row" style="justify-content:flex-end">
            <button type="button" onClick={onClose}>
              Cancel
            </button>
            <button class="primary danger" type="button" disabled={busy} onClick={() => void go()}>
              Yes, start {name} over
            </button>
          </div>
        </div>
      )}
    </Modal>
  );
}
