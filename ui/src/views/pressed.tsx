// A button of a table's row (`buttons.ts`), and what a press of it opens.
//
// A button that opens something opens it here: the row, what a relation
// names, a file, a web address; in the drawer, in place of the page (a
// browser's own tab, or the desktop window's tab), or in a new tab. A file of
// this machine is read raw in the drawer (`MachineFile`), under a row of
// views of what was pressed for (Log today; room for more), its end in view,
// found in, wrapped or not, copied, and followed as it is written; the
// drawer's open-out button opens it in a tab of its own. One that does
// something asks the daemon, which does it as whoever pressed it, and says
// what came of it in a toast.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { buttonCalled, doneSaid, opening, press, pressOf } from '../buttons.ts';
import { fileName } from '../machinefile.ts';
import { drawer, openTab, projects, toast } from '../store.ts';
import { addressOf } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { said, titleField } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { classes } from '../util.ts';
import { rowLink } from '../address.ts';
import { MachineFile } from './machinefile.tsx';
import { FieldMark } from './mark.tsx';
import { openRow, showRow } from './records.tsx';
import { openNamed } from './relation.tsx';
import { iconOf } from '../icons.ts';

/** Where a button is pressed: the table's project and name, and its fields. */
export interface Pressing {
  project: string;
  name: string;
  fields: Field[];
}

/** Opens an address in a new tab of the browser; where none can be opened (the desktop window), in place. */
function inNew(href: string | null, here: () => void): void {
  const opened = href ? window.open(href, '_blank', 'noopener') : null;
  if (!opened && !href?.startsWith('http')) here();
}

const own = (tab: Tab) => {
  const address = addressOf(tab);
  return address ? `${location.origin}${address}` : null;
};

/** What a row is called, for a drawer's title. */
const calledOf = (row: Row, fields: Field[]) => {
  const title = titleField(fields);
  return said(title && row.data[title.name]) || row.id;
};

/** A file of this machine in the drawer, under the views of what was pressed for. */
export function openLog(path: string, title: string): void {
  drawer.value = {
    title,
    body: () => <Pressed key={path} path={path} />,
    page: { tab: { kind: 'machine', path } },
  };
}

/** What a button opens in the drawer: a row of views (Log, today), and the one chosen. */
function Pressed({ path }: { path: string }) {
  return (
    <div class="pressed">
      <div class="pressed-views" role="tablist" aria-label="Views of what was pressed for">
        <button type="button" role="tab" class="pressed-view" aria-selected="true" title={`${fileName(path)}, as it is written`}>
          Log
        </button>
      </div>
      <div class="pressed-body" role="tabpanel" aria-label="Log">
        <MachineFile path={path} drawn />
      </div>
    </div>
  );
}

/**
 * What a press of a button of a list the client draws itself (no table of the daemon's: the Pipelines page) does, by
 * the list's name in its project: set by the page that draws it, while it does.
 */
export const listPressed = new Map<string, (field: Field, row: Row) => Promise<void>>();

/** Does what a press of `field` for `row` does. */
export async function pressed(field: Field, row: Row, at: Pressing): Promise<void> {
  const listed = listPressed.get(`${at.project}/${at.name}`);
  if (listed) return listed(field, row);
  const button = pressOf(field);
  const called = buttonCalled(field);
  if (button.do) {
    try {
      const done = await press(row.id, field.name);
      toast(doneSaid(button, done.did, called));
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    }
    return;
  }
  const what = opening(field, row.data, at.fields, at.project, projects.value);
  const title = `${called} · ${calledOf(row, at.fields)}`;
  switch (what.open) {
    case 'nothing':
      return toast(what.why, true);
    case 'link':
      return what.in === 'same' ? void (location.href = what.href) : inNew(what.href, () => undefined);
    case 'machine': {
      const tab: Tab = { kind: 'machine', path: what.path };
      if (what.in === 'drawer') return openLog(what.path, title);
      return what.in === 'new' ? inNew(own(tab), () => openTab(tab)) : openTab(tab);
    }
    case 'tab':
      return what.in === 'new' ? inNew(own(what.tab), () => openTab(what.tab)) : openTab(what.tab);
    case 'named': {
      const [first] = what.ids;
      const plain = what.of !== 'board' && what.of !== '@pages';
      if (first && plain && what.in === 'drawer') {
        return void api.record(first).then(
          (one) => openRow(at.project, what.of, one),
          () => openNamed(at.project, what.of, first),
        );
      }
      if (first && plain && what.in === 'new') return inNew(rowLink(at.project, what.of, first), () => openNamed(at.project, what.of, first));
      return first ? openNamed(at.project, what.of, first) : undefined;
    }
    case 'row':
      if (what.in === 'drawer') return openRow(at.project, at.name, row);
      if (what.in === 'new') return inNew(rowLink(at.project, at.name, row.id), () => showRow(at.project, at.name, row.id));
      return showRow(at.project, at.name, row.id);
  }
}

/** A button in a row's cell, or beside a field in its form: its icon where it has one, and its words. */
export function ButtonCell({ field, row, at, class: more }: { field: Field; row: Row; at: Pressing; class?: string }) {
  const [busy, setBusy] = useState(false);
  const called = buttonCalled(field);
  const of = calledOf(row, at.fields);
  return (
    <button
      type="button"
      class={classes('row-button', more)}
      aria-label={`${called}, for ${of}`}
      title={pressOf(field).do ? `${called}: done for ${of}, as you` : `${called}: opens for ${of}`}
      disabled={busy}
      onClick={(event) => {
        event.stopPropagation();
        setBusy(true);
        void pressed(field, row, at).finally(() => setBusy(false));
      }}
    >
      {iconOf(field) && <FieldMark field={field} />}
      <span class="row-button-words">{called}</span>
    </button>
  );
}
