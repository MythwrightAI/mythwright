// A page's blocks (card 905): a sub-page's block, drawn by the page's title as it is now whatever its words say
// (B1, `held.ts`); what is said when an edit takes one out of the body (the bar) and of a page whose block was
// taken out (the note, with its ×); and a table on the page (B2, `tabled.ts`), drawn by the one table view through
// whatever the reader may read of it, and a table kept from the reader as just that, with no name and no count.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { Collection } from '../api.ts';
import { hrefOf } from '../address.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { usePeople } from '../peopleknown.ts';
import { bareOf, formBlock, tabledBlock, tabledOf } from '../tabled.ts';
import type { Tabled } from '../tabled.ts';
import type { Layout, Row, View } from '../table.ts';
import { topics, wantTopics } from '../topicsread.ts';
import { useEvents } from '../ui.tsx';
import { Laid, useViews } from './laid.tsx';
import { FormSending } from './formfill.tsx';
import { readFormIn } from '../formsapi.ts';
import { mayChoose } from '../icons.ts';
import { me } from '../store.ts';
import { TopicIcon } from './pageicon.tsx';
import { showRow } from './records.tsx';
import { opensInto, Within } from './within.tsx';
import type { ComponentChildren } from 'preact';

/** The title of the page `id` as it is now, where it is read. */
export function titleNow(id: string): string | null {
  return topics.value.find((line) => line.id === id)?.title ?? null;
}

/** The sub-pages of `page` as the topics are read: each its id and title now. */
export function subPagesOf(page: string): { id: string; title: string }[] {
  // Read where they were not yet: a page's blocks are known by them.
  wantTopics();
  return topics.value.filter((line) => line.parent === page).map((line) => ({ id: line.id, title: line.title }));
}

/** A sub-page's block: the page's icon and its title as it is now, opening the page. */
export function PageBlock({ id }: { id: string }) {
  useEffect(wantTopics, []);
  const title = titleNow(id) ?? 'Untitled';
  return (
    <a class="page-block" href={hrefOf({ kind: 'topic', id, title })} data-topic={id} data-page-block="">
      <span class="page-block-icon" aria-hidden="true">
        <TopicIcon id={id} size={16} />
      </span>
      <span class="page-block-title">{title}</span>
    </a>
  );
}

/** Said where an edit here took sub-pages' blocks out of the body: each is still a page, listed after the body now. */
export function TookOutBar({ pages, onDelete, onBack, onClose }: { pages: string[]; onDelete: (page: string) => void; onBack: (page: string) => void; onClose: () => void }) {
  if (pages.length === 0) return null;
  return (
    <div class="took-out-bar" role="status">
      {pages.map((page) => (
        <div class="took-out-line" key={page} data-took-out={page}>
          <span class="grow">
            <strong>{titleNow(page) ?? 'The page'}</strong> is still a page; it is now listed after the body.
          </span>
          <button type="button" class="ghost danger" onClick={() => onDelete(page)}>
            Delete page
          </button>
          <button type="button" class="ghost" onClick={() => onBack(page)}>
            Put it back
          </button>
        </div>
      ))}
      <button type="button" class="ghost took-out-close" aria-label="Close" title="Close" onClick={onClose}>
        ×
      </button>
    </div>
  );
}

/** Said of a page listed after the body because its block was taken out, by whom where that is known; × clears it. */
export function UnplacedNote({ page, by, mayClear }: { page: string; by: string | null; mayClear: boolean }) {
  const [gone, setGone] = useState(false);
  const people = usePeople();
  if (gone) return null;
  // Somebody, an agent, or a key: named where they are a person known here.
  const who = by ? (people.find((one) => one.actor === by)?.name ?? null) : null;
  return (
    <span class="unplaced-note faint" data-unplaced={page}>
      {who ? `taken out of the body by ${who}` : 'taken out of the body'}
      {mayClear && (
        <button
          type="button"
          class="ghost unplaced-clear"
          aria-label="Clear this note"
          title="Clear this note"
          onClick={() => {
            setGone(true);
            void call('DELETE', `/pages/${encodeURIComponent(page)}/unplaced`).catch(() => setGone(false));
          }}
        >
          ×
        </button>
      )}
    </span>
  );
}

