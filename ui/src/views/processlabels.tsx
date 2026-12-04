// A process's labels where its details are read (the drawer opened from
// its row in Processes, or from its page's Details): each as a tag, with
// Remove beside it, and a label added by its word, for whoever may run
// blueprints (`PUT /api/processes/{id}/labels`). Its blueprint's labels
// may be removed from this one process too, and given back by adding
// them. What it holds after is what the daemon answers; the list and its
// details are read again as `instance.labelled` is said, never polled.

import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { covers } from '../holds.ts';
import { labelWord, relabelled } from '../processrows.ts';
import { attempt, me } from '../store.ts';
import { Tag } from './tag.tsx';

export function ProcessLabels({ id, labels }: { id: string; labels: string[] }) {
  const [now, setNow] = useState<string[] | null>(null);
  const [typed, setTyped] = useState('');
  const [busy, setBusy] = useState(false);
  // Read again (its labels changed, here or elsewhere), what was read stands over what was answered here.
  const said = labels.join('\n');
  useEffect(() => setNow(null), [said]);
  const shown = now ?? labels;
  const may = covers(me.value?.principal.scopes ?? [], 'blueprints:run');
  const change = async (next: string[]) => {
    const asked = relabelled(shown, next);
    if (asked.add.length === 0 && asked.remove.length === 0) return;
    setBusy(true);
    const done = await attempt(() => api.labelProcess(id, asked));
    setBusy(false);
    if (done) setNow(done.labels);
  };
  const word = labelWord(typed);
  return (
    <div class="process-labels" data-process={id}>
      {shown.length === 0 && <span class="faint">No labels.</span>}
      {shown.map((label) => (
        <span key={label} class="process-label" data-label={label}>
          <Tag of={label} />
          {may && (
            <button type="button" class="ghost process-label-remove" disabled={busy} aria-label={`Remove the label ${label}`} title={`Remove the label ${label}`} onClick={() => void change(shown.filter((one) => one !== label))}>
              ×
            </button>
          )}
        </span>
      ))}
      {may && (
        <form
          class="process-label-add"
          onSubmit={(event) => {
            event.preventDefault();
            if (!word) return;
            void change([...shown, word]).then(() => setTyped(''));
          }}
        >
          <input type="text" aria-label="Add a label" placeholder="Add a label" value={typed} onInput={(event) => setTyped(event.currentTarget.value)} />
          <button type="submit" class="ghost" disabled={busy || !word || shown.includes(word)}>
            Add
          </button>
        </form>
      )}
    </div>
  );
}
