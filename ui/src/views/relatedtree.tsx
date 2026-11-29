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
import { covers } from '../holds.ts';
import { nodeFold, oneCalled, treeOf, underOf } from '../related.ts';
import { tableCalled } from '../called.ts';
import { Fold, NavItem } from './navtree.tsx';
import type { Up } from '../related.ts';
import { holds, ofProject } from '../panelsought.ts';
import { active, collections, listedOf, me, openTab, tabKey, turn, turned, turnedTo } from '../store.ts';
import type { Tab } from '../store.ts';
import { RENAMING, knownBy, naming, renames, said, titled } from '../table.ts';
import type { Row } from '../table.ts';
import { Twist, useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { names } from '../inplace.ts';
import { Sought } from './panelseek.tsx';
import { add, open as openRecord, rowsOf } from './within.tsx';

/** Where a record is being written, under the line of the record it is to name (or the tree's own line), and of which table. */
const writing = signal<{ at: string; table: string } | null>(null);

/** Whether the reader may write a record of a table: what writing any record takes, and what the table says it takes beside. */
function mayWrite(table: Collection): boolean {
  const held = me.value?.principal.scopes ?? [];
  return table.by_hand !== false && covers(held, 'records:write') && (!table.takes || covers(held, table.takes));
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
  const open = hold || turned.value.has(fold);
  const current = active.value === tabKey(tab);
  const may = mayWrite(top);
  return (
    <div class="related-tree" data-place={place} data-related={top.name}>
      <div class={classes('nav-row', 'inner', current && 'current')}>
        <button class="nav-twist" aria-label={open ? `Fold ${label}` : `Unfold ${label}`} aria-expanded={open} aria-disabled={hold || undefined} onClick={() => !hold && turn(fold)}>
          <Twist open={open} />
        </button>
        <button class="nav-item" aria-current={current} data-names={names(tab)} onClick={() => openTab(tab)}>
          <span class="truncate">{label}</span>
        </button>
        {more}
        {may && <Plus at={fold} table={top.name} called={label} fold={fold} />}
      </div>
      {open && (
        <div class="tree">
          <Rows project={id} table={top} up={null} id={null} at={fold} topName={top.name} />
          <Tables project={id} top={top.name} />
        </div>
      )}
    </div>
  );
}

/** The tree's tables themselves, each opened as its own page, folded at the tree's end. */
function Tables({ project, top }: { project: string; top: string }) {
  const listed = listedOf(project);
  return (
    <Fold at={`${nodeFold(project, top)}::tables`} label="Its tables">
      {treeOf(top, listed).map((name) => {
        const table = listed.find((one) => one.name === name);
        if (!table) return null;
        const library = table.store === 'documents';
        return <NavItem key={name} tab={{ kind: library ? 'library' : 'table', project, name }} glyph={library ? '❏' : '▥'} label={library ? titled(name) : tableCalled(table)} />;
      })}
    </Fold>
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
function Rows({ project, table, up, id, at, topName }: { project: string; table: Collection; up: Up | null; id: string | null; at: string; topName: string }) {
  const held = rowsOf(project, table.name);
  useEffect(() => held.read(), [held]);
  useEvents(RENAMING, (event) => renames(event, project, [table.name]) && held.read(), [project, table.name, held]);
  const rows = held.rows.value;
  const here = writing.value?.at === at && writing.value.table === table.name;
  if (rows === null) return <span class="nav-note">Reading {table.name}</span>;
  const mine = up && id ? naming(rows, up.field, id) : [...rows].sort((a, b) => a.position - b.position || a.number - b.number || a.id.localeCompare(b.id));
  return (
    <>
      {mine.map((row) => (
        <Node key={row.id} project={project} table={table} row={row} topName={topName} />
      ))}
      {here && <Writing project={project} table={table} up={up} id={id} onDone={() => held.read()} />}
      {mine.length === 0 && !here && <span class="nav-note">No {table.name} yet</span>}
    </>
  );
}

/** One row: its name, which opens it, and where tables hang under its table, what of theirs names it. */
function Node({ project, table, row, topName }: { project: string; table: Collection; row: Row; topName: string }) {
  const listed = listedOf(project);
  const under = underOf(table.name, listed);
  const fold = nodeFold(project, topName, row.id);
  const open = under.length > 0 && turned.value.has(fold);
  const called = knownBy(row, table.fields);
  const tab = tabOf(project, table, row);
  const current = tab !== null && active.value === tabKey(tab);
  // The day it is of, where it has one, is said where it is pointed at: a line deep in the tree has room for its name and little else.
  const day = table.fields.find((each) => each.kind === 'date');
  const of = day ? said(row.data[day.name]) : '';
  const name = (
    <button class="nav-item" aria-current={current || undefined} data-names={tab ? names(tab) : undefined} data-row={row.id} title={of && !called.includes(of) ? `${called} · ${of}` : called} onClick={() => openRecord(project, table, row)}>
      {under.length === 0 && <span class="glyph">·</span>}
      <span class="truncate">{called}</span>
    </button>
  );
  const pluses = under
    .map((one) => ({ one, table: (collections.value[project] ?? []).find((each) => each.name === one.table) }))
    .filter((one): one is { one: (typeof under)[number]; table: Collection } => one.table !== undefined && mayWrite(one.table));
  return (
    <div class="related-node" data-related-row={row.id}>
      {under.length > 0 ? (
        <div class={classes('nav-row', 'inner', current && 'current')}>
          <button class="nav-twist" aria-label={open ? `Fold ${called}` : `Unfold ${called}`} aria-expanded={open} onClick={() => turn(fold)}>
            <Twist open={open} />
          </button>
          {name}
          {pluses.map(({ one }) => (
            <Plus key={one.table} at={fold} table={one.table} called={called} fold={fold} />
          ))}
        </div>
      ) : (
        <div class="nav-line">{name}</div>
      )}
      {open && (
        <div class="tree">
          {under.map((one) => {
            const of = (collections.value[project] ?? []).find((each) => each.name === one.table);
            return of ? <Rows key={one.table} project={project} table={of} up={one} id={row.id} at={fold} topName={topName} /> : null;
          })}
        </div>
      )}
    </div>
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
    <span class="nav-item wiki-writing">
      <span class="glyph">·</span>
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
        onBlur={() => void finish(typed.trim() !== '')}
      />
    </span>
  );
}
