// A row's page (card 1114, decision 0022, the owner: "this should open as a new doc like in notion so I can write
// content inside the page of the entry"). As Notion's database rows are pages, every row of a table the factory keeps
// has a page of writing under its properties (`rowpage.ts`), kept in the row as its `page`: written in place in the
// client's page editor (blocks, `/`, pictures pasted in), saving itself as a page of a wiki does and written by several
// at once through the same doors (`topicheld.tsx`, `topiclive.tsx`, `PATCH /api/pages/{id}` by the row's id).
//
// It is drawn under the row's properties wherever the row opens: in the drawer beside its table, as a side peek, from
// its line or its Open (`records.tsx`), and as a page of its own in a tab (`RowTab`, `/<project>/<table>/<id>`),
// which the drawer's Open in new tab, and Ctrl or Cmd on Open, open. Whoever may not write the row reads it; a table
// whose rows only what keeps it writes (a pipeline's) offers its pages read only.

import { useEffect, useRef } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { covers } from '../holds.ts';
import { EMPTY_READ, EMPTY_WRITE, PAGE, pagedOf, rowTitle } from '../rowpage.ts';
import { signal } from '@preact/signals';
import { tableCalled } from '../called.ts';
import { collections, me, openTab, projectName } from '../store.ts';
import type { Tab } from '../tab.ts';
import { titleField } from '../table.ts';
import type { Row } from '../table.ts';
import { topicsApi } from '../topicsread.ts';
import { Empty, useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { One } from './records.tsx';
import { useKept } from './returned.tsx';
import { DocField } from './topicdoc.tsx';
import { EditingTools, HeldBy, useHolding } from './topicheld.tsx';
import type { Saver } from './topicheld.tsx';
import { LiveOf, useLive } from './topiclive.tsx';
import { LinkButton, PinButton, Titled } from './pagehead.tsx';
import { PageTop } from './pagetop.tsx';

/** Whether whoever reads may write the pages of `table`'s rows: as they may write its rows, and only by hand where they are. */
export function writesPages(table: Collection): boolean {
  const scopes = me.value?.principal.scopes ?? [];
  const takes = (table as { takes?: string | null }).takes;
  return pagedOf(table) === 'written' && covers(scopes, 'records:write') && (!takes || covers(scopes, takes));
}

/** The page of a row, under its properties: written in place by whoever may write the row, read by anybody else. */
export function RowPage({ table, row }: { table: Collection; row: Row }) {
  const writes = writesPages(table);
  // What the page says as the daemon keeps it: read with the row alone (a table's window never carries it).
  const [kept, setKept] = useKept<string | null>(`rowpage:${row.id}`, null);
  const read = () =>
    void api.record(row.id).then(
      (whole) => setKept(typeof whole.data[PAGE] === 'string' ? (whole.data[PAGE] as string) : ''),
      () => undefined,
    );
  useEffect(read, [row.id]);
  useEvents(['record.updated'], (event) => (event.data as { record?: unknown } | undefined)?.record === row.id && read(), [row.id]);
  const head = useRef<HTMLDivElement>(null);
  const saver: Saver = async (_name, text, base, sitting, leaving, live) => {
    const asked = { fields: { [PAGE]: text }, base: { [PAGE]: base }, sitting, ...(live === undefined ? {} : { live }) };
    try {
      const saved = await (leaving ? topicsApi.saveLeaving(row.id, asked) : topicsApi.save(row.id, asked));
      const now = (saved.page as unknown as { data?: Record<string, unknown> }).data?.[PAGE];
      return { text: typeof now === 'string' ? now : '', choose: saved.conflicts?.[PAGE] ?? null };
    } catch {
      return null;
    }
  };
  const held = useHolding(head, saver, writes);
  const together = useLive(row.id, writes, me.value?.actor ?? '');
  return (
    <HeldBy.Provider value={held.holding}>
      <LiveOf.Provider value={together.live}>
        <div class="topic-page row-page" data-row-page={row.id}>
          <div ref={head} class={classes('view-head topic-page-head row-page-head', held.writing && 'is-writing')} data-holds-top={held.writing ? '' : undefined}>
            {writes && <EditingTools held={held} />}
          </div>
          <section class="row-page-text" aria-label="Page">
            {kept !== null && <DocField name="page" record={row.id} saved={kept} editable={writes} empty={writes ? EMPTY_WRITE : EMPTY_READ} />}
          </section>
        </div>
      </LiveOf.Provider>
    </HeldBy.Provider>
  );
}

/** Opens a row as a page of its own, in a tab (`apart`: beside what is open, as Ctrl or Cmd on its Open asks). */
export function openRowTab(project: string, name: string, row: Row): void {
  const table = (collections.peek()[project] ?? []).find((one) => one.name === name);
  const called = titleField(table?.fields ?? []);
  openTab({ kind: 'row', project, name, id: row.id, title: rowTitle(called ? row.data[called.name] : null, row.id) });
}

/** What each row opened as a page of its own was last read as being called, by its id: what its tab says. */
const rowTitles = signal<Record<string, string>>({});

/** What a row's tab is called: what its row is called as last read here, or as it was opened. */
export function rowTabTitle(tab: Extract<Tab, { kind: 'row' }>): string {
  return rowTitles.value[tab.id] ?? tab.title ?? tab.id;
}

/** A row as a page of its own, in a tab: its title and its table at its head, then its form, properties and page, as its drawer has them. */
export function RowTab({ project, name, id }: { project: string; name: string; id: string }) {
  const [row, setRow] = useKept<Row | null | 'gone'>(`rowtab:${id}`, null);
  const read = () => void api.record(id).then(setRow, () => setRow('gone'));
  useEffect(read, [id]);
  useEvents(['record.updated', 'record.removed', 'record.restored'], (event) => (event.data as { record?: unknown } | undefined)?.record === id && read(), [id]);
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  const called = titleField(table?.fields ?? []);
  const title = row && row !== 'gone' ? rowTitle(called ? row.data[called.name] : null, id) : null;
  useEffect(() => {
    if (title && rowTitles.peek()[id] !== title) rowTitles.value = { ...rowTitles.peek(), [id]: title };
  }, [id, title]);
  if (row === 'gone') {
    return (
      <Empty title="There is no such row here">
        {id} is not a row of {name} that you may read: it was taken away, or was never there.
      </Empty>
    );
  }
  if (row === null) return null;
  const tab: Tab = { kind: 'row', project, name, id };
  return (
    <div class="row-tab">
      <PageTop
        class="row-tab-top"
        where={
          <Titled>
            <h1 class="row-tab-title">{title}</h1>
            <button type="button" class="ghost link row-tab-table" title={`Open ${tableOf(project, table, name)}`} onClick={() => openTab({ kind: 'table', project, name })}>
              {tableOf(project, table, name)}
            </button>
          </Titled>
        }
      >
        <LinkButton tab={tab} />
        <PinButton tab={tab} />
      </PageTop>
      <div class="view-body row-tab-body">
        <One project={project} name={name} row={row} />
      </div>
    </div>
  );
}

/** What a row's table is called beside its title: its project's name and the table's, as its page says them. */
const tableOf = (project: string, table: Collection | undefined, name: string) => `${projectName(project)} ${table ? tableCalled(table) : name}`;
