// What is under a project's board, table, library or mockups in the side
// panel once it is unfolded: its first rows, each a line that opens it, as
// a database's pages are under it in Notion's sidebar.
//
// They are read the first time the line is unfolded, a window of so many
// (`FIRST_ROWS`), and again as the table's records change while the line
// is unfolded; the rest are on the thing's own page, which the last line
// opens. What was read is kept for the page, so that Expand all can unfold
// what was read and ask for nothing (`thingsUnfolded`).

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { useEffect } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { coalesce } from '../events.ts';
import { fileOf } from '../library.ts';
import { FIRST_ROWS, MORE_ROWS, NOTHING_INSIDE, rowMark } from '../linemarks.ts';
import { rowsApi } from '../rowsapi.ts';
import { active, collections, openTab, showCard, tabKey } from '../store.ts';
import type { Tab } from '../store.ts';
import { RENAMING, knownBy, renames } from '../table.ts';
import type { Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { Line } from './navtree.tsx';
import { openRow } from './records.tsx';

/** A thing's first rows as read, and whether it has more; `null` until they are read. */
interface First {
  rows: Signal<{ rows: Row[]; more: boolean } | null>;
  read: () => void;
}
const kept = new Map<string, First>();

/** The first rows of the table `name` of `project`, kept for the page: read the first time they are asked for. */
export function firstRowsOf(project: string, name: string): First {
  const key = `${project}/${name}`;
  let one = kept.get(key);
  if (!one) {
    const rows = signal<{ rows: Row[]; more: boolean } | null>(null);
    one = {
      rows,
      read: coalesce(
        () =>
          void rowsApi.window(project, name, { limit: FIRST_ROWS }).then(
            (answer) => (rows.value = { rows: answer.rows, more: answer.after !== null }),
            // One that cannot be read is drawn as holding nothing, as a tree of tables draws one.
            () => (rows.value = { rows: [], more: false }),
          ),
        60,
      ),
    };
    kept.set(key, one);
  }
  return one;
}

/** How many rows were read of the table `name` on this page: none where they were not read. */
export function rowsRead(project: string, name: string): number | null {
  return kept.get(`${project}/${name}`)?.rows.value?.rows.length ?? null;
}

/** What a row of `table` opens: a card on its board, a document as its file, mockups as their page, any other row its form over its table. */
export function opened(project: string, table: Collection, row: Row): { tab: Tab | null; press: () => void } {
  if (table.name === 'board') return { tab: null, press: () => showCard(row.id, project) };
  if (table.store === 'documents') {
    const tab: Tab = { kind: 'file', project, path: fileOf(table, row) };
    return { tab, press: () => openTab(tab) };
  }
  if (table.store === 'mockups') {
    const tab: Tab = { kind: 'mockups', project, name: table.name };
    return { tab: null, press: () => openTab(tab) };
  }
  return {
    tab: null,
    press: () => {
      openTab({ kind: 'table', project, name: table.name });
      openRow(project, table.name, row);
    },
  };
}

/** The first rows of a project's table, each a line, under the line of the thing it is; `more` is the thing's page, which holds the rest. */
export function ThingRows({ project, name, page }: { project: string; name: string; page: Tab }) {
  const held = firstRowsOf(project, name);
  useEffect(() => held.read(), [held]);
  useEvents(RENAMING, (event) => renames(event, project, [name]) && held.read(), [project, name, held]);
  const read = held.rows.value;
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (read === null || !table) return <span class="nav-note inside">Reading…</span>;
  if (read.rows.length === 0) return <span class="nav-note inside">{NOTHING_INSIDE}</span>;
  return (
    <>
      {read.rows.map((row) => {
        const { tab, press } = opened(project, table, row);
        return (
          <Line
            key={row.id}
            mark={rowMark(table.store)}
            label={knownBy(row, table.fields)}
            press={press}
            current={tab !== null && active.value === tabKey(tab)}
            named={{ 'data-row': row.id }}
          />
        );
      })}
      {read.more && <Line mark={{ sign: 'more' }} label={MORE_ROWS} title="Open it, where all of them are" press={() => openTab(page)} />}
    </>
  );
}
