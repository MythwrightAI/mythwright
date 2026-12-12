// The views of a table that is not a board: the same tabs a board has, the
// same ways of laying its records out, kept with the table the same way.
//
// A page of a table (a library's documents, a fleet's agents, anything a
// blueprint declared) has a look of its own, which is the first of its
// views. Whoever looks at it can save others beside it: the same records
// as a table, a list, a gallery, on the days of a calendar, or in columns
// by a choice. A view is the table's (`collection.ensure` declares some,
// people save the rest): one somebody makes is theirs alone until they
// share it, and what they change of a shared one is theirs until they save
// it for everybody (`drafts.ts`). Which one is being looked at is the
// reader's, and is kept in the browser.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { drafted, shareView } from '../draftsapi.ts';
import type { Collection } from '../api.ts';
import { InTurn } from '../inturn.ts';
import { attempt, me, tablesChangedHere } from '../store.ts';
import { asDrafted, draftOf, isPrivate, keptByName } from '../drafts.ts';
import { mayChoose } from '../icons.ts';
import { DraftBar, sendChange } from './drafted.tsx';
import { tabMenu, useRenaming } from './tabmenu.tsx';
import { groupable } from '../ordered.ts';
import { filtered, readerNow } from '../filtering.ts';
import type { FilterPart } from '../filtering.ts';
import { listed, steps } from '../columns.ts';
import { banded } from '../groups.ts';
import { depthsOf } from '../rowtree.ts';
import { columns as columnsOf, goes, sorted, layouts as layoutsOf, offered, leavingOut, leftOut, leftOutAtFirst, nameFor, said, titleField } from '../table.ts';
import type { Change, Field, Layout, Row, Sort, View } from '../table.ts';
import { classes, many } from '../util.ts';
import { arrangementOf } from '../slid.ts';
import { useCardSlide } from './cardslide.ts';
import { Bands, OrderLayout } from './ordered.tsx';
import { Beside, useBeside } from './sits.tsx';
import { ColumnSetUp } from './columnset.tsx';
import type { Heads } from './headmenu.tsx';
import { LayoutPanel, ViewTabs } from './layouts.tsx';
import type { LayoutMenuProps } from './layouts.tsx';
import { CalendarLayout, GalleryLayout, ListLayout } from './table.tsx';
import { Tag } from './tag.tsx';
import { TableLayout } from './windowed.tsx';
import type { Reads } from './windowed.tsx';
import type { RowsChoosing } from './rowschoose.tsx';
import type { Rows } from './table.tsx';
import { showView, viewShown } from '../viewshown.ts';
import { copyName } from '../viewmenu.ts';
import { AT_FIRST, stampsOf, stampsShown, turned } from '../stamps.ts';
import { isStamped } from './stamped.tsx';
import { answering, answerOf } from '../study.ts';
import { StudyLayout } from './study.tsx';
import { ChartLayout } from './chartlayout.tsx';
import { FindBox, NewButton, useViewsKept, ViewTools } from './viewfind.tsx';
import { TuneRow } from './viewtune.tsx';
import { signs } from './signs.tsx';
import type { TuneProps } from './viewtune.tsx';
import { thingSaid, whoSaid } from '../stamps.ts';
import { daySaid } from '../filtering.ts';
import { calledIn } from './layouts.tsx';
import { rowsSought } from '../viewtools.ts';
import { tintClass, tintsSaid } from '../tinting.ts';
import type { Colouring } from '../tinting.ts';
import { useTint } from './colourpart.tsx';
import type { ViewsDoor } from '../listviews.ts';
import { RowGraph } from './rowgraph.tsx';
import { FormLayout, formOf } from './formedit.tsx';

/** A choice of the reader's that is kept in this browser. */
function kept(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}
function keep(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    /* not remembered */
  }
}

