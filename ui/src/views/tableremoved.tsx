// What removes a table, a library or mockups of a project into the Trash,
// whole (`tableremoved.ts`): Remove… on its menu in the side panel and on a
// library's in the Pages panel, and Remove table… in a table's settings,
// each behind one question, drawn once by the frame, that says what goes
// into the Trash with it and how it comes back. Done, its tabs close and
// "Moved to Trash" is said with Undo, which gives it back. What the daemon
// refuses (something keeps it) is said in its own sentence in the
// question, which stays.

import { signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Collection } from '../api.ts';
import { tableCalled } from '../called.ts';
import { closeTab, collections, me, projectName, tabs } from '../store.ts';
import { tabKey } from '../tab.ts';
import { trashed } from '../trash.ts';
import { kindOf, mayRemove, removalAsked } from '../tableremoved.ts';
import { Modal } from '../ui.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';
import { saidDeleted } from './trash.tsx';

/** The table being asked about, until the question is answered or put away. */
const removing = signal<{ project: string; name: string } | null>(null);

const tableOf = (project: string, name: string): Collection | undefined => (collections.value[project] ?? []).find((one) => one.name === name);

/** The line of a menu that removes `name` of `project`, for whoever may: `label` as the menu says it. */
export function removeLine(project: string, name: string, label = 'Remove…'): Offered[] {
  const table = tableOf(project, name);
  if (!table || !mayRemove(me.value?.principal.scopes ?? [], table)) return [];
  return [{ label, mark: signs.bin(), look: 'grave', apart: true, act: () => (removing.value = { project, name }) }];
}

/** The line of a table's settings that removes it: called by what it is. */
export function removeDetail(table: Collection): Offered[] {
  return removeLine(table.project, table.name, `Remove ${kindOf(table)}…`);
}

/** What is being asked, while it is: drawn once, by the frame. */
export function TableRemoveAsked() {
  const now = removing.value;
  if (!now) return null;
  return <Removing key={`${now.project}/${now.name}`} project={now.project} name={now.name} onClose={() => (removing.value = null)} />;
}

/** What the daemon said, as a page says it: without the marks a terminal reads commands by. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

function Removing({ project, name, onClose }: { project: string; name: string; onClose: () => void }) {
  const [days, setDays] = useState<number | null | undefined>(undefined);
  const [busy, setBusy] = useState(false);
  const [wrong, setWrong] = useState<string | null>(null);
  useEffect(() => void trashed().then((read) => setDays(read.days), () => setDays(30)), []);
  const table = tableOf(project, name);
  if (!table) return null;
  const called = tableCalled(table);
  const asked = removalAsked(table, called, projectName(project), days);
  const remove = async () => {
    setBusy(true);
    setWrong(null);
    try {
      const gone = await call<{ trash?: string | null; kept?: number | null }>('DELETE', `/collections/${encodeURIComponent(project)}/${encodeURIComponent(name)}`);
      onClose();
      // Its tabs have nothing to show now.
      for (const tab of tabs.value) if ((tab.kind === 'table' || tab.kind === 'library' || tab.kind === 'mockups') && tab.project === project && tab.name === name) closeTab(tabKey(tab), true);
      saidDeleted(gone, called);
    } catch (refused) {
      setBusy(false);
      setWrong(said(refused));
    }
  };
  return (
    <Modal onClose={onClose}>
      <div class="stack table-remove-asked" data-table={name}>
        <h2>{asked.heading}</h2>
        <p style="margin:0">{asked.says}</p>
        {wrong && (
          <p role="alert" class="kept-wrong">
            {wrong}
          </p>
        )}
        <div class="row modal-foot">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="button" class="danger" disabled={busy || days === undefined} onClick={() => void remove()}>
            {asked.button}
          </button>
        </div>
      </div>
    </Modal>
  );
}
