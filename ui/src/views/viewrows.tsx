// A project's table in the side panel, unfolded (card 929): its views, each a line with its layout's mark and its name
// that opens the table on it and unfolds into its rows; or, for a table with one view, its rows straight under it
// (`viewlines.ts` says why). A view's rows are read in that view's own filter and sort (`rowsApi.window` with the
// view), a window at a time: More… at the end reads the next, never every row at once. They are read the first time
// the view is unfolded, and again, as many as are shown, as the table's rows change while it is. What was kept open is
// kept as any line of the panel is (`turned`).

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { useEffect } from 'preact/hooks';
import { coalesce } from '../events.ts';
import { FIRST_ROWS, MORE_ROWS, NOTHING_INSIDE, rowMark, thingFold } from '../linemarks.ts';
import { rowsApi } from '../rowsapi.ts';
import { active, collections, openTab, tabKey } from '../store.ts';
import type { Tab } from '../store.ts';
import { RENAMING, knownBy, orderOffered, renames } from '../table.ts';
import type { Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import type { Sort } from '../table.ts';
import { NO_ROWS, viewLinesOf, viewsAreLines } from '../viewlines.ts';
import type { ViewLine } from '../viewlines.ts';
import { showView } from '../viewshown.ts';
import { LayoutMark } from './layouts.tsx';
import { Line } from './navtree.tsx';
import { opened } from './thingrows.tsx';

/** A view's rows as read so far, and where reading on begins (none at the end); `null` until the first window is read. */
interface Windowed {
  rows: Signal<{ rows: Row[]; after: string | null } | null>;
  read: () => void;
  more: () => void;
}
const kept = new Map<string, Windowed>();

const zone = () => Intl.DateTimeFormat().resolvedOptions().timeZone;

/** The rows of `view` (none: every row, as the table's own look) of the table `name`, in `sorts`, kept for the page. */
function windowOf(project: string, name: string, view: string | null, sorts: Sort[]): Windowed {
  const key = `${project}/${name}/${view ?? ''}/${JSON.stringify(sorts)}`;
  const sort = sorts.length > 0 ? sorts : null;
  let one = kept.get(key);
  if (one) return one;
  const rows = signal<{ rows: Row[]; after: string | null } | null>(null);
  // Read again, as many as are shown: what was read on with More… stays read.
  const read = coalesce(() => {
    const shown = Math.max(FIRST_ROWS, rows.peek()?.rows.length ?? 0);
    void rowsApi.window(project, name, { view, sort, zone: zone(), limit: shown }).then(
      (answer) => (rows.value = { rows: answer.rows, after: answer.after }),
      // One that cannot be read is drawn as holding nothing, as a table's rows always were here.
      () => (rows.value = { rows: [], after: null }),
    );
  }, 60);
  const more = () => {
    const now = rows.peek();
    if (!now?.after) return;
    void rowsApi.window(project, name, { view, sort, zone: zone(), limit: FIRST_ROWS, from: { after: now.after } }).then(
      (answer) => (rows.value = { rows: [...now.rows, ...answer.rows], after: answer.after }),
      () => undefined,
    );
  };
  one = { rows, read, more };
  kept.set(key, one);
  return one;
}

/** How many rows of the table `name` were read on this page, in any of its views: none where none were read (Expand all goes by it). */
export function viewsRead(project: string, name: string): number | null {
  const read = [...kept.entries()].filter(([key]) => key.startsWith(`${project}/${name}/`)).map(([, one]) => one.rows.peek());
  return read.some((one) => one !== null) ? read.reduce((all, one) => all + (one?.rows.length ?? 0), 0) : null;
}

/** A table's views under its line, or its rows where it has one view; `thing` is its line's key, `page` its page. */
export function TableViews({ project, name, thing, page }: { project: string; name: string; thing: string; page: Tab }) {
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (!table) return <span class="nav-note inside">Reading…</span>;
  const lines = viewLinesOf(table, name === 'board' ? 'board' : 'table', orderOffered());
  // Its rows straight under it: an empty table says what any empty line does.
  if (!viewsAreLines(lines)) return <ViewRows project={project} name={name} view={lines[0]?.read ?? null} sorts={lines[0]?.sorts ?? []} none={NOTHING_INSIDE} />;
  return (
    <>
      {lines.map((view) => (
        <ViewLineOf key={view.name} project={project} name={name} thing={thing} view={view} page={page} />
      ))}
    </>
  );
}

/** One view: pressed, the table opens on it; unfolded, its rows. */
function ViewLineOf({ project, name, thing, view, page }: { project: string; name: string; thing: string; view: ViewLine; page: Tab }) {
  return (
    <Line
      at={`${thingFold(project, thing)}:view:${view.name}`}
      mark={{ glyph: '' }}
      icon={<LayoutMark kind={view.kind as Parameters<typeof LayoutMark>[0]['kind']} />}
      label={view.label}
      title={view.own ? `${view.label}: your own view` : view.label}
      press={() => {
        showView(project, name, view.name);
        openTab(page);
      }}
      named={{ 'data-view': view.name }}
    >
      <ViewRows project={project} name={name} view={view.read} sorts={view.sorts} none={NO_ROWS} />
    </Line>
  );
}

/** A view's rows, a window at a time, each a line that opens it as it always did; More… reads the next window. */
function ViewRows({ project, name, view, sorts, none }: { project: string; name: string; view: string | null; sorts: Sort[]; none: string }) {
  const held = windowOf(project, name, view, sorts);
  useEffect(() => held.read(), [held]);
  useEvents(RENAMING, (event) => renames(event, project, [name]) && held.read(), [project, name, held]);
  const read = held.rows.value;
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (read === null || !table) return <span class="nav-note inside">Reading…</span>;
  if (read.rows.length === 0) return <span class="nav-note inside">{none}</span>;
  return (
    <>
      {read.rows.map((row) => {
        const { tab, press } = opened(project, table, row);
        return <Line key={row.id} mark={rowMark(table.store)} label={knownBy(row, table.fields)} press={press} current={tab !== null && active.value === tabKey(tab)} named={{ 'data-row': row.id }} />;
      })}
      {read.after !== null && <Line mark={{ sign: 'more' }} label={MORE_ROWS} title="The next rows of this view" press={held.more} named={{ 'data-more': '' }} />}
    </>
  );
}