/** The views of one table, and which is being looked at. */
export interface Views {
  ways: Layout[];
  /** The table as it was last read or saved here, and whether the reader may change it: what a form view is drawn from (card 926, F6). */
  table: Collection;
  writes: boolean;
  all: View[];
  view: View;
  layout: Layout['kind'];
  /** What the view goes by: for columns a choice, for a calendar a day, for an order the field that says what comes before. */
  by: string | null;
  /** What its records are gathered by, for columns and an order; and for an order the choice that says one is done. */
  group: string | null;
  done: string | null;
  /** What it is filtered by (`filtering.ts`) and sorted by, one column after another; the table's fields; and what changes either. */
  filter: FilterPart[];
  sorts: Sort[];
  fields: Field[];
  setFilter: (next: FilterPart[]) => void;
  setSorts: (next: Sort[]) => void;
  /** What colours its rows and cells, in order (`tinting.ts`), and what changes it. */
  colours: Colouring[];
  setColours: (next: Colouring[]) => void;
  /** Where what a reader folds in it is kept: the project, the table and the view. */
  at: string;
  /** Which table it is a view of; `list` where it is a list that is no table, whose views this browser keeps (`listviews.ts`). */
  of: { project: string; name: string; list?: boolean };
  /** The fields the view leaves out, by name. */
  hides: string[];
  /**
   * Whether the daemon keeps the view looked at (`keptByName`), judged by the table as the view was last saved here, as
   * what it is sorted and filtered by is: its rows are read by its name.
   */
  kept: boolean;
  /** The words typed in the view's search, the reader's and the view's alone (`viewtools.ts`), and what changes them. */
  find: string;
  seek: (typed: string) => void;
  /** What every row has that the view shows, as columns (`stamps.ts`). */
  stamps: Field[];
  lines: boolean;
  wrap: boolean;
  /** What the heads of its columns go by, when it is laid out as a table: all but the records, which whoever draws it has. */
  heads: Omit<Heads, 'rows'>;
  look: (name: string) => void;
  add: (kind: Layout['kind']) => void;
  /** Saves a copy of the view being looked at, laid out and held as it is, and looks at it. */
  duplicate: () => void;
  menu: LayoutMenuProps;
  /** The reader changed the view being looked at and keeps that to themselves: Reset, and Save for everyone where they may change the table. */
  drafted: { onSave?: () => void; onReset: () => void } | null;
  /** Shares the view being looked at, the reader's own private one, where they may change the table. */
  share?: () => void;
}

/**
 * The views of `table`, where `first` is how its page looks when its
 * blueprint declared none. Saved with the table; chosen in this browser.
 * A list that is no table is handed with the `door` its views are kept by
 * (`listviews.ts`): every change is saved as it is made, it has nothing
 * every row has and nobody writes, and nothing of it is shared.
 *
 * `held` is the view looked at where it is no reader's choice: a table on a page (`pagetable.tsx`) shows the view its
 * block names, whichever its reader looks at on the table's own page, and follows it renamed there.
 */
