// A table laid out as a table: its heads, its rows and its foot.
//
// Where the page reads its table a window at a time (`reads`, a table's
// own page and the drawer: `rowsread.ts`), the daemon sorts it, holds it
// to what the view is held to, gathers it into bands and counts it, and
// what is drawn is the rows on the screen and so many either side of
// them, with room above and below as tall as the rest would be
// (`window.ts`): the scrollbar is as long as every row the view shows,
// past a few million pixels a page of them at a time. What stands at the
// top of the screen stays there as rows above it are measured and read
// in. Where the page has its rows in hand (the board's table), they are
// sorted and gathered here, once for each order they are drawn in, and
// drawn a window at a time all the same: drawn whole, a few thousand cards
// were laid out again at every step of the wheel.
//
// Nothing here knows what the records are of. A column is a field, a
// cell is drawn and changed by the kind its field is (`table.tsx`), and
// what changing one does is whoever uses this to say.

import { Component, Fragment } from 'preact';
import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { frozen } from '../columns.ts';
import { columnHeld } from '../held.ts';
import { countDrawn } from '../drawn.ts';
import { called as figureCalled, figure, fits, meaning, written } from '../figures.ts';
import { banded, headed, headings } from '../groups.ts';
import { bandCalled, drawnBands } from '../ordered.ts';
import type { Band } from '../ordered.ts';
import type { Placed, Reading } from '../rowsread.ts';
import { isScopes } from '../scopes.ts';
import { heading, knownBy, named, namedAll, said, sorted, titleField } from '../table.ts';
import type { Field, Named, Row, Sort } from '../table.ts';
import { openNamed } from './relation.tsx';
import { signs } from './signs.tsx';
import { PAGED_SAID } from '../rowpage.ts';
import { classes, many } from '../util.ts';
import { anchorAt, drawn, keyOf, measured, paged, roomFor, rowAt, shifted, totalOf, yOf } from '../window.ts';
import { markSaid, said as liveSaid } from '../rowslive.ts';
import type { Mark } from '../rowslive.ts';
import type { Odd, Segment } from '../window.ts';
import { sizedStyle, widthOf } from '../widths.ts';
import { useStaying } from './frozen.ts';
import { keepGrid } from '../gridkeys.ts';
import { ColumnHead } from './headmenu.tsx';
import { sortsOf } from '../viewfilter.ts';
import type { Heads } from './headmenu.tsx';
import { useChoosing } from './iconpicker.tsx';
import type { Choosing } from './iconpicker.tsx';
import { BandHead, useBands, useCalled } from './ordered.tsx';
import { useKept } from './returned.tsx';
import { ScopesEdit, ScopesSaid } from './scopes.tsx';
import { AddHead, huesBy, useButtonsAdded, useShaping } from './shaping.tsx';
import { Editing, Shown, WITHIN_SAID } from './table.tsx';
import type { Rows } from './table.tsx';
import { WidthEdge } from './widths.tsx';
import { OpenFile } from './machinefile.tsx';
import { ButtonCell } from './pressed.tsx';
import { buttonsOf, columnWidth, heldAt, pinned } from '../buttons.ts';
import { opensFile } from '../machinefile.ts';
import { valueOf } from '../stamps.ts';
import { Twist } from '../ui.tsx';
import { pagedDrawing, Pager, usePages } from './pagedrows.tsx';
import { appearance } from '../appearancekept.ts';
import { pageSize, pagesOf } from '../paging.ts';
import { actorNamed } from '../actornamed.ts';
import { PLAIN, tintClass } from '../tinting.ts';
import { sweepFrom } from '../rowfound.ts';
import type { PagedDrawing } from './pagedrows.tsx';
import { usePicks } from './rowschoose.tsx';
import type { RowsChoosing } from './rowschoose.tsx';
import { count as chosenCount, has as isChosen } from '../rowschosen.ts';

/** How the page reads the table a window at a time: what it has read, and what the view is sorted by, which it reads by. */
export interface Reads {
  reading: Reading;
  sort: Sort[];
  setSort: (next: Sort[]) => void;
  /** Bands start folded, and each is read once it is opened: a table past `SMALL` rows. */
  large: boolean;
}

interface TableProps extends Rows {
  lines: boolean;
  wrap: boolean;
  /** A new row is being written, asked for from outside the table. */
  adding: boolean;
  onChange: (row: Row, field: Field, value: unknown) => void;
  /** A new record with this title, or none when the writing was given up. What was added, by its id, is brought into view where it is on another page. */
  onAdd: (title: string | null) => unknown;
  /** Which table this is, so that whoever may can choose a column's icon here and change the view from a column's head. Not said, the icons are drawn and none is chosen. */
  of?: Choosing;
  /** What the heads of its columns go by: the view being looked at and what changes it. Not said, a head sorts and does nothing else. */
  heads?: Heads;
  /** `false` where its rows are not written by hand (`byhand.ts`): no cell is changed where it is and no row is added here. */
  byHand?: boolean;
  /** Where the rows are read a window at a time; not said, `rows` are every row and are all drawn. */
  reads?: Reads;
  /** `rows` come in the order their view says (a board's `sort`), which stands where no column is sorted; not said, they stand by number. */
  ordered?: boolean;
  /** The words searched for among the rows, where any are: other words show other rows, and a page read a page at a time goes back to the first. */
  sought?: string;
  /** The row marked as the one somebody asked to see (a pipeline a table's Fed by opened), by its id: brought into view once as it is asked. */
  current?: string | null;
  /** Whether the table is brought to `current` as it is asked (the default), or `current` is only marked: a row's drawer
   *  opened over a table already showing leaves the table where it is (card 976, `records.tsx`). */
  brings?: boolean;
  /** Where rows may be chosen to be acted on together (`rowschoose.tsx`): what is chosen and what chooses. */
  choose?: RowsChoosing;
}

/** A choice of the reader's that is kept in this browser. */
function keptHere(key: string): string[] {
  try {
    const read: unknown = JSON.parse(localStorage.getItem(key) ?? '[]');
    return Array.isArray(read) ? read.map(String) : [];
  } catch {
    return [];
  }
}
function keepHere(key: string, value: string[]): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    /* not remembered */
  }
}

/**
 * Which bands the reader folded, kept in their browser: as `useBands`
 * keeps them where bands start open, and which they opened where every
 * band starts folded (a table past `SMALL` rows, whose bands are read as
 * each is opened).
 */
