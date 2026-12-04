// Save as template… (card 870): an agent's settings as they stand, saved
// as a template of the application project that new agents start from.
// What it holds, its role, how much it may do and what it is told are
// saved; its program, model, channel and name are not, nor what lets its
// program past its wall. The daemon vouches for it as whoever saves it,
// who holds `agents:write` and all it gives, and refuses it otherwise in
// its sentence, with the question staying.

import { useState } from 'preact/hooks';
import type { Slot } from '../api.ts';
import { toast } from '../store.ts';
import { nameFor, saveFrom } from '../templates.ts';
import { Field, Modal } from '../ui.tsx';

export function SaveTemplate({ slot, onClose }: { slot: Slot; onClose: () => void }) {
  const [title, setTitle] = useState(slot.role ? `${slot.role[0]!.toUpperCase()}${slot.role.slice(1)}` : slot.name);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const name = nameFor(title);
  const save = async (event: Event) => {
    event.preventDefault();
    if (busy || !name) return;
    setBusy(true);
    setError('');
    try {
      const saved = await saveFrom(slot.name, name, title.trim());
      toast(`${saved.title} is a template now: new agents may start from it.`);
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <Modal onClose={onClose}>
      <form class="stack template-save" data-agent={slot.name} onSubmit={(event) => void save(event)}>
        <h2>Save {slot.name} as a template</h2>
        <p class="faint">
          What it holds, its role, how much it may do and what it is told become where new agents start. Its program, model and name are chosen each time an agent is added, and nothing that lets a program past its wall is saved.
        </p>
        <Field label="Offered as">
          <input value={title} onInput={(event) => setTitle(event.currentTarget.value)} aria-label="What the template is offered as" />
        </Field>
        {name && <p class="faint template-save-file">Saved as agents/{name}.toml of the application resource group.</p>}
        {error && <p class="error-text">{error}</p>}
        <div class="row modal-foot">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" class="primary" disabled={busy || !name}>
            Save template
          </button>
        </div>
      </form>
    </Modal>
  );
}