export function useViews(project: string, given: Collection | undefined, name: string, first: Layout['kind'], door?: ViewsDoor, held?: string): Views {
  // A page asks before it knows there is such a table: then there is nothing to lay out.
  const table: Collection = given ?? { project, name, fields: [], views: [], store: 'local', owner: null };
  const [holding, hold] = useState(held);
  useEffect(() => hold(held), [held]);
  // Which view is looked at is said by the reader, and by an address opened at one (`viewshown.ts`), where nothing holds one.
  const viewing = holding ?? viewShown(project, table.name);
  // The table as a view was last saved of it here, until it is read again.
  const [saved, setSaved] = useState<Collection | null>(null);
  // The table as it was last handed here or a change to its views last
  // left it, which may be a moment ahead of what is drawn: a change to a
  // view is worked out from this, in its turn (`inturn.ts`).
  const turns = useRef(new InTurn<Collection>(table)).current;
  useEffect(() => {
    setSaved(null);
    turns.read(table);
  }, [given]);
  const [lines, setLines] = useState(() => kept('client.table.lines') !== 'no');
  const [wrap, setWrap] = useState(() => kept('client.table.wrap') === 'yes');
  const viewsKept = useViewsKept();
  const now = saved ?? table;
  const writes = !door && mayChoose(me.value?.principal.scopes ?? [], now);
  // A form is offered on a table of this factory the reader may change (card 926, F6).
  const ways = layoutsOf(now.fields, now.views, undefined, writes && now.store === 'local');
  // The table's own look stands first where it keeps no view everybody sees: the reader's own are beside it, not in its place.
  const viewsOf = (of: Collection): View[] => (of.views.some((one) => !isPrivate(one)) ? of.views : [{ name: of.name, kind: first, by: null }, ...of.views]);
  // The views that are offered, each as the reader changed it where they did: an order is not, for now (`offered`).
  const here = offered(asDrafted(viewsOf(now), now.drafts));
  const all: View[] = here;
  const view = all.find((one) => one.name === viewing) ?? all[0]!;
  const layout = (ways.find((way) => way.kind === view.kind) ?? ways[0]!).kind;
  const looking = useRef(viewing);
  const seen = useRef(viewing);
  if (seen.current !== viewing) looking.current = seen.current = viewing;
  const look = (name: string) => {
    looking.current = seen.current = name;
    if (holding !== undefined) hold(name);
    else showView(project, table.name, name);
  };
  // What the view being looked at leaves out goes with it when it is laid out another way or called something else.
  const hides = leftOut(view, now.fields);
  // Its columns, with what every row has and nobody writes after the table's own (`stamps.ts`).
  const stamped = door ? columnsOf(now.fields, now.order_chosen) : [...columnsOf(now.fields, now.order_chosen), ...stampsOf(now.fields)];
  // Each change is made in its turn, from the views as the change before
  // it left them and not as they are drawn here: two columns switched in
  // the time one save takes were each sent without the other.
  // A change to a view everybody sees is the reader's own until saved for everybody; one that comes back to the view
  // as it is saved is no draft (`drafts.ts`). Anything else is saved.
  const save = (change: Change, asSeen = false) =>
    turns.change(async (of) => {
      const { next, done } = await sendChange(project, of, viewsOf(of), looking.current, change, asSeen, door);
      if (done) {
        if (!door) tablesChangedHere(project);
        setSaved(done);
        look(next.name);
      }
      return done;
    });
  // The reader's own changes to the view being looked at: forgotten, saved for everybody; and their own view shared.
  const settle = (act: (of: Collection, name: string) => Promise<Collection>) =>
    void turns.change(async (of) => {
      const done = await attempt(() => act(of, (viewsOf(of).find((one) => one.name === looking.current) ?? viewsOf(of)[0]!).name));
      if (done) {
        tablesChangedHere(project);
        setSaved(done);
      }
      return done;
    });
  const remove = () =>
    void turns.change(async (of) => {
      const gone = viewsOf(of).find((one) => one.name === looking.current) ?? viewsOf(of)[0]!;
      const left = await attempt(() => (door ? door.remove(of, gone.name) : api.removeView(project, of.name, gone.name)));
      if (left) {
        if (!door) tablesChangedHere(project);
        setSaved(left);
        look(left.views[0]?.name ?? of.name);
      }
      return left;
    });
  const [mine, keepMine] = viewsKept(`${project}.${now.name}.${view.name}`);
  return {
    ways,
    table: now,
    writes,
    all,
    view,
    layout,
    ...goes(layout, now.fields, view, all),
    at: `${project}.${now.name}.${view.name}`,
    find: mine.find ?? '',
    seek: (find) => keepMine((was) => ({ ...was, find })),
    of: door ? { project, name: now.name, list: true } : { project, name: now.name },
    fields: now.fields,
    filter: goes(layout, now.fields, view, all).filter ?? [],
    sorts: goes(layout, now.fields, view, all).sorts ?? [],
    colours: goes(layout, now.fields, view, all).colours ?? [],
    setFilter: (filter) => save((view) => ({ name: view.name, kind: view.kind, only: null, filter: filter.length > 0 ? filter : null })),
    setSorts: (sorts) => save((view) => ({ name: view.name, kind: view.kind, sort: null, sorts: sorts.length > 0 ? sorts : null })),
    setColours: (colours) => save((view) => ({ name: view.name, kind: view.kind, colours: colours.length > 0 ? colours : null })),
    hides,
    kept: keptByName(now.views, now.drafts, view.name),
    stamps: door ? [] : stampsShown(view, now.fields),
    lines,
    wrap,
    heads: { view, fields: stamped, groups: now.groups, order_chosen: now.order_chosen, name: now.name, owner: now.owner, at: `${project}.${now.name}.${view.name}`, change: save },
    look,
    // A new view leaves out what its table says is left out to begin with, whatever the one being looked at shows.
    // And shows when its rows were made and last edited, which a view made before it could say is only offered (`stamps.ts`).
    // A form asks what the table needs at first (card 926, F6), and is the reader's own until it is shared.
    add: (kind) => save((_, fields, all) => ({ name: nameFor(kind, all.map((one) => one.name)), kind, hides: leftOutAtFirst(fields), stamps: AT_FIRST, ...(kind === 'form' ? { form: formOf(fields) } : {}) })),
    // What it goes by, leaves out and is held to are carried to the copy as to any change of it (`changed`).
    // The copy is the reader's own (`drafts.ts`), beside the view it is a copy of, which a table that keeps none still draws.
    duplicate: () => void save((view, _, all) => ({ name: copyName(view.name, all.map((one) => one.name)), kind: view.kind }), true),
    drafted: draftOf(now.drafts, view.name)
      ? { onReset: () => settle((of, name) => drafted(project, of.name, name, null)), onSave: writes ? () => settle((of, name) => drafted(project, of.name, name, 'save')) : undefined }
      : null,
    share: writes ? () => settle((of, name) => shareView(project, of.name, name)) : undefined,
    menu: {
      layouts: ways,
      layout,
      name: view.name,
      onLayout: (kind) => save((view, fields) => ({ name: view.name, kind, ...(kind === 'form' ? { form: view.form ?? formOf(fields) } : {}) })),
      onRename: (name) => save((view) => ({ name, kind: view.kind, was: view.name })),
      onRemove: here.length > 1 ? remove : undefined,
      options: [
        ['Show vertical lines', lines, (on) => (setLines(on), keep('client.table.lines', on ? 'yes' : 'no'))],
        ['Wrap all content', wrap, (on) => (setWrap(on), keep('client.table.wrap', on ? 'yes' : 'no'))],
      ],
      columns: listed({ fields: stamped, groups: now.groups, order: view.columns }, leftOut(view, stamped)),
      onMove: (name, by) => save(steps(now.groups, name, by, true, now.order_chosen)),
      onColumn: (name, shown) => save((view, fields) => (isStamped(name, fields) ? { name: view.name, kind: view.kind, stamps: turned(view, name, shown) } : { name: view.name, kind: view.kind, hides: leavingOut(view, fields, name, shown) })),
      groups: groupable(now.fields, now.name, layout === 'board' ? goes(layout, now.fields, view, all).by : null, goes(layout, now.fields, view, all).group),
      group: goes(layout, now.fields, view, all).group,
      onGroup: (name) => save((view) => ({ name: view.name, kind: view.kind, group: name })),
      pages: view.pages ?? null,
      onPages: (pages) => save((view) => ({ name: view.name, kind: view.kind, pages })),
      answers: answering(now.fields, titleField(now.fields)?.name ?? null),
      answer: answerOf(now.fields, view.by),
      onAnswer: (name) => save((view) => ({ name: view.name, kind: view.kind, by: name })),
      // Made in its turn from what the view draws as the change before it left it, so two made at once both hold.
      chart: layout === 'chart' ? { fields: stamped, said: view.chart ?? null, onChart: (change) => save((view) => ({ name: view.name, kind: view.kind, chart: change(view.chart) })) } : undefined,
    },
  };
}

