// A table on a page (card 905, B2), drawn as the table's own page draws it (card 1316): an inline database is the
// database, as Notion has it, and every list of rows is one table. The block's view is one of the table's views, the
// same one its page shows at that tab: its columns in the table's order, the widths, filter, sort and colours the view
// says, its rows called what the table calls them (`2 tasks`), each cell as the page draws it, changed where the table
// is written by hand. Over it the table's title, a link that opens the table at that view; no frame round it but the
// table's own lines. Its text is the editor's Edit as text away (`write/drawn.ts`), never its head.
//
// A block that names a view shows that view, whichever its reader looks at on the table's page, and what they change of
// it there is a change of that view (theirs until saved for everybody, `drafts.ts`). A block that names only a layout
// shows the first of the table's views laid out so, as the table's page shows it at that tab; where the table has none,
// a view of the block's own, kept in this browser (`listviews.ts`), laid out as the block says.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { hrefOf, viewLink } from '../address.ts';
import { offered } from '../byhand.ts';
import { tableCalled } from '../called.ts';
import { isPrivate } from '../drafts.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { asksMore } from '../rowmaking.ts';
import { rowWords } from '../sits.ts';
import { agents, attempt, collections, projectName, refreshCollections } from '../store.ts';
import { bareOf } from '../tabled.ts';
import type { Tabled } from '../tabled.ts';
import { columns as columnsOf, titleField } from '../table.ts';
import type { Field, Layout, Named, Row, View } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { Laid, useViews } from './laid.tsx';
import { useNamed } from './others.ts';
import { showRow } from './records.tsx';
import { openMaking } from './rowmaking.tsx';
import type { Person } from './table.tsx';
import { opensInto, Within } from './within.tsx';

/** A table kept from whoever reads: nothing of its name or how many rows it has. */
export function Kept() {
  return (
    <p class="table-block-kept" role="note" data-table-block="kept">
      A table kept from you
    </p>
  );
}

/** The views a table's page offers at its tabs: its own look first where it keeps no view everybody sees (`useViews`). */
function tabsOf(table: Collection): View[] {
  return table.views.some((one) => !isPrivate(one)) ? table.views : [{ name: table.name, kind: 'table', by: null }, ...table.views];
}

/** The table `name` of `project`, read for a block: its declaration as the page has the project's tables, and its rows, read again as they change. */
export function TableOf({ project, name, block }: { project: string; name: string; block: Tabled }) {
  const tables = collections.value[project];
  useEffect(() => {
    if (!collections.peek()[project]) void refreshCollections(project);
  }, [project]);
  const [rows, setRows] = useState<Row[] | 'kept' | null>(null);
  const [asked, setAsked] = useState(0);
  useEffect(() => {
    let gone = false;
    api.records(project, name).then(
      (read) => gone || setRows(read),
      () => gone || setRows('kept'),
    );
    return () => {
      gone = true;
    };
  }, [project, name, asked]);
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === name && setAsked((n) => n + 1), [project, name]);
  const table = tables?.find((one) => one.name === name);
  if (rows === 'kept' || (tables && !table)) return <Kept />;
  if (!table || rows === null) return <p class="table-block-said faint">Reading the table…</p>;
  const tabs = tabsOf(table);
  if (block.view !== null && !tabs.some((one) => one.name === block.view)) {
    return (
      <p class="table-block-said faint" role="note">
        {`${tableCalled(table)} has no view called ${block.view}: name a saved view, or a layout.`}
      </p>
    );
  }
  const bare = bareOf(block.layout ?? 'table', table.fields.map((field) => ({ name: field.name, kind: field.kind, own: field.kind === 'records' && field.of.includes(name) })));
  // The view named, or the first of the table's laid out as the block says; else one of the block's own.
  const held = block.view ?? tabs.find((one) => one.kind === bare.kind)?.name ?? null;
  return <PageTable project={project} table={table} rows={rows} held={held} bare={{ name: 'On the page', kind: bare.kind, by: bare.by }} note={held === null ? bare.note : null} full={block.full} />;
}

function PageTable({ project, table, rows, held, bare, note, full }: { project: string; table: Collection; rows: Row[]; held: string | null; bare: View; note: string | null; full: boolean }) {
  const name = table.name;
  // A view of the block's own, where the table has none laid out as it says: kept in this browser.
  const list = useMemo(() => listTable(project, `page-table:${name}:${bare.name}`, table.fields, { ...bare }), [project, table, bare.kind, bare.by]);
  const views = useViews(project, held === null ? list : table, held === null ? list.name : name, held === null ? (bare.kind as Layout['kind']) : 'table', held === null ? KEPT_HERE : undefined, held ?? undefined);
  const fields: Field[] = columnsOf(table.fields, table.order_chosen);
  const people: Person[] = agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name }));
  // What its rows are called, as its page calls them (`records.tsx`).
  const what = rowWords(table, [project, projectName(project)]).one;
  const others = useNamed(project, table.fields, name);
  const named: Named = { ...others, [name]: { fields: table.fields, rows } };
  const hand = offered(table);
  const called = titleField(table.fields)?.name ?? 'title';
  const change = async (row: Row, field: Field, value: unknown) => void (await attempt(() => api.setRecord(row.id, { [field.name]: value })));
  const add = async (title: string | null) => {
    if (!title) return undefined;
    // Where every row has to say more than its title, it is made in the drawer, as on the table's page (card 1131).
    if (asksMore(table.fields, called)) return void openMaking(project, name, { [called]: title }, (row) => showRow(project, name, row.id));
    return (await attempt(() => api.addRecord(project, name, { [called]: title })))?.id;
  };
  const title = tableCalled(table);
  return (
    <section class={full ? 'table-block table-block-full' : 'table-block'} aria-label={title} data-table-block={name}>
      <div class="table-block-head">
        <a class="table-block-title" href={held === null ? hrefOf({ kind: 'table', project, name }) : viewLink(project, name, views.view.name)} title={`Open ${title}`}>
          {title}
        </a>
        {note && <span class="faint table-block-note">{note}</span>}
      </div>
      <div class="table-body">
        <Laid
          views={views}
          fields={fields}
          groups={table.groups}
          rows={rows}
          people={people}
          named={named}
          what={what}
          byHand={hand.changes}
          onChange={hand.changes ? change : undefined}
          onAdd={hand.adds ? add : undefined}
          onOpen={(row) => showRow(project, name, row.id)}
          // Each row opened into the rows that name it, each of those opened in place as in its own table (card 1185).
          within={opensInto(project, name) ? (row) => <Within project={project} name={name} id={row.id} /> : undefined}
        />
      </div>
    </section>
  );
}