/** Which part a part's row is, as `GET /api/pages/{id}/part` answers to whoever may read it. */
interface PartRead {
  page: string;
  project: string;
  table?: string;
  name: string;
}

/** A table block: the table its row names, laid out as the block says, or a table kept from the reader. */
export function TableBlock({ text, code, record = null }: { text: string; code: ComponentChildren; record?: string | null }) {
  const read = tabledOf(text);
  // A form on the page is read through the form, never the table (card 926, F8).
  const page = 'wrong' in read || read.form !== null ? null : read.page;
  const project = topics.value.find((line) => line.id === record)?.project ?? null;
  const [part, setPart] = useState<PartRead | 'kept' | null>(null);
  useEffect(() => {
    if (!page) return;
    let gone = false;
    setPart(null);
    call<PartRead>('GET', `/pages/${encodeURIComponent(page)}/part`).then(
      (found) => gone || setPart(found.table ? found : 'kept'),
      () => gone || setPart('kept'),
    );
    return () => {
      gone = true;
    };
  }, [page]);
  if ('wrong' in read) {
    return (
      <div class="code-undrawn" data-lang="table">
        {code}
        <p class="faint code-undrawn-said">{read.wrong}</p>
      </div>
    );
  }
  if (read.form !== null) return <FormBlock project={read.project ?? project} form={read.form} full={read.full} />;
  if (part === null) return <p class="table-block-said faint">Reading the table…</p>;
  if (part === 'kept' || !part.table) return <Kept />;
  return <TableOf project={part.project} name={part.table} block={read} />;
}

/** A form on a page (card 926, F8): read by its id among its project's tables, which names the table only to somebody
 * the form lets in, and sent from the page; anybody else is told only that it is not theirs to send. Whoever may change
 * the table also has Edit, which opens it. */
function FormBlock({ project, form, full }: { project: string | null; form: string; full: boolean }) {
  const [table, setTable] = useState<{ project: string; table: string } | null>(null);
  useEffect(() => {
    let gone = false;
    if (!project) return;
    readFormIn(project, form).then(
      (read) => !gone && setTable(read.broken !== undefined || read.lapsed !== undefined || mayChoose(me.value?.principal.scopes ?? [], { name: read.table }) ? { project: read.project, table: read.table } : null),
      () => !gone && setTable(null),
    );
    return () => {
      gone = true;
    };
  }, [project, form]);
  return (
    <section class={full ? 'form-block table-block-full' : 'form-block'} data-form-block={form}>
      {project ? <FormSending project={project} form={form} /> : <p class="form-missing">A form that is not yours to send</p>}
      {table && (
        <a class="form-block-edit" href={hrefOf({ kind: 'table', project: table.project, name: table.table })}>
          Edit
        </a>
      )}
    </section>
  );
}

/** A table kept from whoever reads: nothing of its name or how many rows it has. */
function Kept() {
  return (
    <p class="table-block-kept" role="note" data-table-block="kept">
      A table kept from you
    </p>
  );
}