/** What a thing a view is filtered to is called, as its Filter and its chips say it. */
export function sayIn(fields: Field[]): (field: string, thing: string) => string {
  return (name, thing) => {
    const field = fields.find((one) => one.name === name);
    if (!field) return thing;
    if (field.stamp) return thingSaid(field, thing, whoSaid);
    if (thing === 'me' && field.kind === 'actor') return 'Me';
    if (field.kind === 'actor') return whoSaid(thing);
    if (field.kind === 'date') return daySaid(thing);
    return calledIn(thing, field, undefined);
  };
}

/** What a view's Filter and Sort are drawn with: the dropdowns under its tabs, and the lines of its Tools panel. */
export function tuneOf(views: Views, rows: Row[] | null, counted: { count: number; of: number } | null, what: string): TuneProps {
  return {
    at: views.at,
    fields: views.heads.fields,
    rows: rows ?? [],
    filter: views.filter,
    sorts: views.sorts,
    onFilter: views.setFilter,
    onSorts: views.setSorts,
    say: sayIn(views.heads.fields),
    what,
    single: views.layout === 'table' && (counted?.of ?? 0) >= SORTED_ONE ? `A table of ${SORTED_ONE.toLocaleString()} rows or more is sorted by one column at a time` : undefined,
    colours: views.colours,
    onColours: views.setColours,
  };
}

/** Why a table is sorted by one column at a time: past so many rows the daemon sorts a window by one (`windowed::window::SMALL`). */
const SORTED_ONE = 10_000;

