// What a file's page hands the right of its head (`pagehead.tsx`), where
// it is no document: a document has a topic's top row and drawer
// (`docpage.tsx`), whose Details offers what is here through
// `useFileDoings`.
//
// When it was last changed is the file's own time, as the project's list
// of files says it. Who changed it is said only for a document of a
// library, from its history, and only where a line was written as the
// file was: what another program does to a file is not kept, since nobody
// saw who did it.
//
// The gear holds what can be done with the file through the daemon as it
// is: a copy made beside it, a copy saved from the browser, its path, and,
// for whoever may write the project's files, the file taken off the disk
// behind a question. Nothing moves or renames a file here: a document is
// known by where it is, and what was said on it would be left behind.

import { useEffect, useState } from 'preact/hooks';
import { api, shown } from '../api.ts';
import type { Collection } from '../api.ts';
import { edited as editedOf, lastOf } from '../edited.ts';
import type { Edited, Last } from '../edited.ts';
import { covers } from '../holds.ts';
import { forgetThing } from '../latelykept.ts';
import { forgetTab } from '../tabsof.ts';
import { attempt, closeTab, drawer, me, openTab, tabKey, trees } from '../store.ts';
import { pageOfDrawer } from './pagetop.tsx';
import type { Tab } from '../tab.ts';
import { Modal, useEvents } from '../ui.tsx';
import { saidDeleted } from './trash.tsx';
import { attachingOf, attachingSaid } from '../unattached.ts';
import { copyOf } from '../util.ts';
import { copy, PageActs } from './pagehead.tsx';
import type { Lines } from './pagehead.tsx';
import { signs } from './signs.tsx';

/** When a file was last written, and by whom where it is the document `record` and its history says. */
export function useFileEdited(project: string, path: string, record: string | null): Edited | null {
  const [read, setRead] = useState<Last | null>(null);
  const [heard, setHeard] = useState<Last | null>(null);
  useEffect(() => {
    setRead(null);
    setHeard(null);
    if (!record) return;
    let stale = false;
    // Whoever may not read its history is told nothing of who: when is still said.
    void api.history(record).then(
      (lines) => !stale && setRead(lastOf(lines)),
      () => {},
    );
    return () => {
      stale = true;
    };
  }, [record]);
  useEvents(
    ['collection.history'],
    (event) => {
      if (record && event.data?.record === record && typeof event.data?.who === 'string') setHeard({ who: event.data.who, ts: event.ts });
    },
    [record],
  );
  const entry = (trees.value[project] ?? []).find((one) => one.path === path);
  return editedOf([entry?.modified], [read, heard]);
}

interface Props {
  project: string;
  path: string;
  /** It is text: what it says can be read here, and so copied. */
  text?: boolean;
  /** It holds changes nobody saved. */
  dirty?: boolean;
}

/**
 * What can be done with a file through the daemon as it is: a copy made beside it (of what is saved: `before` saves
 * first, where something saves it), a copy saved from the browser, and, for whoever may write the project's files
 * (`may`), the file taken off the disk behind a question (`asked`, which the page draws), which says which messages attach it.
 */
export function useFileDoings(project: string, path: string, of: { library: Collection; record: string } | null, before?: () => Promise<boolean>) {
  const tab: Tab = { kind: 'file', project, path };
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  // Which messages attach it, said in the question before it is moved (card 1067): each says it is in the Trash from then on.
  const [attached, setAttached] = useState<string | null>(null);
  useEffect(() => {
    setAttached(null);
    if (!asking) return;
    let stale = false;
    attachingOf(project, path).then(
      (found) => !stale && setAttached(attachingSaid(found.attached, found.unread)),
      () => {},
    );
    return () => {
      stale = true;
    };
  }, [asking, project, path]);
  const name = path.split('/').pop() ?? path;
  // What the daemon asks of whoever writes or deletes a project's file.
  const may = covers(me.value?.principal.scopes ?? [], 'projects:write');
  const duplicate = async () => {
    if (before && !(await before())) return;
    // What is there now, asked for and not what the page last listed: a copy never goes where a file is.
    const [content, there] = [await attempt(() => api.readFile(project, path)), await attempt(() => api.tree(project))];
    if (content === undefined || there === undefined) return;
    const made = copyOf(path, there.map((one) => one.path));
    if ((await attempt(() => api.writeFile(project, made, content))) !== undefined) openTab({ kind: 'file', project, path: made });
  };
  const save = () => {
    const link = document.createElement('a');
    link.href = shown(`/api/projects/${encodeURIComponent(project)}/raw?path=${encodeURIComponent(path)}`);
    link.download = name;
    link.click();
  };
  const remove = async () => {
    setBusy(true);
    const gone = await attempt(() => api.removeFile(project, path));
    setBusy(false);
    if (gone === undefined) return;
    setAsking(false);
    // Into the Trash, with Undo, which puts it back at its path.
    saidDeleted(gone as { trash?: string; kept?: number | null }, name);
    // Its drawer, where it was deleted from there, goes with it.
    if (pageOfDrawer(drawer.peek()) === tabKey(tab)) drawer.value = null;
    // It is known to be gone here and now: what this browser kept of it goes with it, and its tab, here and among the tabs of every other workspace.
    forgetThing(tab);
    forgetTab(tabKey(tab));
    closeTab(tabKey(tab), true);
  };
  const asked = asking && (
    <Modal onClose={() => setAsking(false)}>
      <h2>Move {name} to the Trash?</h2>
      <div class="stack">
        <p style="margin:0">
          <code>{path}</code> leaves the project's folder, for everyone, and is kept in the Trash until it goes for good. It is given back from there, to
          where it was.
          {of && ' What was said on it is kept with it.'}
        </p>
        {attached && (
          <p class="file-attached-said" style="margin:0">
            {attached}
          </p>
        )}
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={() => setAsking(false)}>
            Cancel
          </button>
          <button class="danger" type="button" disabled={busy} onClick={() => void remove()}>
            Move to Trash
          </button>
        </div>
      </div>
    </Modal>
  );
  return { may, duplicate, save, ask: () => setAsking(true), asked };
}

export function FileActs({ project, path, text = false, dirty = false }: Props) {
  const tab: Tab = { kind: 'file', project, path };
  const edited = useFileEdited(project, path, null);
  const { may, duplicate, save, ask, asked } = useFileDoings(project, path, null);
  const lines = (): Lines => {
    const all: Lines = [];
    if (text && may) all.push({ label: 'Duplicate', mark: signs.copy(), closed: dirty ? 'Save it first: a copy is made of what is saved.' : undefined, act: () => void duplicate() });
    all.push({ label: 'Save a copy', mark: signs.down(), act: save }, { label: 'Copy path', mark: signs.path(), act: () => void copy(path, `Copied ${path}`) });
    if (may) all.push({ label: 'Delete this file…', mark: signs.bin(), look: 'grave', apart: true, act: ask });
    return all;
  };
  return (
    <>
      <PageActs tab={tab} edited={edited} menu={lines} last />
      {asked}
    </>
  );
}
