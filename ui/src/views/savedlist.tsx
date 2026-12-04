// The Saved section of the API page: a project's saved requests by
// folder (`byFolder` in `saved.ts`), each opened into Try, where it is
// sent and what came back is kept. Read once for the project chosen, and
// again as a row of its `requests` is said to be made, changed or taken away.

import { signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { stream } from '../events.ts';
import { byFolder } from '../saved.ts';
import type { SavedRequest } from '../saved.ts';
import { projectName, projects } from '../store.ts';
import { firstProject } from './savedtry.tsx';
import { openSaved } from './tryroute.tsx';

/** Which project's saved requests the API page shows: chosen in its drawer's Settings (`apipage.tsx`); the first until then. */
export const savedIn = signal('');

/** The project whose saved requests are shown. */
export function savedShown(): string {
  return savedIn.value || firstProject();
}

export function SavedList() {
  const [saved, setSaved] = useState<SavedRequest[] | null>(null);
  const [trouble, setTrouble] = useState('');
  const shown = savedShown();
  useEffect(() => {
    if (!shown) return;
    let gone = false;
    const read = () =>
      void api.savedRequests(shown).then(
        (all) => {
          if (gone) return;
          setSaved(all);
          setTrouble('');
        },
        (err) => !gone && setTrouble(err instanceof Error ? err.message : String(err)),
      );
    read();
    const off = stream.on(['record.created', 'record.updated', 'record.removed'], (event) => {
      if (event.data.project === shown && event.data.collection === 'requests') read();
    });
    return () => {
      gone = true;
      off();
    };
  }, [shown]);
  if (projects.value.length === 0) return null;
  return (
    <section class="panel api-saved" aria-label="Saved requests" data-part="Saved">
      <div class="panel-head">
        <h2 class="grow">Saved</h2>
        {/* Which project's, chosen in the page's Settings (the gear). */}
        <span class="muted api-saved-in">in {projectName(shown)}</span>
      </div>
      {trouble && <p class="try-wrong">{trouble}</p>}
      {saved?.length === 0 && <p class="muted api-saved-none">Nothing saved in this resource group yet: Save in Try keeps a request here, in a folder.</p>}
      {saved &&
        byFolder(saved).map(([folder, all]) => (
          <div key={folder} class="api-folder" data-folder={folder}>
            <h3>{folder || 'In no folder'}</h3>
            <ul>
              {all.map((one) => (
                <li key={one.id}>
                  <button type="button" class="ghost api-saved-one" aria-label={`Open ${one.data.title}`} onClick={() => openSaved(one)}>
                    <span class={`try-method try-${one.data.method.toLowerCase()}`}>{one.data.method}</span>
                    <span>{one.data.title}</span>
                    <code class="faint">{one.data.path}</code>
                    {one.data.environment && <span class="faint">under {one.data.environment}</span>}
                  </button>
                </li>
              ))}
            </ul>
          </div>
        ))}
    </section>
  );
}