/**
 * What goes in a page's head for its views: how this one is laid out, a tab for each, and under them on the left the
 * view's own search, Filter and Sort, as Notion has them. The search is the page's own where it has one (`search`: a
 * table read a window at a time is searched by the daemon), else a box that narrows the rows in hand; Filter and Sort
 * drop their panels down under them (`viewtune.tsx`), and what is in force stands as chips under the row. In the
 * drawer (`aside`), which has no gear, also the button for the tables that sit beside this one; a page that is a tab
 * says those in its gear. A layout the page draws itself (`drawnHere`, as `own` of `Laid`: a run's steps as its graph)
 * is offered with none of the settings of the layout it stands in for, which it would leave unused.
 */
export function ViewsHead({ views, rows, counted, what = 'record', aside, onPanel, search, onTool, onNew, drawnHere = [] }: { views: Views; rows?: Row[] | null; counted?: { count: number; of: number } | null; what?: string; aside?: boolean; onPanel?: () => void; search?: ComponentChildren; onTool?: (at: string) => void; onNew?: (from: HTMLElement) => void; drawnHere?: readonly Layout['kind'][] }) {
  const [open, setOpen] = useState(false);
  // A view's tab opens its menu (`tabmenu.tsx`), whose Settings is the layout panel.
  const renamed = useRenaming();
  const { onMenu, renaming, onRenamed } = tabMenu({
    all: views.all,
    of: views.of,
    current: views.view.name,
    look: views.look,
    rename: views.menu.onRename,
    duplicate: views.duplicate,
    share: views.share,
    // Where the page has a Tools panel its settings are the panel's list, as a board's tab menu has it.
    settings: () => (onTool ? onTool('') : setOpen(true)),
    remove: views.menu.onRemove,
  }, renamed);
  const box = useRef<HTMLDivElement>(null);
  // Listened for as the panel is drawn, not a moment after as effects are: Escape pressed as soon as it shows puts it away.
  useLayoutEffect(() => {
    if (!open) return;
    const away = (event: Event) => {
      if (event instanceof KeyboardEvent ? event.key === 'Escape' : !box.current?.contains(event.target as Node)) setOpen(false);
    };
    window.addEventListener('pointerdown', away);
    window.addEventListener('keydown', away);
    return () => {
      window.removeEventListener('pointerdown', away);
      window.removeEventListener('keydown', away);
    };
  }, [open]);
  const tune = tuneOf(views, rows ?? null, counted ?? null, what);
  // The view's layout, a gear at the right end of the row of filter, sort and search (the owner, 2026-12-07, card 1052).
  // Where the page has a Tools panel, its layout is there (the owner, 2026-12-01), and the row has no gear of its own
  // for it; a table with no panel (one in the drawer) keeps this.
  const layoutGear = !onTool && (
      <div class="menu-anchor view-layout" ref={box}>
        <button type="button" class="ghost icon board-act view-tune-icon" aria-label="Layout" aria-haspopup="dialog" aria-expanded={open} title="Layout: another way to lay this view out, or another name for it" onClick={() => setOpen(!open)}>
          {signs.gear()}
        </button>
        {open && (
          <LayoutPanel
            {...views.menu}
            // A list is drawn from every row in hand, so what two of them share is offered to gather it by: tags.
            groups={drawnHere.includes(views.layout) ? undefined : rows && (views.layout === 'list' || views.layout === 'graph') ? groupable(views.fields, views.of.name, null, views.group, rows) : views.menu.groups}
            onPanel={onPanel}
            onClose={() => setOpen(false)}
          />
        )}
      </div>
      );
  return (
    <>
      {aside && <Beside project={views.of.project} name={views.of.name} />}
      <ViewTabs views={views.all} current={views.view.name} ways={views.ways} onSelect={views.look} onAdd={views.add} onMenu={onMenu} renaming={renaming} onRenamed={onRenamed} />
      {views.layout === 'chart' ? (
        // A chart's Filter and Search are on its own bar, and its filter's chips under it (card 1060, `chartlayout.tsx`):
        // the row keeps only what stands at its right end, where there is any: New, the draft and the Layout gear (card 1052).
        (views.drafted || onNew || layoutGear) && (
          <ViewTools>
            {onNew && <NewButton what={what} onNew={onNew} />}
            {views.drafted && <DraftBar {...views.drafted} />}
            {layoutGear}
          </ViewTools>
        )
      ) : (
        <TuneRow
          {...tune}
          // At the row's right end and over its own room: the table under it does not move when it comes or goes.
          end={views.drafted && <DraftBar {...views.drafted} />}
          // A new row, for whoever may write one, at the row's right end in every layout, as Notion's New (card 885).
          adds={onNew && <NewButton what={what} onNew={onNew} />}
          gear={layoutGear}
        >
          {search ?? <FindBox key={views.at} typed={views.find} onTyped={views.seek} what={what} />}
        </TuneRow>
      )}
      {views.filter.length > 0 && <Counted what={what} shown={counted && views.layout === 'table' ? counted.count : rows ? filtered(rows, views.filter, views.fields, readerNow()).length : undefined} of={counted?.of ?? rows?.length} />}
    </>
  );
}