function useFolds(at: string, startsFolded: boolean): { shut: (band: string) => boolean; fold: (band: string) => void } {
  const key = startsFolded ? `client.bands.opened.${at}` : `client.bands.${at}`;
  const [turned, setTurned] = useState<{ key: string; list: string[] }>(() => ({ key, list: keptHere(key) }));
  const list = turned.key === key ? turned.list : keptHere(key);
  return {
    shut: (band) => list.includes(band) !== startsFolded,
    fold: (band) => {
      const next = list.includes(band) ? list.filter((one) => one !== band) : [...list, band];
      setTurned({ key, list: next });
      keepHere(key, next);
    },
  };
}

/** How tall a row and a band's head are taken to be before one was drawn. */
const FIRST = 34;

/**
 * A row a record, a column a field. A cell is pressed to change it, and a
 * column's head for what can be done with the column (`headmenu.tsx`).
 * The view being looked at says the order the columns stand in, which of
 * them stay while the rest are scrolled sideways, what the rows are
 * gathered by, what it is sorted by and the figure at the foot of a
 * column.
 */
export function TableLayout(props: TableProps) {
  // Counted, so that a check holds it to not being drawn again while the pointer moves over it (`boardrows.mjs`).
  countDrawn('table');
  const { people, what, heads, reads } = props;
  const view = heads?.view;
  // The columns under their headings, where the table says groups: those in none first, and in each the order the view says.
  // A button stands at the right edge, whatever the view's order says, so that it is in reach however wide the table is (`buttons.ts`).
  const { rest: unpinned, buttons: pinnedButtons } = pinned(props.fields);
  const buttons = props.of ? pinnedButtons : [];
  const pressing = props.of ? { project: props.of.project, name: props.of.name, fields: heads?.fields ?? props.fields } : null;
  const bands = banded(unpinned, props.groups, view?.columns);
  const fields = bands.flatMap((band) => band.fields);
  const drawnColumns = fields.map((field) => field.name);
  // Where a group begins, which is marked down the table.
  const begins = new Set(bands.slice(1).map((band) => band.fields[0]!.name));
  // What the view is sorted by, one column after another: a change of it is a change of the view (`drafts.ts`).
  const own = (next: Sort[]) => heads?.change((was) => ({ name: was.name, kind: was.kind, sort: null, sorts: next.length > 0 ? next : null }));
  const [sort, setSort] = reads ? [reads.sort, reads.setSort] : [sortsOf(view), own];
  const [editing, setEditing] = useState<{ row: string; field: string; band: string } | null>(null);
  const [writing, setWriting] = useState(false);
  // The rows that are opened into what is under them; where the page says what they are kept by (`openedAs`), kept by
  // the tab, so that a tab shown again has them open as it was left.
  const keptOpened = useKept<string[]>(`rows.opened:${props.openedAs ?? ''}`, () => [...(props.openFirst ?? [])]);
  const ownOpened = useState<string[]>(() => [...(props.openFirst ?? [])]);
  const [opened, setOpened] = props.openedAs !== undefined ? keptOpened : ownOpened;
  const title = titleField(fields);
  // A table that says what its records are called by (`calls`: an attempt by its card and contender) has them called
  // so in the column of their title too, and never by the title, which may be what something finds one by.
  const calledBy = heads?.fields ?? props.fields;
  const calls = title?.name === 'title' && calledBy.some((field) => (field.calls ?? 0) > 0);
  const shownIn = (row: Row, field: Field, value: unknown) =>
    props.drawnBy?.[field.name] ? props.drawnBy[field.name]!(row) : field === title && calls ? <span class="cell-called">{knownBy(row, calledBy)}</span> : <Shown field={field} value={value} people={people} others={props.named} withheld={row.withheld?.[field.name]} />;
  // A table whose rows are written only by what keeps it is read here: its cells are words, and nothing adds a row.
  const hand = props.byHand !== false;
  const adding = hand && (props.adding || writing);
  const choosing = useChoosing(props.of);
  // Whoever may add a column has a place for it after the last head, and every row a cell under that.
  // A table whose rows are not written by hand is given buttons only: a button changes no row by being there.
  const buttonsOnly = useButtonsAdded(props.of);
  // A choice's options are given colours from a cell's dropdown by whoever may change the table's columns (`hues.ts`).
  const hues = huesBy(props.of);
  const adds = (useShaping(props.of) || buttonsOnly) && heads !== undefined && props.of !== undefined;
  const wide = fields.length + (adds ? 1 : 0) + buttons.length;
  // Each button column's cells, held to the right edge: the last at it, each before it as far in as those after it are
  // wide, each as wide as its buttons (`columnWidth`), and its heading not shown where the view says so (card 882).
  const unheaded = view?.unheaded ?? [];
  const pinned_ = buttons.map((field) => ({ buttons: buttonsOf(field), headed: !unheaded.includes(field.name) }));
  const pinsAt = heldAt(pinned_);
  const pinStyle = (nth: number) => `--right:${pinsAt[nth]};--bw:${columnWidth(pinned_[nth]!.buttons, pinned_[nth]!.headed)}`;
  const pins = (cell: (field: Field, style: string) => ComponentChildren) => buttons.map((field, nth) => cell(field, pinStyle(nth)));
  // The + that adds a column, held to the right edge before the buttons (card 1088): in sight wherever it is scrolled.
  const addsStyle = `--right:${pinned_.length === 0 ? '0px' : `calc(${pinned_.map((one) => columnWidth(one.buttons, one.headed)).join(' + ')})`}`;
  // The columns that stay while the rest are scrolled sideways, each told where it begins.
  const { table, stay, left } = useStaying(frozen(drawnColumns, view?.freezes), drawnColumns.join(' '));
  // How wide each column is where the view says (`widths.ts`): its cells say so, by the size of the reader's text.
  const widths = fields.map((field) => widthOf(view, field.name));
  // Read a window at a time, a column the view says nothing of is as wide as the widest it has been drawn: the rows drawn change as it is scrolled.
  const [least, setLeast] = useKept<Record<string, number>>('rows.widths', {});
  const stays = (nth: number, more?: string | false) => classes(more, nth < stay && 'frozen', nth === stay - 1 && 'frozen-last');
  const from = (nth: number) => (nth < stay ? `left:calc(${left[nth] ?? 0}px - var(--side, 0px))` : undefined);
  // A column's own cells: where it begins if it stays, and how wide it is; a heading over several is as wide as they are.
  const cell = (nth: number, more?: string | false) => classes(stays(nth, more), widths[nth] !== null && 'sized');
  const put = (nth: number) => [from(nth), sizedStyle(widths[nth] ?? null)].filter(Boolean).join(';') || undefined;
  // Said as a property its class reads (`.least`, `widths.css`), which a width held beats.
  const leastOf = (nth: number) => (widths[nth] === null ? least[fields[nth]!.name] : undefined);
  const headPut = (nth: number) => [put(nth), leastOf(nth) ? `--least:${leastOf(nth)}px` : null].filter(Boolean).join(';') || undefined;
  // Whoever may save a view drags a column's edge to make it wider or narrower.
  const resizes = choosing !== null && heads !== undefined;
  // The rows under a line for each thing the field they are gathered by says, where the view says one.
  const by = view?.group ? heads?.fields.find((field) => field.name === view.group) : undefined;
  const all = useDrawing(reads, by, props, fields, sort);
  // Read a page at a time, as its view says or, where it says nothing, as its reader has it (`paging.ts`), each band is
  // held to the page it is on (`pagedrows.tsx`): only that page is drawn and read. The page goes back to the first once
  // the view shows other rows: another filter, sort, size, group or words searched for.
  const size = heads ? pageSize(view?.pages, 'table', appearance.value.rows) : null;
  const sizes = heads && { said: view?.pages ?? null, as: 'table' as const, onPages: (pages: number | null) => void heads.change((was) => ({ name: was.name, kind: was.kind, pages })) };
  const pages = usePages(JSON.stringify([heads?.at ?? '', size, sort, view?.filter ?? view?.only ?? null, view?.group ?? null, props.sought?.trim() ?? '']));
  const counted = reads?.reading.counted ?? null;
  const drawing = size ? pagedDrawing(all, size, pages, counted?.whole ?? true, sizes) : all;
  // Rows chosen to be acted on together, where the page lets them be: a box at each row's start and in the head.
  const picks = usePicks(props.choose, drawing);
  const anyChosen = props.choose && chosenCount(props.choose.chosen, props.choose.shown) > 0;
  // The figures at the feet of the columns, where the view says any of a column that is drawn.
  const figures = fields.map((field) => ({ field, which: view?.figures?.[field.name] })).filter((one) => one.which && fits(one.field.kind, one.which));

  const same = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);
  const change = (row: Row, field: Field, next: unknown) => {
    setEditing(null);
    if (next === undefined || same(next, row.data[field.name])) return;
    // What a record must have is not taken from it by leaving a cell empty.
    if (field.required && said(next).trim() === '') return;
    props.onChange(row, field, next);
  };
  // What every row is drawn from beside its own record: a row is drawn again only where this or the row changed, so that a
  // table scrolled draws the rows coming into the window and none of those already in it.
  // What colours a row is one function while the view's rules are the same (`useTint`): rules changed draw every row again.
  const shape = [...fields, ...buttons, pressing?.fields, props.groups, ...widths, stay, ...left, title, calledBy, calls, people, props.named, props.within, props.opens, props.turnSaid, props.drawnBy, props.onChange, props.onOpen, props.of, what, hand, adds, editing, opened, props.tint, props.current, props.depth, !!picks];
  const shaped = useRef<{ was: unknown[]; turn: number }>({ was: [], turn: 0 });
  if (shape.length !== shaped.current.was.length || shape.some((one, at) => one !== shaped.current.was[at])) shaped.current = { was: shape, turn: shaped.current.turn + 1 };
  const turn = shaped.current.turn;
  const line = (row: Row, band: string, rank?: number, kept?: string, mark?: Mark, marked?: boolean) => {
    const chosen = props.choose ? isChosen(props.choose.chosen, row.id) : false;
    return <Kept key={`${band} ${row.id}`} same={[turn, row, band, rank, kept, mark, marked, chosen]} draw={() => drawLine(row, band, rank, kept, mark, marked, chosen)} />;
  };
  /** One row. A record that holds several of what the rows are gathered by is drawn under each, and is one record all the same. */
  const drawLine = (row: Row, band: string, rank?: number, kept?: string, mark?: Mark, marked?: boolean, chosen = false) => {
    // Counted for the checks, which hold a change of one row to drawing that row alone (`hovering.mjs`).
    countDrawn('row');
    // A row opens into what is under it where there is something: every row, unless the table says which (`opens`).
    const turns = props.within !== undefined && (!props.opens || props.opens(row));
    const isOpen = turns && opened.includes(row.id);
    const called = said(title && row.data[title.name]) || row.id;
    // Worked out once for the row as it was read, and kept with it (`tinting.ts`): never at a frame.
    const tinted = props.tint?.(row) ?? PLAIN;
    return (
      <Fragment>
        {/* A row that changed is drawn where it is: marked where it would now stand elsewhere, struck where the view no longer shows it. */}
        <tr data-row={row.id} data-rank={rank} data-band={kept} data-live={mark} aria-current={props.current === row.id || undefined} ref={props.current === row.id ? sweepFrom : undefined} class={classes(mark && `grid-${mark === 'moved' ? 'moved' : 'struck'}`, marked && 'grid-gone-to', chosen && 'grid-chosen', tintClass(tinted.row, 'row'))} aria-selected={picks ? chosen : undefined} title={mark ? markSaid(mark) : undefined} aria-description={tinted.row?.said}>
          {fields.map((field, nth) => {
            // What every row has is read from the row, and is nobody's to change (`stamps.ts`).
            const value = valueOf(row, field);
            const writes = hand && !field.stamp;
            const here = editing?.row === row.id && editing.field === field.name && editing.band === band;
            // Of rows that make a tree, its title is set in under the row it is under (`rowtree.ts`).
            const deep = field === title ? (props.depth?.get(row.id) ?? 0) : 0;
            return (
              <td
                key={field.name}
                style={deep > 0 ? [put(nth), `--depth:${deep}`].filter(Boolean).join(';') : put(nth)}
                class={cell(nth, classes(picks && nth === 0 && 'grid-chooses', field === title && 'grid-title', field === title && props.within && 'grid-turns', deep > 0 && 'grid-nested', here && 'editing', begins.has(field.name) && 'band-first', tintClass(tinted.cells[field.name], 'cell')))}
                aria-description={tinted.cells[field.name]?.said}
                data-depth={deep > 0 ? deep : undefined}
              >
                {picks && nth === 0 && picks.box(row.id, kept ?? keyOf(null), rank ?? 0, called, chosen)}
                {field === title && turns && (
                  <button
                    class="grid-turn"
                    aria-expanded={isOpen}
                    aria-label={`${isOpen ? 'Close' : 'Open'} what is in ${called}`}
                    title={props.turnSaid ?? WITHIN_SAID}
                    onClick={() => setOpened(isOpen ? opened.filter((one) => one !== row.id) : [...opened, row.id])}
                  >
                    <Twist open={isOpen} />
                  </button>
                )}
                {field.kind === 'flag' ? (
                  <label class="cell">
                    <input type="checkbox" tabIndex={-1} aria-label={heading(field)} checked={value === true} disabled={!hand} onChange={(event) => props.onChange(row, field, event.currentTarget.checked)} />
                  </label>
                ) : here && isScopes(field) ? (
                  // A list of scopes is filled a line at a time, each written as it is changed, in a panel that stays.
                  <ScopesEdit field={field} value={value} called={called} onChange={(next) => props.onChange(row, field, next)} onClose={() => setEditing(null)} />
                ) : here ? (
                  <Editing project={props.of?.project} field={field} value={value} people={people} others={props.named} self={row.id} withheld={row.withheld?.[field.name]} onHue={hues && ((option, hue) => hues(field.name, option, hue))} onDone={(next) => change(row, field, next)} />
                ) : writes ? (
                  <button
                    class="cell"
                    tabIndex={-1}
                    aria-label={`${heading(field)} of ${said(title && row.data[title.name]) || row.id}`}
                    onClick={(event) => {
                      // A relation's words are a link to what they name; the rest of the cell is how its value is chosen.
                      if (props.of && openedFrom(event, field, props.of.project, props.named ?? {})) return;
                      setEditing({ row: row.id, field: field.name, band });
                    }}
                  >
                    <span class={classes('cell-words', relation(field) && props.of && 'cell-linked')}>
                      {isScopes(field) ? <ScopesSaid field={field} value={value} /> : shownIn(row, field, value)}
                    </span>
                  </button>
                ) : (
                  // A row nobody writes by hand is opened by its title, as its Open is pressed: there is nothing to change in it.
                  <div
                    class={classes('cell read', field === title && !hand && 'cell-opens')}
                    tabIndex={-1}
                    onClick={(event) => {
                      // What a relation names is opened by a press on it, here as in a cell that is written (card 1096).
                      if (props.of && openedFrom(event, field, props.of.project, props.named ?? {})) return;
                      // With Ctrl or Cmd, as its Open, in a tab of its own (card 1103).
                      if (field === title && !hand) props.onOpen(row, event.ctrlKey || event.metaKey);
                    }}
                  >
                    <span class={classes('cell-words', relation(field) && props.of && 'cell-linked')}>
                      {isScopes(field) ? <ScopesSaid field={field} value={value} /> : shownIn(row, field, value)}
                    </span>
                  </div>
                )}
                {field === title && mark && <span class="grid-live-said faint">{markSaid(mark)}</span>}
                {/* Its page says something (card 1114): marked after its title, as Notion marks a database page with words in it. */}
                {field === title && row.paged && !here && (
                  <span class="grid-paged" role="img" aria-label={PAGED_SAID} title={PAGED_SAID}>
                    {signs.page(13)}
                  </span>
                )}
                {/* What a relation names is opened from its cell, as a row is from its title's (`relation.tsx`). */}
                {relation(field) && !here && props.of && <OpensNamed project={props.of.project} field={field} value={value} named={props.named ?? {}} />}
                {/* Words that say where a file is open it in a tab of its own (`machinefile.ts`). */}
                {!here && typeof value === 'string' && opensFile(field) && <OpenFile class="grid-open-file" path={value} project={props.of?.project} label={heading(field)} />}
                {field === title && !here && (
                  <button
                    class="grid-open"
                    aria-label={`Open ${said(value) || row.id}`}
                    title={`Open this ${what}`}
                    onClick={(event) => props.onOpen(row, event.ctrlKey || event.metaKey)}
                    onAuxClick={(event) => event.button === 1 && props.onOpen(row, true)}
                  >
                    {/* The word at a desk; on a phone, where the title's room is short, the arrow alone (`phone.css`). */}
                    <span class="grid-open-words">Open</span>
                    <span class="grid-open-mark" aria-hidden="true">
                      {signs.openOut(16)}
                    </span>
                  </button>
                )}
              </td>
            );
          })}
          {adds && <td class="grid-adds" style={addsStyle} aria-hidden="true" />}
          {pressing &&
            pins((field, style) => (
              <td key={field.name} class="grid-button" style={style}>
                <ButtonCell field={field} row={row} at={pressing} />
              </td>
            ))}
        </tr>
        {isOpen && (
          <tr class="grid-within">
            <td colSpan={wide}>{props.within!(row)}</td>
          </tr>
        )}
      </Fragment>
    );
  };
  // A row added here on another page, or one gone to, has its page turned to, and is brought into view there.
  const [came, setCame] = useState<string | null>(null);
  const placedHere = !reads && came !== null ? placedIn(all, came) : null;
  const placing = (): Placed | null => (reads ? reads.reading.placed : placedHere);
  useLayoutEffect(() => {
    const placed = size ? placing() : null;
    if (!size || !placed) return;
    const page = Math.floor(placed.to / size);
    if (pages.at(placed.key) !== page) pages.go(placed.key, page);
  });
  const added = async (title: string | null) => {
    const id = await props.onAdd(title);
    // Fewer rows than a page, they were all drawn.
    if (typeof id !== 'string' || !size || count < size) return;
    if (reads) void reads.reading.goTo(id, false);
    else setCame(id);
  };
  // A page turned has its rows from the top, as a page of a book does.
  const page = size && !by ? pages.at(keyOf(null)) : 0;
  const place = { page, placed: placing, took: () => (reads ? reads.reading.took() : setCame(null)) };
  const windowed = useWindowed(drawing, reads?.reading, place, props, wide, line, (most) => setLeast((was) => (Object.entries(most).every(([name, width]) => (was[name] ?? 0) >= width) ? was : { ...was, ...Object.fromEntries(Object.entries(most).map(([name, width]) => [name, Math.max(width, was[name] ?? 0)])) })));
  // A cell left by Enter or Escape has the keyboard back once it is drawn again (`gridkeys.ts`).
  useEffect(() => (windowed.scroller.current ? keepGrid(windowed.scroller.current) : undefined), []);
  // The row somebody asked to see is brought into view once it is drawn, each time it is asked.
  useEffect(() => {
    if (props.current && props.brings !== false) windowed.scroller.current?.querySelector(`tr[data-row="${CSS.escape(props.current)}"]`)?.scrollIntoView({ block: 'nearest' });
  }, [props.current, props.rows.length > 0]);
  const count = counted ? counted.count : props.rows.length;
  return (
    <div
      class={classes('grid-scroll', windowed.paging && 'grid-paged')}
      ref={windowed.scroller}
      onScroll={windowed.onScroll}
      // Drawn a window at a time, it takes the keys that scroll (Home, End, a page at a time) where it is pressed, and has the keyboard back where a row that had it is no longer drawn.
      // It is the one stop of Tab in the table: the arrows go into its cells from it, each cell tabbed past (`gridkeys.ts`).
      tabIndex={0}
      onFocusIn={windowed.focused}
      onKeyDown={picks?.keyed}
      data-scrolls-itself={windowed.paging ? '' : undefined}
    >
      {windowed.live}
      <table ref={table} role="grid" class={classes('grid', props.lines && 'lined', props.wrap && 'wrapped', headed(bands) && 'banded', picks && 'grid-choosable', anyChosen && 'grid-choosing')} aria-multiselectable={picks ? true : undefined} data-windowed={reads ? '' : undefined}>
        <thead>
          {headed(bands) && (
            <tr class="grid-bands">
              {headings(bands, stay).map((band) => (
                <th key={`${band.name ?? ''} ${band.from}`} style={from(band.from)} class={stays(band.from + band.span - 1, classes('grid-band', band.begins && 'band-first'))} colSpan={band.span} scope="colgroup">
                  {band.name && <span class="truncate">{band.name}</span>}
                </th>
              ))}
              {/* Over the place a column is added from: no heading, and no head. */}
              {adds && <td class="grid-adds" style={addsStyle} aria-hidden="true" />}
              {pins((field, style) => <td key={field.name} class="grid-button" style={style} aria-hidden="true" />)}
            </tr>
          )}
          <tr>
            {fields.map((field, nth) => (
              <th key={field.name} data-column={field.name} style={headPut(nth)} class={cell(nth, classes(picks && nth === 0 && 'grid-chooses', field === title && 'grid-title', begins.has(field.name) && 'band-first', !!leastOf(nth) && 'least'))} aria-sort={sort[0]?.field === field.name ? (sort[0].down ? 'descending' : 'ascending') : 'none'}>
                {picks && nth === 0 && picks.head()}
                <ColumnHead
                  field={field}
                  known={field === title}
                  sort={sort}
                  onSort={setSort}
                  choosing={choosing}
                  where={props.of}
                  heads={heads}
                  among={(bands.find((band) => band.fields.includes(field))?.fields ?? []).filter((one) => one !== title).map((one) => one.name)}
                />
                {resizes && heads && <WidthEdge name={field.name} called={heading(field)} nth={nth} width={widths[nth] ?? null} change={heads.change} />}
              </th>
            ))}
            {adds && heads && props.of && (
              <th class="grid-adds" style={addsStyle}>
                <AddHead of={props.of} fields={heads.fields} groups={heads.groups} chosen={heads.order_chosen} view={heads.view} only={buttonsOnly ? ['button'] : undefined} />
              </th>
            )}
            {pins((field, style) => (
              <th key={field.name} data-column={field.name} class={classes('grid-button', unheaded.includes(field.name) && 'unheaded')} style={style}>
                <ColumnHead field={field} known={false} sort={sort} onSort={setSort} choosing={choosing} where={props.of} heads={heads} among={[]} />
              </th>
            ))}
          </tr>
        </thead>
        <tbody ref={windowed.body} onClickCapture={picks?.clicked} onPointerDown={picks?.pressed}>
          {windowed.drawn}
          {adding && (
            <tr>
              <td class="grid-title editing" colSpan={wide}>
                <Editing
                  field={title ?? fields[0]!}
                  value=""
                  people={people}
                  onDone={(next) => {
                    setWriting(false);
                    const words = typeof next === 'string' ? next.trim() : '';
                    void added(words === '' ? null : words);
                  }}
                />
              </td>
            </tr>
          )}
        </tbody>
        <tfoot>
          <tr>
            <td colSpan={wide}>
              {hand && (
                <button class="grid-new" onClick={() => setWriting(true)}>
                  + New {what}
                </button>
              )}
              <span class="grid-count faint" data-counted={reads ? (counted ? (counted.whole ? 'whole' : 'part') : 'not yet') : undefined}>
                {counted && !counted.whole ? 'at least ' : ''}
                {count.toLocaleString()} {count === 1 ? what : many(what)}
              </span>
              {(drawing.more ?? 0) > 0 && (
                <span class="grid-count faint grid-more-bands">
                  and {drawing.more} more {drawing.more === 1 ? 'group' : 'groups'}
                </span>
              )}
              {reads?.reading.error && <span class="grid-count faint grid-unread">{reads.reading.error}</span>}
              {/* Read a page at a time and gathered by no column, the pager stands at the table's foot, where it has more than one page; a band's beside its head. */}
              {size && pagesOf(count, size) > 1 && !drawing.bands.some((band) => band.headed) && (
                <Pager of={keyOf(null)} page={pages.at(keyOf(null))} count={count} size={size} whole={counted?.whole ?? true} sizes={sizes} go={(next) => pages.go(keyOf(null), next)} />
              )}
            </td>
          </tr>
          {/* A figure at the foot of each column the view says one of, of the rows it shows: there only where some column says one, and it stays at the table's foot as the heads stay at its top. */}
          {figures.length > 0 && (
            <tr class="grid-figures">
              {fields.map((field, nth) => {
                const which = figures.find((one) => one.field === field)?.which;
                // Counted by the daemon where it reads a window at a time: over every row the view shows, so far where it is not through.
                const value = reads ? (counted?.figures[field.name] ?? null) : which ? figure(props.rows, field, which) : null;
                return (
                  <td key={field.name} style={put(nth)} class={cell(nth, begins.has(field.name) && 'band-first')} data-figure={which ? field.name : undefined} title={which ? meaning(which) : undefined}>
                    {which && (
                      <span class="grid-figure">
                        <span class="faint">{figureCalled(which)}</span> {reads && !counted ? '…' : written(value, field.kind, which)}
                        {counted && !counted.whole ? '…' : ''}
                      </span>
                    )}
                  </td>
                );
              })}
              {adds && <td class="grid-adds" style={addsStyle} aria-hidden="true" />}
              {pins((field, style) => <td key={field.name} class="grid-button" style={style} />)}
            </tr>
          )}
        </tfoot>
      </table>
    </div>
  );
}

