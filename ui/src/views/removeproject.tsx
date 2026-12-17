// Removing a project whole (card 1463), from its menu in the side panel, for whoever holds `projects:remove`: what
// goes is read from the daemon and said first (what runs for it, its agents, its channels, its tables and its
// board), and on yes it is all taken away together: what runs stopped, its agents taken away, its channels archived
// and the project put in the Trash, from where Undo or the Trash gives it back as one. Its folder stays on the disk.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Project } from '../api.ts';
import { attempt } from '../store.ts';
import { Modal } from '../ui.tsx';
import { saidDeleted } from './trash.tsx';
import { goingLines, removing, type Going } from '../removing.ts';

/** Asked before a project is removed whole: what goes, then Remove. */
export function RemoveProject({ project, onClose }: { project: Project; onClose: () => void }) {
  const [going, setGoing] = useState<Going | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => void attempt(() => call<Going>('GET', removing(project.id))).then((read) => (read ? setGoing(read) : onClose())), [project.id]);
  const away = async () => {
    setBusy(true);
    const gone = await attempt(() => call<{ trash?: string | null; kept?: number | null }>('POST', removing(project.id), {}));
    setBusy(false);
    if (gone === undefined) return;
    onClose();
    saidDeleted(gone, project.name);
  };
  const lines = going ? goingLines(going) : [];
  return (
    <Modal onClose={onClose}>
      <h2>Remove {project.name}?</h2>
      <div class="stack">
        <p style="margin:0" class="trash-asked">
          Everything of it goes, for everyone: what runs for it is stopped, its agents are taken away and its channels archived. It goes into the Trash, and given back from there it all comes back. Its files stay where they are on the disk.
        </p>
        {going && lines.length > 0 && (
          <ul class="removing-goes" style="margin:0">
            {lines.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        )}
        {going && lines.length === 0 && <p class="muted" style="margin:0">Nothing runs for it, and it has no agents, channels or tables.</p>}
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="danger" type="button" disabled={busy || !going} onClick={() => void away()}>
            Remove
          </button>
        </div>
      </div>
    </Modal>
  );
}