/** How many of the records the view shows, where it is filtered: `3 of 12 rows`. */
function Counted({ shown, of, what }: { shown?: number; of?: number; what: string }) {
  if (shown === undefined || of === undefined) return null;
  return (
    <p class="faint view-counted" role="status">
      {shown.toLocaleString()} of {of.toLocaleString()} {many(what)}
    </p>
  );
}

interface LaidProps extends Rows {
  views: Views;
  /** The page's own way of drawing a layout, where it has one: a library its list, by folder. It is handed the rows the view shows. */
  own?: Partial<Record<Layout['kind'], (rows: Row[]) => ComponentChildren>>;
  /** A new row is being written in the table, asked for from outside it. */
  adding?: boolean;
  /** Changes a field of a record. Not given where the records are not changed here. */
  onChange?: (row: Row, field: Field, value: unknown) => void;
  onAdd?: (title: string | null) => unknown;
  /** `false` where its rows are not written by hand (`byhand.ts`): read, and nothing added or changed where they are laid out. */
  byHand?: boolean;
  /** Where the page reads the table a window at a time, laid out as a table (`rowsread.ts`). */
  reads?: Reads;
  /** Where its rows may be chosen to be acted on together, laid out as a table (`rowschoose.tsx`). */
  choose?: RowsChoosing;
  /** How many rows the table has, where the page counted them and holds none of them (too many to read whole): a chart reads its own. */
  unheld?: number | null;
  /** The row marked as the one asked for, by its id: in a table and a graph. */
  current?: string | null;
  /** Whether the table is brought to `current` (`TableLayout`'s `brings`). */
  brings?: boolean;
  /** Laid out as a graph, what a thing of another table opens as, where it is no table the client opens, and what that table is called. */
  onBeside?: (of: string, id: string) => void;
  called?: (of: string) => string;
  /**
   * What each row is under, where the rows make a tree (a process and what it started): laid out as a table that is
   * not sorted or gathered, each is set in under it (`rowtree.ts`), the rows being handed in the tree's order.
   */
  under?: (row: Row) => string | null;
}