/**
 * What a table drawn a window at a time draws from: its bands in order
 * (of a view gathered by no column, one with no head), how many rows each
 * has and whether it is open, a band's head, and the row at a rank of a
 * band where it is in hand.
 */
type Drawing = PagedDrawing;

/**
 * The bands and rows a table draws: as the daemon counted and is reading
 * them, or, where the page has them all in hand (the board's table), as
 * they are gathered and sorted here, once for each order they are drawn
 * in and never at each frame they are scrolled through.
 */
function useDrawing(reads: Reads | undefined, by: Field | undefined, props: TableProps, fields: Field[], sort: Sort[]): Drawing {
  const heads = props.heads;
  const named = props.named ?? {};
  const counted = reads?.reading.counted ?? null;
  const bandsSaid = counted?.bands && by && counted.bands.some((band) => band.key !== '') ? counted.bands : null;
  const folds = useFolds(heads?.at ?? '', reads?.large ?? false);
  const called = useCalled(bandsSaid ? by : undefined, (bandsSaid ?? []).map((band) => ({ id: band.key, number: 0, data: { [by?.name ?? '']: band.key }, position: 0, created: 0, updated: 0 })));
  const order = fields.map((field) => field.name).join(' ');
  // Gathered from the rows in the view's sort, so that a text's bands follow it (card 1195), as the daemon's do.
  const inSort = useMemo(() => (reads || sort.length === 0 ? null : sorted(props.rows, fields, sort)), [!!reads, props.rows, JSON.stringify(sort), order]);
  const gathered = useBands(reads ? NO_ROWS : (inSort ?? props.rows), reads ? undefined : by, named, heads?.at ?? '', inSort !== null);
  const inHand = useMemo(() => {
    if (reads) return new Map<string, { band: Band | null; rows: Row[] }>();
    const inOrder = (rows: Row[]) => (sort.length > 0 || !props.ordered ? sorted(rows, fields, sort) : rows);
    if (gathered.all && by) return new Map(drawnBands(gathered.all).drawn.map((band) => [keyOf(band.key), { band, rows: inOrder(band.rows) }]));
    return new Map([[keyOf(null), { band: null, rows: inOrder(props.rows) }]]);
  }, [!!reads, props.rows, gathered.all, by, JSON.stringify(sort), order, props.ordered]);
  if (!reads) {
    return {
      more: gathered.all && by ? drawnBands(gathered.all).more : 0,
      bands: [...inHand.entries()].map(([key, { band, rows }]) => ({ key, count: rows.length, open: !band || !gathered.folded.includes(band.key), headed: band !== null })),
      head: (key) => {
        const band = inHand.get(key)?.band;
        if (!band || !by) return null;
        return <BandHead band={band} by={by} shut={gathered.folded.includes(band.key)} onFold={() => gathered.fold(band.key)} />;
      },
      rowAt: (key, rank) => inHand.get(key)?.rows[rank],
      unfold: (key) => {
        const band = inHand.get(key)?.band;
        if (band && gathered.folded.includes(band.key)) gathered.fold(band.key);
      },
    };
  }
  // At most so many bands drawn, the rest counted at the foot with those the daemon did not say (card 1094).
  const drawnSaid = bandsSaid ? drawnBands(bandsSaid) : null;
  return {
    more: (drawnSaid?.more ?? 0) + (bandsSaid ? (counted?.more_bands ?? 0) : 0),
    bands: drawnSaid
      ? drawnSaid.drawn.map((band) => ({ key: keyOf(band.key), count: band.count, open: !folds.shut(band.key), headed: true }))
      : [{ key: keyOf(null), count: counted?.count ?? 0, open: true, headed: false }],
    head: (key) => {
      const said = bandsSaid?.find((one) => keyOf(one.key) === key);
      if (!said || !by) return null;
      return <BandHead band={{ key: said.key, ...bandCalled(said.key, by, named, called, actorNamed), rows: [] }} count={said.count} by={by} shut={folds.shut(said.key)} onFold={() => folds.fold(said.key)} />;
    },
    // Each row with the reader's own changes made over it until what is read has caught up with them (`rowsheld.ts`).
    rowAt: (key, rank) => {
      const row = rowAt(reads.reading.bands[key]?.runs ?? [], rank);
      return row && reads.reading.drawn(row);
    },
    unfold: (key) => {
      const band = bandOf(key) ?? '';
      if (folds.shut(band)) folds.fold(band);
    },
  };
}
const NO_ROWS: Row[] = [];

