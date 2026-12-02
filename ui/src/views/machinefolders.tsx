// The folders of this machine whose files a table opens in a tab of its
// own, and who reads each: the factory's setting, in Settings, for whoever
// manages the factory (`hosting::machine`). Adding one, or changing who
// reads it, shows a place of the machine to people who did not see it, so
// the daemon asks for elevated access, which `call` asks the person to
// confirm (`elevate.ts`); taking one off asks nothing more.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { type Folder, allowFolder, folders, forgetFolder, readerSaid } from '../machinefile.ts';
import { attempt, toast } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** Who may be said to read a folder, besides the groups there are: whoever manages the factory, and whoever reads tables. */
const READERS: [string, string][] = [
  ['admin', 'Whoever manages the factory'],
  ['records:read', 'Everybody who reads tables'],
];

export function FoldersPanel() {
  const [all, setAll] = useState<Folder[] | null>(null);
  const [groups, setGroups] = useState<{ id: string; name: string }[]>([]);
  const [folder, setFolder] = useState('');
  const [reader, setReader] = useState('admin');
  const read = () => {
    void folders()
      .then((answer) => setAll(answer.folders))
      .catch(() => setAll([]));
    void call<{ groups: { id: string; name: string }[] }>('GET', '/groups')
      .then((answer) => setGroups(answer.groups))
      .catch(() => {});
  };
  useEffect(read, []);
  useEvents('system.folders', read, []);
  if (all === null) return null;
  const said = (answer: { folders: Folder[] } | undefined, words: string) => {
    if (!answer) return;
    setAll(answer.folders);
    toast(words);
  };
  const choices = [...READERS, ...groups.map((one): [string, string] => [`group:${one.id}`, `The members of ${one.name}`])];
  return (
    <div class="panel folders-setting">
      <div class="panel-head">
        <h2>Files of this machine</h2>
        <span class="muted grow">folders whose files a table's column opens in a tab, and who reads each</span>
      </div>
      <div class="stack" style="gap:10px;padding:12px 16px">
        {all.length === 0 ? (
          <span class="muted">No folder's files are read yet. A file a table names anywhere else says where to add its folder.</span>
        ) : (
          <ul class="folders-list" aria-label="Folders whose files are read">
            {all.map((one) => (
              <li key={one.folder} class="row folders-line" style="gap:8px;flex-wrap:wrap">
                <code class="grow" style="overflow-wrap:anywhere;min-width:0">{one.folder}</code>
                <span class="muted">read by {readerSaid(one.reader, groups)}</span>
                <button type="button" aria-label={`Remove ${one.folder}`} onClick={async () => said(await attempt(() => forgetFolder(one.folder)), 'Its files are read no more.')}>
                  Remove
                </button>
              </li>
            ))}
          </ul>
        )}
        <form
          class="row"
          style="flex-wrap:wrap;gap:8px"
          onSubmit={async (event) => {
            event.preventDefault();
            const answer = await attempt(() => allowFolder(folder.trim(), reader));
            if (answer) setFolder('');
            said(answer, 'Its files are read from tables now.');
          }}
        >
          <input aria-label="Folder whose files are read" style="flex:1 1 16rem;min-width:0" placeholder="/home/you/runs" value={folder} onInput={(event) => setFolder(event.currentTarget.value)} />
          <select aria-label="Who reads its files" value={reader} onChange={(event) => setReader(event.currentTarget.value)}>
            {choices.map(([value, words]) => (
              <option key={value} value={value}>
                {words}
              </option>
            ))}
          </select>
          <button type="submit" disabled={!folder.trim()}>
            Add folder
          </button>
        </form>
        <span class="faint">Nothing outside these folders is read, nor anything through a link that leads out of one. Adding a folder asks you to confirm it's you.</span>
      </div>
    </div>
  );
}