/** A table's records, laid out as the view being looked at says. */
export function Laid({ views, own, adding, onChange, onAdd, byHand, reads, unheld, current, brings, onBeside, called, under, choose, ...all }: LaidProps) {
  const { layout, by } = views;
  // What colours each row, worked out once a row as rows are read (`colourpart.tsx`).
  const tint = useTint(views.colours, views.fields, sayIn(views.heads.fields)) ?? undefined;
  // What the view is sorted by orders every layout of rows in hand, as it orders a table; an order goes by what comes
  // before what, and a table read a window at a time is sorted by the daemon.
  const sorts = views.sorts.length > 0 && layout !== 'table' && layout !== 'order';
  // What the view is filtered to is all it shows, however it is laid out; what a record names is still found among all of them.
  // And of those, the ones with the words typed in its search, where the page has the rows in hand: a table read a
  // window at a time is searched by the daemon.
  const kept = filtered(all.rows, views.filter, all.fields, readerNow());
  const held = reads && layout === 'table' ? kept : rowsSought(kept, views.find, all.fields);
  const rows = { ...all, rows: sorts ? sorted(held, views.heads.fields, views.sorts) : held, inOrder: sorts || undefined, tint, current };
  const drawn = own?.[layout];
  if (drawn) return <>{drawn(rows.rows)}</>;
  // Only a table has a row to write a new record in: elsewhere it is asked for above what is laid out (the toolbar's New).
  const writing = adding && onAdd && layout !== 'table' ? <NewRow what={rows.what} onDone={onAdd} /> : null;
  const above = writing && <div class="rows-page">{writing}</div>;
  // A chart draws the rows the view shows, or reads its own where the page holds none of a table too large to.
  if (layout === 'chart') {
    return (
      <>
        {above}
        <ChartLayout views={views} rows={unheld === undefined || unheld === null ? rows.rows : null} of={unheld} what={rows.what} onOpen={rows.onOpen} />
      </>
    );
  }
  // A graph draws the rows the view shows as things, and what each names as lines (`rowgraph.tsx`).
  if (layout === 'graph') {
    const group = views.group ? all.fields.find((field) => field.name === views.group) : undefined;
    return (
      <>
        {above}
        <RowGraph of={views.of} at={views.at} rows={rows.rows} fields={all.fields} named={all.named} group={group} say={sayIn(views.heads.fields)} what={rows.what} onOpen={rows.onOpen} onBeside={onBeside} called={called} current={current} />
      </>
    );
  }
  // A form is what others answer to add a row (card 926, F6): edited where it is drawn by whoever may change the table.
  if (layout === 'form') return <FormLayout project={views.of.project} table={views.table} view={views.view} writes={views.writes} share={views.share} />;
  // A study asks what the view holds, one row at a time: what it is held to is what it asks.
  if (layout === 'study') {
    return (
      <>
        {above}
        <StudyLayout {...rows} of={views.of} answer={answerOf(rows.fields, by)} onChange={byHand === false ? undefined : onChange} />
      </>
    );
  }
  const unchanged = () => undefined;
  // What the view leaves out is not drawn as a column, nor as a line of a list or a card of a gallery. A row is still opened to the whole of it.
  const shown = { ...rows, fields: rows.fields.filter((field) => !views.hides.includes(field.name)) };
  // A table draws what every row has that the view shows among its columns.
  if (layout === 'table') shown.fields = [...shown.fields, ...views.stamps];
  // Rows that make a tree are set in under what they are under where the table is in the tree's order: neither sorted nor gathered.
  if (layout === 'table' && under && views.sorts.length === 0 && !views.group) shown.depth = depthsOf(shown.rows, all.rows, under);
  if (layout === 'table') {
    return <TableLayout {...shown} of={views.of} heads={{ ...views.heads, rows: all.rows, named: all.named }} lines={views.lines} wrap={views.wrap} adding={adding ?? false} onChange={onChange ?? unchanged} onAdd={onAdd ?? unchanged} byHand={byHand} reads={reads} sought={views.find} current={current} brings={brings} choose={choose} />;
  }
  // A list and a gallery say a record's fields side by side in the order the view's columns stand in.
  shown.fields = banded(shown.fields, all.groups, views.view.columns).flatMap((band) => band.fields);
  if (layout === 'calendar') {
    const day = by ?? 'created';
    const dated = rows.fields.find((field) => field.name === day && field.kind === 'date');
    return (
      <>
        {above}
        <CalendarLayout {...rows} by={day} onMove={dated && onChange ? (row, to) => onChange(row, dated, to) : undefined} />
      </>
    );
  }
  const named = rows.named ?? {};
  if (layout === 'order') {
    return (
      <>
        {above}
        <OrderLayout fields={rows.fields} rows={rows.rows} every={all.rows} named={named} by={by} doneBy={views.done} group={views.group} at={views.at} what={rows.what} onOpen={rows.onOpen} />
      </>
    );
  }
  const choice = layout === 'board' ? rows.fields.find((field) => field.name === by && field.kind === 'choice') : undefined;
  if (choice) {
    return (
      <>
        {above}
        <Bands
          rows={rows.rows}
          by={rows.fields.find((field) => field.name === views.group)}
          named={named}
          at={views.at}
          each={(only) => <ColumnsLayout {...rows} rows={only ?? rows.rows} by={choice} onChange={onChange} of={views.of} />}
        />
      </>
    );
  }
  if (layout === 'list') {
    // A list gathered by a field is a list under a head for each thing it names, one that names several in each.
    return (
      <div class="rows-page">
        {writing}
        <Bands rows={shown.rows} by={shown.fields.find((field) => field.name === views.group) ?? all.fields.find((field) => field.name === views.group)} named={named} at={views.at} each={(only) => <ListLayout {...shown} rows={only ?? shown.rows} />} />
      </div>
    );
  }
  return (
    <div class="rows-page">
      {writing}
      <GalleryLayout {...shown} />
    </div>
  );
}

