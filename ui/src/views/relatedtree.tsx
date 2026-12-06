// Tables that name one another, drawn in the side panel as one tree
// (`related.ts`): a project's years, opened into the quarters that name
// them, a quarter into its months, down to the days; a project's projects
// into their milestones and those into their tasks. Notion's sub-pages,
// out of nothing but the fields that name.
//
// The tree is one line of its project, where its top table would be, and
// says what its tables are kept in together (Notes) or else what that
// table is called; its name opens the top table, its arrow unfolds its
// rows. Every row that something hangs under folds too, and its rows are
// read the first time it is unfolded (`rowsOf`, shared with the table
// view's opened rows, and read again as they change). A row's name opens
// it: a document as its file, any other row in its table's form.
//
// For whoever may write records, each line has a `+` that writes a record
// of the table under it, naming it, as **+ New** under an opened row of
// the table view does: its title is written in a field in place, Enter
// writes it and Escape lets it be. A table hidden from the reader (kept
// private, `reads`) is not among the tables the page was given, so
// nothing of it is drawn, and nothing of it is read.

import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useContext, useEffect, useState } from 'preact/hooks';
import type { Collection, Project } from '../api.ts';
import { fileOf } from '../library.ts';
import { byHand } from '../byhand.ts';
import { covers } from '../holds.ts';
import { isBeside, nodeFold, oneCalled, treeOf, underOf } from '../related.ts';
import { tableCalled } from '../called.ts';
import { Line } from './navtree.tsx';
import { MARKS, rowMark } from '../linemarks.ts';
import type { Mark } from '../linemarks.ts';
import type { Up } from '../related.ts';
import { holds, ofProject } from '../panelsought.ts';
import { active, collections, listedOf, me, tabKey, turned, turnedTo } from '../store.ts';
import type { Tab } from '../store.ts';
import { RENAMING, knownBy, naming, renames, said, titled } from '../table.ts';
import type { Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { names } from '../inplace.ts';
import { Sought } from './panelseek.tsx';
import { add, open as openRecord, rowsOf } from './within.tsx';

/** Where a record is being written, under the line of the record it is to name (or the tree's own line), and of which table. */
const writing = signal<{ at: string; table: string } | null>(null);

/** Whether the reader may write a record of a table: what writing any record takes, and what the table says it takes beside. */
function mayWrite(table: Collection): boolean {
  const held = me.value?.principal.scopes ?? [];
  return byHand(table) && covers(held, 'records:write') && (!table.takes || covers(held, table.takes));
}

/** The tab a record opens as, where it opens as one of its own: a document's file. */
function tabOf(project: string, table: Collection, row: Row): Tab | null {
  return table.store === 'documents' ? { kind: 'file', project, path: fileOf(table, row) } : null;
}

/**
 * A project's tree whose top is the table `top`, as one line called
 * `label`: its name opens that table, and under it are its rows.
 */
export function RelatedTree({ project, top, label, tab, place, more }: { project: Project; top: Collection; label: string; tab: Tab; place: string; more?: ComponentChildren }) {
  const id = project.id;
  const found = useContext(Sought);
  const fold = nodeFold(id, top.name);
  const hold = holds(found, ofProject.thing(id, place));
  const may = mayWrite(top);
  return (
    <Line
      own={{ class: 'related-tree', 'data-related': top.name }}
      place={place}
      at={fold}
      mark={top.store === 'documents' ? MARKS.library : MARKS.table}
      label={label}
      tab={tab}
      held={hold}
      more={
        <>
          {more}
          {may && <Plus at={fold} table={top.name} called={label} fold={fold} />}
        </>
      }
    >
      <Rows project={id} table={top} up={null} id={null} at={fold} topName={top.name} />
      <Tables project={id} top={top.name} />
    </Line>
  );
}

/** The tree's tables themselves, each opened as its own page, folded at the tree's end. */
function Tables({ project, top }: { project: string; top: string }) {
  const listed = listedOf(project);
  return (
    <Line at={`${nodeFold(project, top)}::tables`} mark={MARKS.folder} label="Tables">
      {treeOf(top, listed).map((name) => {
        const table = listed.find((one) => one.name === name);
        if (!table) return null;
        const library = table.store === 'documents';
        const called = library ? titled(name) : tableCalled(table);
        return <Line key={name} mark={library ? MARKS.library : MARKS.table} tab={{ kind: library ? 'library' : 'table', project, name }} label={isBeside(name, listed) ? `${called} (linked)` : called} />;
      })}
    </Line>
  );
}

/** The `+` at a line's end: a record of `table` written under it, the line unfolded so that it is seen being written. */
function Plus({ at, table, called, fold }: { at: string; table: string; called: string; fold: string }) {
  const what = oneCalled(table);
  return (
    <button
      class="ghost icon row-more wiki-add"
      aria-label={`New ${what} in ${called}`}
      title={`New ${what} in ${called}`}
      data-untipped
      onClick={() => {
        if (!turned.value.has(fold)) turnedTo(new Set([...turned.value, fold]));
        writing.value = { at, table };
      }}
    >
      +
    </button>
  );
}

/**
 * The rows of `table` that name the record `id` by the field `up` says (the
 * top's rows all, where there is none), each a line, and where one is
 * being written under this place, its field.
 */
function Rows({ project, table, up, id, at, topName, quiet = false }: { project: string; table: Collection; up: Up | null; id: string | null; at: string; topName: string; quiet?: boolean }) {
  const held = rowsOf(project, table.name);
  useEffect(() => held.read(), [held]);
  useEvents(RENAMING, (event) => renames(event, project, [table.name]) && held.read(), [project, table.name, held]);
  const rows = held.rows.value;
  const here = writing.value?.at === at && writing.value.table === table.name;
  if (rows === null) return <span class="nav-note inside">Reading {table.name}</span>;
  const mine = up && id ? naming(rows, up.field, id) : [...rows].sort((a, b) => a.position - b.position || a.number - b.number || a.id.localeCompare(b.id));
  return (
    <>
      {mine.map((row) => (
        <Node key={row.id} project={project} table={table} row={row} topName={topName} />
      ))}
      {here && <Writing project={project} table={table} up={up} id={id} onDone={() => held.read()} />}
      {mine.length === 0 && !here && !quiet && <span class="nav-note inside">No {table.name} yet</span>}
    </>
  );
}

/** One row: its name, which opens it, and where tables hang under its table, what of theirs names it. */
function Node({ project, table, row, topName }: { project: string; table: Collection; row: Row; topName: string }) {
  const listed = listedOf(project);
  const under = underOf(table.name, listed);
  const fold = nodeFold(project, topName, row.id);
  const called = knownBy(row, table.fields);
  const tab = tabOf(project, table, row);
  // The day it is of, where it has one, is said where it is pointed at: a line deep in the tree has room for its name and little else.
  const day = table.fields.find((each) => each.kind === 'date');
  const of = day ? said(row.data[day.name]) : '';
  const pluses = under
    .map((one) => ({ one, table: (collections.value[project] ?? []).find((each) => each.name === one.table) }))
    .filter((one): one is { one: (typeof under)[number]; table: Collection } => one.table !== undefined && mayWrite(one.table))
    // A table drawn as a line of its own beside (`Beside`) has its + there.
    .filter(({ one }) => !isBeside(one.table, listed));
  // A row nothing names has nothing to fold, and keeps the toggle's room; one that something names folds what does.
  return (
    <Line
      own={{ class: 'related-node', 'data-related-row': row.id }}
      at={under.length > 0 ? fold : undefined}
      mark={rowMark(table.store)}
      label={called}
      title={of && !called.includes(of) ? `${called} · ${of}` : called}
      press={() => openRecord(project, table, row)}
      current={tab !== null && active.value === tabKey(tab)}
      named={{ 'data-names': tab ? names(tab) : undefined, 'data-row': row.id }}
      more={pluses.map(({ one }) => (
        <Plus key={one.table} at={fold} table={one.table} called={called} fold={fold} />
      ))}
    >
      {under.map((one) => {
        const of = (collections.value[project] ?? []).find((each) => each.name === one.table);
        if (!of) return null;
        // Beside the table the tree goes down by (a month's weeks), a table that hangs nothing further (its goals) is a
        // line of its own named after it, there with nothing in it too (the owner, 2026-12-06, card 1021: an empty
        // Goals line, not "No goals yet"); the one it goes down by is drawn directly, so the tree gains no level.
        if (isBeside(one.table, listed)) return <Beside key={one.table} project={project} table={of} up={one} id={row.id} fold={`${fold}/${one.table}`} topName={topName} />;
        return <Rows key={one.table} project={project} table={of} up={one} id={row.id} at={fold} topName={topName} />;
      })}
    </Line>
  );
}

/** A table hung beside the one the tree goes down by, as a line named after it with its rows under it: empty, it says nothing. */
function Beside({ project, table, up, id, fold, topName }: { project: string; table: Collection; up: Up; id: string; fold: string; topName: string }) {
  const held = rowsOf(project, table.name);
  useEffect(() => held.read(), [held]);
  const rows = held.rows.value;
  const some = rows !== null && naming(rows, up.field, id).length > 0;
  const here = writing.value?.at === fold && writing.value.table === table.name;
  return (
    <Line
      own={{ class: 'related-beside', 'data-related-table': table.name }}
      at={some || here ? fold : undefined}
      mark={MARKS.table}
      label={tableCalled(table)}
      tab={{ kind: 'table', project, name: table.name }}
      more={mayWrite(table) && <Plus at={fold} table={table.name} called={tableCalled(table)} fold={fold} />}
    >
      {(some || here) && <Rows project={project} table={table} up={up} id={id} at={fold} topName={topName} quiet />}
    </Line>
  );
}

/** The field a new record's title is written in, in place, under what it is to name. */
function Writing({ project, table, up, id, onDone }: { project: string; table: Collection; up: Up | null; id: string | null; onDone: () => void }) {
  const [typed, setTyped] = useState('');
  const what = oneCalled(table.name);
  const finish = async (save: boolean) => {
    if (writing.value === null) return;
    writing.value = null;
    const title = typed.trim();
    if (!save || title === '') return;
    const made = await add(project, table, up && id ? { field: up.field, id } : null, title);
    if (made) onDone();
  };
  return (
    <div class="nav-row nav-line marked inner">
      <span class="nav-twist" aria-hidden="true" />
      <span class="nav-item wiki-writing">
      <span class="glyph">{rowGlyph(table.store)}</span>
      <input
        ref={(input) => input?.focus()}
        class="wiki-title-field"
        aria-label={`What the new ${what} is called`}
        placeholder={`New ${what}`}
        value={typed}
        onInput={(event) => setTyped(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            void finish(true);
          } else if (event.key === 'Escape') {
            event.preventDefault();
            event.stopPropagation();
            void finish(false);
          }
        }}
        onFocusOut={() => void finish(typed.trim() !== '')}
      />
    </span>
    </div>
  );
}

/** A row's mark as the letter it is drawn with, for the field a new one is written in. */
function rowGlyph(store: string | undefined): string {
  const mark: Mark = rowMark(store);
  return 'glyph' in mark ? mark.glyph : '·';
}