/** The table `name` of `project`, read for a block: its declaration and its rows, read again as they change. */
function TableOf({ project, name, block }: { project: string; name: string; block: Tabled }) {
  const [table, setTable] = useState<Collection | 'kept' | null>(null);
  const [rows, setRows] = useState<Row[] | null>(null);
  const [asked, setAsked] = useState(0);
  useEffect(() => {
    let gone = false;
    api.collections(project).then(
      (all) => gone || setTable(all.find((one) => one.name === name) ?? 'kept'),
      () => gone || setTable('kept'),
    );
    api.records(project, name).then(
      (read) => gone || setRows(read),
      () => gone || setTable('kept'),
    );
    return () => {
      gone = true;
    };
  }, [project, name, asked]);
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === name && setAsked((n) => n + 1), [project, name]);
  if (table === 'kept') return <Kept />;
  if (table === null || rows === null) return <p class="table-block-said faint">Reading the table…</p>;
  const view = block.view === null ? null : (table.views.find((one) => one.name === block.view) ?? null);
  if (block.view !== null && !view) {
    return (
      <p class="table-block-said faint" role="note">
        {`${name} has no view called ${block.view}: name a saved view, or a layout.`}
      </p>
    );
  }
  const bare = bareOf(block.layout ?? 'table', table.fields.map((field) => ({ name: field.name, kind: field.kind, own: field.kind === 'records' && field.of.includes(name) })));
  const shown: View = view ?? { name: 'On the page', kind: bare.kind, by: bare.by };
  return <TableLaid project={project} table={table} rows={rows} shown={shown} note={view ? null : bare.note} full={block.full} />;
}

function TableLaid({ project, table, rows, shown, note, full }: { project: string; table: Collection; rows: Row[]; shown: View; note: string | null; full: boolean }) {
  const list = useMemo(() => listTable(project, `page-table:${table.name}:${shown.name}`, table.fields, { ...shown }), [project, table, shown.name, shown.kind, shown.by]);
  const views = useViews(project, list, list.name, shown.kind as Layout['kind'], KEPT_HERE);
  return (
    <section class={full ? 'table-block table-block-full' : 'table-block'} aria-label={table.name} data-table-block={table.name}>
      <div class="table-block-head">
        <span class="table-block-name">{table.name}</span>
        {note && <span class="faint table-block-note">{note}</span>}
      </div>
      <div class="table-body">
        <Laid views={views} fields={table.fields} rows={rows} people={[]} what="record" byHand={false} onOpen={(row) => showRow(project, table.name, row.id)}
          // Each row opened into the rows that name it, each of those opened in place as in its own table (card 1185).
          within={opensInto(project, table.name) ? (row) => <Within project={project} name={table.name} id={row.id} /> : undefined}
        />
      </div>
    </section>
  );
}

/** What the `/` menu offers of tables (card 905, B2): one block for each table of the page's project whose row the reader may find. */
export function useTablesOffered(page: string, on: boolean): () => { title: string; says: string; also: string; text: string }[] {
  const project = topics.value.find((line) => line.id === page)?.project ?? null;
  const [rows, setRows] = useState<{ name: string; page: string | null; forms: { id: string; title: string }[] }[]>([]);
  useEffect(() => {
    if (!on || !project) return;
    let gone = false;
    void api.collections(project).then(async (all) => {
      const found: { name: string; page: string | null; forms: { id: string; title: string }[] }[] = [];
      const writes = (table: Collection) => mayChoose(me.value?.principal.scopes ?? [], table);
      for (const table of all.filter((one) => one.store === 'local')) {
        const answer = await call<{ page: string }>('GET', `/collections/${encodeURIComponent(project)}/${encodeURIComponent(table.name)}/page`).catch(() => null);
        // Its shared forms, offered to whoever may change the table (card 926, F8).
        const forms = writes(table) ? table.views.flatMap((view) => (view.kind === 'form' && view.visibility === 'shared' && view.form?.id ? [{ id: view.form.id, title: view.form.title || view.name }] : [])) : [];
        // A private table has no row, and its forms are offered all the same: a form is named by its id.
        if (answer || forms.length > 0) found.push({ name: table.name, page: answer?.page ?? null, forms });
      }
      if (!gone) setRows(found);
    });
    return () => {
      gone = true;
    };
  }, [on, project]);
  return () =>
    rows.flatMap((row) => [
      ...(row.page ? [{ title: `Table: ${row.name}`, says: 'The table, laid out on the page', also: 'table database view embed inline', text: tabledBlock(row.page) }] : []),
      ...row.forms.map((form) => ({ title: `Form: ${form.title}`, says: `Questions whose answers become rows of ${row.name}`, also: 'form survey questions answers', text: formBlock(form.id) })),
    ]);
}