/** Where a row in hand stands among those drawn, where it is there: to be brought into view. */
function placedIn(drawing: Drawing, id: string): Placed | null {
  for (const band of drawing.bands) {
    for (let to = 0; to < band.count; to++) if (drawing.rowAt(band.key, to)?.id === id) return { key: band.key, id, from: null, to };
  }
  return null;
}

/** Where the reader is: what scrolls, where the room's top stands among the rows, and how much is on the screen below the heads. */
interface Place {
  top: number;
  base: number;
  view: number;
  /** Where the rows begin inside what scrolls: under the heads. */
  head: number;
}

/**
 * The rows drawn a window at a time: the room above and below them, the
 * heads of the bands, the rows in hand and the room of each still to be
 * read, and what scrolling does to them. Where they are read as they are
 * wanted (`reading`), what is drawn is asked for, and what changed since
 * is marked and counted.
 */
function useWindowed(
  drawing: Drawing,
  reading: Reading | undefined,
  going: { page: number; placed: () => Placed | null; took: () => void },
  props: TableProps,
  wide: number,
  line: (row: Row, band: string, rank?: number, kept?: string, mark?: Mark, marked?: boolean) => ComponentChildren,
  widest: (most: Record<string, number>) => void,
) {
  const scroller = useRef<HTMLDivElement>(null);
  const body = useRef<HTMLTableSectionElement>(null);
  // The scrollbar beside the rows alone, never over the head (card 977): its track begins where the head ends, as tall as
  // it is measured, said as `--grid-head` (`table.css`), and again as the head changes height (a group's headings, a size).
  useEffect(() => {
    const box = scroller.current;
    const head = box?.querySelector(':scope > table > thead');
    if (!box || !head) return;
    const said = () => box.style.setProperty('--grid-head', `${head.getBoundingClientRect().height}px`);
    said();
    const sized = new ResizeObserver(said);
    sized.observe(head);
    return () => sized.disconnect();
  }, []);
  const [place, setPlace] = useKept<Place>('rows.place', { top: 0, base: 0, view: 800, head: FIRST });
  // How tall a row is (the first drawn, measured), a band's head, and the rows measured otherwise, by band.
  const [sizes, setSizes] = useKept<{ each: number; head: number; odd: Record<string, Odd> }>('rows.sizes', { each: FIRST, head: FIRST, odd: {} });
  const segments: Segment[] = drawing.bands.map((band) => ({ key: band.key, head: band.headed ? sizes.head : 0, count: band.count, open: band.open, odd: sizes.odd[band.key] ?? [] }));
  const count = drawing.bands.reduce((all, band) => all + band.count, 0);
  const total = totalOf(segments, sizes.each);
  const room = roomFor(total);
  const y0 = place.top + place.base;
  const shown = drawn(segments, sizes.each, y0, y0 + place.view);
  // Where the page puts what scrolls itself: what it set is no move of the reader's.
  const putting = useRef<number | null>(null);
  const was = useRef<{ segments: Segment[]; each: number } | null>(null);

  // The rows of what is drawn, asked for as they are wanted.
  useEffect(() => {
    if (!reading) return;
    for (const piece of shown.pieces) {
      if (piece.head) continue;
      // Of a page, its ranks are among every row of the band from where the page begins.
      const span = drawing.span?.(piece.key) ?? null;
      const from = span?.from ?? 0;
      reading.want(bandOf(piece.key), piece.from + from, piece.to + from, span);
    }
  });

  const read = () => {
    const box = scroller.current;
    const rows = body.current;
    if (!box || !rows) return;
    const top = box.scrollTop;
    const head = rows.getBoundingClientRect().top - box.getBoundingClientRect().top + top;
    // Where the page put what scrolls itself is where the reader was: what it set is no move of theirs.
    const from = putting.current === null ? place : { top: putting.current, base: place.base };
    putting.current = null;
    const next = paged(from, top, total, Math.max(1, box.clientHeight - head));
    if (next.put !== undefined) {
      putting.current = next.put;
      box.scrollTop = next.put;
    }
    const now = { top: next.put ?? top, base: next.base, view: box.clientHeight - head, head };
    if (now.top !== place.top || now.base !== place.base || now.view !== place.view || now.head !== place.head) setPlace(now);
  };

  // Measured as it is drawn: what is on the screen, how tall rows are, and how wide each column has been.
  useLayoutEffect(() => {
    const box = scroller.current;
    const rows = body.current;
    if (!box || !rows) return;
    let { each, head } = sizes;
    const odd = { ...sizes.odd };
    const lines = [...rows.querySelectorAll<HTMLTableRowElement>(':scope > tr[data-rank]')];
    const tall = (row: HTMLTableRowElement) => {
      const next = row.nextElementSibling;
      return row.getBoundingClientRect().height + (next instanceof HTMLTableRowElement && next.classList.contains('grid-within') ? next.getBoundingClientRect().height : 0);
    };
    const plain = lines.find((row) => !(row.nextElementSibling instanceof HTMLTableRowElement && row.nextElementSibling.classList.contains('grid-within')));
    if (plain && !props.wrap) each = Math.round(plain.getBoundingClientRect().height * 100) / 100;
    const gatheredRow = rows.querySelector<HTMLElement>(':scope > tr.grid-gathered');
    if (gatheredRow) head = Math.round(gatheredRow.getBoundingClientRect().height * 100) / 100;
    for (const row of lines) {
      const key = row.dataset.band ?? keyOf(null);
      const rank = Number(row.dataset.rank);
      odd[key] = measured(each, odd[key] ?? [], rank, tall(row), shown.pieces[0] && !shown.pieces[0].head ? shown.pieces[0].from : 0);
    }
    if (props.wrap && lines.length > 0 && Object.values(odd).every((list) => list.length === 0)) each = tall(lines[0]!);
    if (each !== sizes.each || head !== sizes.head || JSON.stringify(odd) !== JSON.stringify(sizes.odd)) setSizes({ each, head, odd });
    // Not every row is drawn: a column the view says nothing of is kept as wide as it has been, so that it does not narrow as rows pass.
    // What is kept is what was measured rounded down: the head is measured with what was kept as its least width, and a
    // column drawn a fraction wider than that (as the agents' table in the drawer was, while its rows were being read) was
    // rounded up into a least a pixel wider, drawn a fraction wider again, and so on, a layout of the page each time, in
    // one task: two thousand times over, the page answered nothing for twenty seconds on a busy machine.
    // Not while a column's edge is held, which is no width it has been drawn at: let go, it is said or put back.
    if (lines.length < count && !columnHeld()) {
      const most: Record<string, number> = {};
      box.querySelectorAll<HTMLElement>('thead tr:last-child th[data-column]').forEach((th) => {
        const name = th.dataset.column!;
        if (!th.classList.contains('sized')) most[name] = Math.floor(th.getBoundingClientRect().width);
      });
      widest(most);
    }
  });

  // What stands at the top of the screen stays there as what is above it is measured, read in or counted again.
  useLayoutEffect(() => {
    const box = scroller.current;
    const now = { segments, each: sizes.each };
    const before = was.current;
    was.current = now;
    if (!box || !before || before.segments.length === 0) return;
    const y = place.top + place.base;
    if (y <= 0) return;
    const there = shifted(before, now, y);
    if (Math.abs(there - y) < 0.5) return;
    const top = Math.max(0, there - place.base);
    putting.current = top;
    box.scrollTop = top;
    setPlace({ ...place, top });
  });

  const turnedTo = useRef(going.page);
  useLayoutEffect(() => {
    if (turnedTo.current === going.page) return;
    turnedTo.current = going.page;
    if (scroller.current) scroller.current.scrollTop = 0;
  }, [going.page]);

  // A row read about once the view was read again is kept where it was, and one gone to is brought into view.
  useLayoutEffect(() => {
    const placed = going.placed();
    const box = scroller.current;
    if (!placed || !box) return;
    const segment = segments.find((one) => one.key === placed.key);
    // Gone to in a band that is folded: the band is opened first, and the row placed once it is drawn.
    if (segment && !segment.open && placed.from === null) return drawing.unfold(placed.key);
    // Read a page at a time, it is placed among its page's rows, once that is the page drawn.
    const span = drawing.span?.(placed.key) ?? null;
    if (span && (placed.to < span.from || placed.to >= span.to)) return;
    const to = yOf(segments, sizes.each, placed.key, placed.to - (span?.from ?? 0));
    const from = placed.from === null || span ? null : yOf(segments, sizes.each, placed.key, placed.from);
    // Not yet counted as far as it stands: placed once it is.
    if (to === null || (placed.from !== null && !span && from === null)) return;
    going.took();
    if (from !== null) {
      const top = Math.max(0, place.top + (to - from));
      putting.current = top;
      box.scrollTop = top;
      return setPlace({ ...place, top });
    }
    // Brought into view a few rows from the top, as a reader dragging the scrollbar there would: a jump past the cap is a jump among all the rows.
    const y = Math.max(0, to - 2 * sizes.each);
    const most = room - place.view;
    const near = y - place.base;
    box.scrollTop = total <= room || (near >= 0 && near <= most && Math.abs(near - place.top) <= 2 * place.view) ? near : Math.round(Math.min(1, y / Math.max(1, total - place.view)) * most);
  });

  // The room on the screen changes with the window.
  useEffect(() => {
    const box = scroller.current;
    if (!box || typeof ResizeObserver === 'undefined') return;
    read();
    const seen = new ResizeObserver(() => read());
    seen.observe(box);
    return () => seen.disconnect();
  }, []);

  // Past the cap the page puts back where it was itself, since a place in the room is no place among the rows by itself.
  useLayoutEffect(() => {
    const box = scroller.current;
    if (!box || total <= room || place.top === 0) return;
    putting.current = place.top;
    box.scrollTop = place.top;
  }, []);

  // Where the keyboard was in a row that is no longer drawn, what scrolls has it, so that the keys go on scrolling.
  const had = useRef(false);
  useLayoutEffect(() => {
    if (had.current && scroller.current && (document.activeElement === document.body || document.activeElement === null)) scroller.current.focus({ preventScroll: true });
    had.current = scroller.current?.contains(document.activeElement) ?? false;
  });
  const focused = () => (had.current = true);
  // Given to something else outside it (the drawer, by its keys), the keyboard is not the table's to take back as it is
  // drawn again: only where it went to nothing, as it does with the row it was in, is it kept here. Read as it leaves,
  // since the table may not be drawn again before then (a row's drawer opened over it, card 976).
  useEffect(() => {
    const box = scroller.current;
    if (!box) return;
    const left = (event: FocusEvent) => {
      const to = event.relatedTarget;
      if (to instanceof Node && !box.contains(to)) had.current = false;
    };
    box.addEventListener('focusout', left);
    return () => box.removeEventListener('focusout', left);
  }, []);

  const pieces: ComponentChildren[] = [];
  // Room as tall as nothing is not drawn: a table whose rows are all on the screen is its rows alone.
  const empty = (key: string, height: number) =>
    height > 0 && (
      <tr key={key} class="grid-room" aria-hidden="true">
        <td colSpan={wide} style={`height:${height}px`} />
      </tr>
    );
  pieces.push(empty('room-before', Math.max(0, shown.top - place.base)));
  for (const piece of shown.pieces) {
    const band = bandOf(piece.key);
    if (piece.head) {
      pieces.push(
        <tr key={`head ${piece.key}`} class="grid-gathered">
          <td colSpan={wide}>{drawing.head(piece.key)}</td>
        </tr>,
      );
      continue;
    }
    const odd = sizes.odd[piece.key] ?? [];
    // Read again in part, a row may be held at two places for a moment: it is drawn at one.
    const seen = new Set<string>();
    let waiting = 0;
    let waitFrom = piece.from;
    const flush = (rank: number) => {
      if (waiting > 0) pieces.push(empty(`wait ${piece.key} ${waitFrom}`, waiting));
      waiting = 0;
      waitFrom = rank;
    };
    for (let rank = piece.from; rank < piece.to; rank++) {
      const row = drawing.rowAt(piece.key, rank);
      if (!row || seen.has(row.id)) {
        if (waiting === 0) waitFrom = rank;
        waiting += odd.find(([at]) => at === rank)?.[1] ?? sizes.each;
        continue;
      }
      flush(rank);
      seen.add(row.id);
      pieces.push(line(row, band ?? '', rank, piece.key, reading?.live.marks[row.id], reading?.marked === row.id));
    }
    flush(piece.to);
  }
  pieces.push(empty('room-after', Math.max(0, room - (shown.bottom - place.base))));
  // What changed since the view was read, counted at the top of the table, with the one press that reads it again where the reader is.
  const changed = reading && liveSaid(reading.live);
  const showAgain = () => {
    const at = anchorAt(segments, sizes.each, place.top + place.base);
    const id = at && at.rank >= 0 ? drawing.rowAt(at.key, at.rank)?.id : undefined;
    // Read a page at a time, the page is read again where it is: reading about the row at the top would read past it.
    reading?.again(at && id && !drawing.span ? { key: at.key, id, rank: at.rank } : undefined);
  };
  // Shown as it comes (the owner, 2026-12-01: "can we just make it update in real time?"): a moment after the last
  // change is heard, the view is read again where the reader is, so what stands at the top of the screen stays there.
  const again = useRef(showAgain);
  again.current = showAgain;
  useEffect(() => {
    if (!changed) return;
    const soon = setTimeout(() => again.current(), SHOWN_AFTER_MS);
    return () => clearTimeout(soon);
  }, [changed]);
  const live = changed && (
    <div class="grid-live" style={`top:${place.head}px`}>
      <div class="grid-live-line" role="status">
        <span>{changed}</span>
        <button type="button" onClick={showAgain}>
          Show
        </button>
      </div>
    </div>
  );
  return { scroller, body, onScroll: read, focused, drawn: pieces, paging: total > room, live };
}

