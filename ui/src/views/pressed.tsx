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

import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { buttonCalled, buttonsOf, doneSaid, facing, GEAR, opening, press, pressOf, shownAs } from '../buttons.ts';
import type { Button } from '../buttons.ts';
import { iconSet, wantIcons } from '../iconset.ts';
import { fileName } from '../machinefile.ts';
import { drawer, openTab, projects, toast } from '../store.ts';
import { addressOf } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { heading, said, titleField } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { classes } from '../util.ts';
import { rowLink } from '../address.ts';
import { MachineFile } from './machinefile.tsx';
import { FieldMark, IconDrawing } from './mark.tsx';
import { openRow, showRow } from './records.tsx';
import { openNamed } from './relation.tsx';
import { signs } from './signs.tsx';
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
export const listPressed = new Map<string, (field: Field, row: Row, which: number) => Promise<void>>();

/** Does what a press of `field` for `row` does: of a column of several buttons, the `which`th, counted from 1. */
export async function pressed(field: Field, row: Row, at: Pressing, which = 1): Promise<void> {
  const listed = listPressed.get(`${at.project}/${at.name}`);
  if (listed) return listed(field, row, which);
  const button = pressOf(field, which);
  const called = buttonCalled(field, which);
  if (button.do) {
    try {
      const done = await press(row.id, field.name, which);
      toast(doneSaid(button, done.did, called));
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    }
    return;
  }
  const what = opening(field, row.data, at.fields, at.project, projects.value, which);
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

/**
 * The buttons of a row's cell, or beside a field in its form: side by side in the order the column says, each drawn as
 * its words, its icon, or both (card 882), and each called by its words for whoever points at it or hears it read out.
 */
export function ButtonCell({ field, row, at, class: more }: { field: Field; row: Row; at: Pressing; class?: string }) {
  const all = buttonsOf(field);
  return (
    <span class={classes('row-buttons', all.length > 1 && 'several')} role={all.length > 1 ? 'group' : undefined} aria-label={all.length > 1 ? heading(field) : undefined}>
      {all.map((button, at_) => (
        <RowButton key={at_} field={field} button={button} which={at_ + 1} row={row} at={at} class={more} />
      ))}
    </span>
  );
}

/** One button of a cell. */
function RowButton({ field, button: own, which, row, at, class: more }: { field: Field; button: Button; which: number; row: Row; at: Pressing; class?: string }) {
  const [busy, setBusy] = useState(false);
  // The face it shows for this row: its own, or its other where the row says so (a Pause that reads Resume).
  const button = facing(own, row.data);
  const called = button.label?.trim() || buttonCalled(field, which);
  const of = calledOf(row, at.fields);
  const shows = shownAs(button);
  // A column of one button of words with no icon of its own is drawn with the column's icon, as it always was.
  const columns = buttonsOf(field).length === 1 && !button.icon && iconOf(field);
  return (
    <button
      type="button"
      class={classes('row-button', shows === 'icon' && 'row-button-icon', more)}
      data-shows={shows}
      aria-label={`${called}, for ${of}`}
      title={button.do ? `${called}: done for ${of}, as you` : `${called}: opens for ${of}`}
      disabled={busy}
      onClick={(event) => {
        event.stopPropagation();
        setBusy(true);
        void pressed(field, row, at, which).finally(() => setBusy(false));
      }}
    >
      {shows !== 'words' && button.icon ? <ButtonIcon name={button.icon} /> : columns && <FieldMark field={field} />}
      {shows !== 'icon' && <span class="row-button-words">{called}</span>}
    </button>
  );
}

/** A button's icon by its name, drawn from the set once it is read; a dot where the set has no such icon. */
export function ButtonIcon({ name, size = 15 }: { name: string; size?: number }) {
  useEffect(() => wantIcons(), []);
  // The client's own gear, which a pipeline's details are opened by (card 1100), is no icon of the set.
  if (name === GEAR) return signs.gear();
  const nodes = iconSet.value?.[name]?.[0] ?? null;
  return nodes ? <IconDrawing name={name} nodes={nodes} size={size} /> : <span class="row-button-dot" aria-hidden="true" />;
}