/** What a new record is called, written where there is no table to write it in. */
function NewRow({ what, onDone }: { what: string; onDone: (title: string | null) => void }) {
  const [title, setTitle] = useState('');
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => input.current?.focus(), []);
  return (
    <form
      class="row"
      onSubmit={(event) => {
        event.preventDefault();
        onDone(title.trim() || null);
      }}
    >
      <input
        ref={input}
        class="grow"
        value={title}
        aria-label={`What the new ${what} is called`}
        placeholder={`What the new ${what} is called`}
        onInput={(event) => setTitle(event.currentTarget.value)}
        onKeyDown={(event) => event.key === 'Escape' && onDone(null)}
      />
      <button class="primary" disabled={!title.trim()}>
        Add
      </button>
      <button type="button" onClick={() => onDone(null)}>
        Cancel
      </button>
    </form>
  );
}

/**
 * The records in columns by a choice: a column for each thing that can be
 * chosen, and one for those with none. Carried to another column, a record
 * is given that choice.
 */
function ColumnsLayout({ fields, rows, by, onOpen, onChange, of, tint, current }: Rows & { by: Field; onChange?: (row: Row, field: Field, value: unknown) => void; of: { project: string; name: string } }) {
  // What sits beside this table, whose rows a column's head says where they are about the column.
  const sat = useBeside(of.project, of.name);
  const [carried, setCarried] = useState<string | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const called = titleField(fields);
  const chosen = (row: Row) => (typeof row.data[by.name] === 'string' ? (row.data[by.name] as string) : '');
  const columns = [...by.of, ...(rows.some((row) => !by.of.includes(chosen(row))) ? [''] : [])];
  const others = fields.filter((field) => field !== called && field !== by).slice(0, 2);
  const inColumn = (column: string) => rows.filter((row) => (by.of.includes(chosen(row)) ? chosen(row) : '') === column);
  // A record that comes to another column slides there, as a card on the board does (`cardslide.ts`); not while one is carried, nor the one let go by hand.
  const slid = useRef<HTMLDivElement>(null);
  const byHand = useRef<string | null>(null);
  useCardSlide(slid, arrangementOf(columns.map((column) => [column, inColumn(column).map((row) => row.id)])), carried !== null, byHand);
  return (
    <div class="board" ref={slid}>
      {columns.map((column) => {
        const here = inColumn(column);
        return (
          <section
            key={column}
            class={classes('column', over === column && 'over')}
            aria-label={column || `No ${by.name}`}
            onDragOver={(event) => {
              if (!carried || !onChange) return;
              event.preventDefault();
              if (over !== column) setOver(column);
            }}
            onDragLeave={(event) => {
              if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOver(null);
            }}
            onDrop={(event) => {
              event.preventDefault();
              const row = rows.find((one) => one.id === carried);
              setCarried(null);
              setOver(null);
              if (row && onChange && chosen(row) !== column) {
                byHand.current = row.id;
                onChange(row, by, column === '' ? null : column);
              }
            }}
          >
            <div class="column-head">
              <span class="grow column-name">
                {/* A choice's column is headed by its option, in its colour (`hues.ts`). */}
                <span>{column && by.kind === 'choice' ? <Tag of={column} field={by} /> : column || <span class="faint">none</span>}</span>
                <ColumnSetUp project={of.project} sat={sat} column={column} columns={columns} />
              </span>
              <span class="faint">{here.length}</span>
            </div>
            <div class="cards">
              {here.map((row) => {
                const tinted = tint?.(row);
                return (
                <article
                  key={row.id}
                  data-slides={row.id}
                  data-row={row.id}
                  aria-current={current === row.id || undefined}
                  class={classes('card', carried === row.id && 'dragging', tintClass(tinted?.row, 'row'))}
                  aria-description={tintsSaid(tinted, others.map((field) => field.name)) || undefined}
                  draggable={onChange !== undefined}
                  tabIndex={0}
                  onDragStart={(event) => {
                    event.dataTransfer?.setData('text/plain', row.id);
                    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
                    setCarried(row.id);
                  }}
                  onDragEnd={() => {
                    setCarried(null);
                    setOver(null);
                  }}
                  onClick={() => onOpen(row)}
                  onKeyDown={(event) => event.key === 'Enter' && onOpen(row)}
                >
                  <strong class="truncate">{String((called && row.data[called.name]) ?? row.id)}</strong>
                  {others.map((field) => {
                    const words = said(row.data[field.name]);
                    return words ? (
                      <div key={field.name} class="faint truncate">
                        <span class={tintClass(tinted?.cells[field.name], 'cell')}>{field.kind === 'choice' ? <Tag of={words} field={field} small /> : words}</span>
                      </div>
                    ) : null;
                  })}
                </article>
                );
              })}
            </div>
          </section>
        );
      })}
    </div>
  );
}