/** How long after the last change heard the view is read again by itself: long enough for a burst to be read once. */
const SHOWN_AFTER_MS = 500;

/** What is drawn by `draw`, drawn again only where something of `same` is not what it was. */
class Kept extends Component<{ same: unknown[]; draw: () => ComponentChildren }> {
  override shouldComponentUpdate(next: { same: unknown[] }): boolean {
    return next.same.length !== this.props.same.length || next.same.some((one, at) => one !== this.props.same[at]);
  }
  override render() {
    return this.props.draw();
  }
}

/** The band a key is of: `null` for the one band of a view gathered by no column. */
function bandOf(key: string): string | null {
  return key.startsWith('=') ? key.slice(1) : null;
}

/** Whether a field names records: one (`record`) or several (`records`). */
const relation = (field: Field): boolean => field.kind === 'record' || field.kind === 'records';

/**
 * Opens what a relation's cell names where the press was on one of them (`data-id` of its words, `table.tsx`): true
 * where it opened one, so that the press does nothing else.
 */
function openedFrom(event: MouseEvent, field: Field, project: string, others: Named): boolean {
  if (!relation(field)) return false;
  const id = (event.target as Element).closest<HTMLElement>('.cell-linked .cell-names[data-id]')?.dataset.id;
  if (!id) return false;
  openNamed(project, field.of[0] ?? '', id, others[field.of[0] ?? '']?.rows);
  return true;
}

/** The way from a relation's cell to what it names, where it names one record that is there: of several, each is pressed. */
function OpensNamed({ project, field, value, named: others }: { project: string; field: Field; value: unknown; named: Named }) {
  const all = field.kind === 'records' ? namedAll(field, value, others) : [];
  const one = field.kind === 'records' ? (all.length === 1 ? all[0] : undefined) : named(field, value, others);
  // A page that whoever looks may not read is no link: what it is is not theirs to open.
  if (!one || one.gone || one.hidden) return null;
  const of = field.of[0] ?? '';
  return (
    <button class="grid-open-named" aria-label={`Go to ${one.words}`} title="Open new tab to this page" onClick={() => openNamed(project, of, one.id, others[of]?.rows)}>
      {signs.openOut(13)}
    </button>
  );
}
