// The views of a table, where its page is headed: a tab for each, a way
// to save another, and the panel that says how the one being looked at
// is laid out.
//
// Drawn from what a table is and knowing nothing of what its records are
// of, as `table.tsx` is, which these were part of until a column's head
// came to do more. The board's page and every other table's (`laid.tsx`)
// draw the same.

import type { ComponentChildren, Ref } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { bandCalled } from '../ordered.ts';
import { heading, LAYOUTS, titled } from '../table.ts';
import type { Field, Layout, Named, View } from '../table.ts';
import { ChartSettings } from './chartpart.tsx';
import type { ChartOf } from './chartpart.tsx';
import { stroke } from './mark.tsx';
import { signs } from './signs.tsx';
import { reveal, sideways } from './sideways.ts';
import { useMenuKeys } from './menukeys.ts';
import { LONG_PRESS, opensMenu } from '../viewmenu.ts';
import { SlideMark } from './slidemark.tsx';
import { answered, pressed, shownWith } from '../pressed.ts';
import type { Presses } from '../pressed.ts';

/** The views saved of a table, a tab each, and a way to save another. */
export function ViewTabs({
  views,
  current,
  ways,
  onSelect,
  onAdd,
  more,
  onMenu,
  renaming,
  onRenamed,
}: {
  views: View[];
  current: string;
  ways: Layout[];
  onSelect: (name: string) => void;
  onAdd: (kind: Layout['kind']) => void;
  /** More that Add a view offers under the ways a view is laid out, under a heading of its own: a board of one card type. */
  more?: { heading: string; items: { key: string; name: string; says: string; pick: () => void }[] };
  /** Opens a view's menu at a place on the page, by its name, from the tab that asked (`viewmenu.ts`). */
  onMenu?: (name: string, at: { x: number; y: number }, from: HTMLElement) => void;
  /** The view whose name is being written in its tab, where one is. */
  renaming?: string | null;
  /** The name written in a tab, kept (Enter, or the field left), or nothing (Escape). */
  onRenamed?: (name: string | null) => void;
}) {
  // A finger resting on a tab opens its menu, as the right button does; moved, or lifted before, it is a press or a scroll.
  const resting = useRef<{ timer: ReturnType<typeof setTimeout>; x: number; y: number } | null>(null);
  const rested = () => {
    if (resting.current) clearTimeout(resting.current.timer);
    resting.current = null;
  };
  const [adding, setAdding] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  // Add a view's menu, by keys as any menu is (`menukeys.ts`).
  const addFrom = useRef<HTMLButtonElement>(null);
  const addMenu = useRef<HTMLDivElement>(null);
  useMenuKeys(addMenu, adding, () => setAdding(false), addFrom);
  // The menu opens to the right of its button, and to its left where there is no room on the right in the page it is
  // in: from a row of views that fills its width, it stood past the page's edge, which scrolled sideways to show it.
  // Measured as it is drawn, before the page is.
  const [leftward, setLeftward] = useState(false);
  useLayoutEffect(() => {
    const [menu, from] = [addMenu.current, addFrom.current];
    if (!adding || !menu || !from) return setLeftward(false);
    const within = (from.closest('.view') ?? document.documentElement).getBoundingClientRect();
    const right = Math.min(within.right, window.innerWidth);
    setLeftward(from.getBoundingClientRect().left + menu.getBoundingClientRect().width > right);
  }, [adding]);
  useEffect(() => {
    if (!adding) return;
    const away = (event: Event) => {
      if (event instanceof KeyboardEvent ? event.key === 'Escape' : !box.current?.contains(event.target as Node)) setAdding(false);
    };
    window.addEventListener('pointerdown', away);
    window.addEventListener('keydown', away);
    return () => {
      window.removeEventListener('pointerdown', away);
      window.removeEventListener('keydown', away);
    };
  }, [adding]);
  // With more views than the row is wide, the one being looked at is kept in sight: as the page opens, at once; as
  // another is chosen or one is added (which is then looked at), gliding there; and as the row is made narrower or
  // wider (the views going under a board's actions, the window, the size of text), at once. A tab's own width is
  // followed too: the one chosen is drawn bolder, and where less motion is asked for every change of style is made
  // over 0.01ms (`style.css`), so it is bolder only a frame after it was measured, and the row was left short of it by
  // the difference. Measured as the views are drawn, before the page is.
  const list = useRef<HTMLDivElement>(null);
  const drawn = useRef(false);
  const told = useRef<ResizeObserver | null>(null);
  const followed = useRef(new WeakSet<Element>());
  useLayoutEffect(() => {
    reveal(list.current, { smoothly: drawn.current });
    drawn.current = true;
  }, [current, views.length]);
  useEffect(() => {
    const at = list.current;
    if (!at || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver((seen) => reveal(at, { smoothly: !seen.some((one) => one.target === at) }));
    observer.observe(at);
    told.current = observer;
    return () => observer.disconnect();
  }, []);
  // Each tab as it comes, once (after the observer above is made, effects running in turn): following one again would
  // say its size again, and move the row for nothing.
  useEffect(() => {
    const [at, observer] = [list.current, told.current];
    if (!at || !observer) return;
    for (const tab of at.children) {
      if (followed.current.has(tab)) continue;
      followed.current.add(tab);
      observer.observe(tab);
    }
  }, [views.length]);
  return (
    <div class="view-tabs">
      <div role="tablist" aria-label="Views" class="view-tabs-list" ref={list} onWheel={sideways}>
        {views.map((view) =>
          renaming === view.name ? (
            <span key={view.name} class="view-tab view-tab-naming" aria-selected={view.name === current}>
              <LayoutMark kind={LAYOUTS.find((layout) => layout.kind === view.kind)?.kind ?? 'table'} />
              {/* As wide as what is written in it, as the tab was wide as its name: the field and its words, unseen, share one cell. */}
              <span class="view-tab-sized" data-words={titled(view.name)}>
              <input
                class="view-tab-name"
                aria-label="What this view is called"
                defaultValue={titled(view.name)}
                size={1}
                onInput={(event) => {
                  const field = event.currentTarget;
                  if (field.parentElement) field.parentElement.dataset.words = field.value;
                }}
                ref={(input) => {
                  if (input && document.activeElement !== input) {
                    input.focus();
                    input.select();
                  }
                }}
                onKeyDown={(event) => {
                  // Settled once, whichever way: the field going away blurs it, which is no second word on the name.
                  const field = event.currentTarget;
                  if (event.key === 'Enter') {
                    event.preventDefault();
                    field.dataset.settled = 'yes';
                    onRenamed?.(field.value);
                  } else if (event.key === 'Escape') {
                    // Escape is the field's: the name is left as it was, and nothing else is put away.
                    event.preventDefault();
                    event.stopPropagation();
                    field.dataset.settled = 'yes';
                    onRenamed?.(null);
                  }
                }}
                onFocusOut={(event) => event.currentTarget.dataset.settled !== 'yes' && onRenamed?.(event.currentTarget.value)}
              />
              </span>
              {view.visibility === 'private' && (
                <span class="view-tab-lock" aria-hidden="true">
                  {signs.lock(11)}
                </span>
              )}
            </span>
          ) : (
            <button
              key={view.name}
              role="tab"
              class="view-tab"
              aria-selected={view.name === current}
              aria-haspopup={onMenu ? 'menu' : undefined}
              title={view.visibility === 'private' ? 'Private: only you see this view' : undefined}
              onClick={() => onSelect(view.name)}
              onContextMenu={
                onMenu &&
                ((event) => {
                  event.preventDefault();
                  rested();
                  onMenu(view.name, { x: event.clientX, y: event.clientY }, event.currentTarget);
                })
              }
              onKeyDown={
                onMenu &&
                ((event) => {
                  if (!opensMenu(event)) return;
                  event.preventDefault();
                  const box = event.currentTarget.getBoundingClientRect();
                  onMenu(view.name, { x: box.left, y: box.bottom }, event.currentTarget);
                })
              }
              onPointerDown={
                onMenu &&
                ((event) => {
                  if (event.pointerType !== 'touch') return;
                  rested();
                  const from = event.currentTarget;
                  const at = { x: event.clientX, y: event.clientY };
                  resting.current = { timer: setTimeout(() => (rested(), onMenu(view.name, at, from)), LONG_PRESS), ...at };
                })
              }
              onPointerMove={(event) => {
                const was = resting.current;
                if (was && Math.hypot(event.clientX - was.x, event.clientY - was.y) > 8) rested();
              }}
              onPointerUp={rested}
              onPointerCancel={rested}
            >
              <LayoutMark kind={LAYOUTS.find((layout) => layout.kind === view.kind)?.kind ?? 'table'} />
              {titled(view.name)}
              {view.visibility === 'private' && (
                <span class="view-tab-lock" aria-hidden="true">
                  {signs.lock(11)}
                </span>
              )}
            </button>
          ),
        )}
        <SlideMark />
      </div>
      <div class="menu-anchor" ref={box}>
        <button ref={addFrom} class="ghost icon" aria-label="Add a view" title="Save another view of this: the same records, laid out another way" aria-haspopup="menu" aria-expanded={adding} onClick={() => setAdding(!adding)}>
          {/* Drawn as the other marks of the row are, in its grey: a + typed as a letter showed coloured at its edges. */}
          {signs.plus()}
        </button>
        {adding && (
          <div class={leftward ? 'menu view-add view-add-leftward' : 'menu view-add'} role="menu" ref={addMenu}>
            {ways.map((way) => (
              <button
                key={way.kind}
                role="menuitem"
                onClick={() => {
                  setAdding(false);
                  onAdd(way.kind);
                }}
              >
                <strong>{way.name}</strong>
                <span class="muted">{way.says}</span>
              </button>
            ))}
            {more && more.items.length > 0 && (
              <>
                <div class="menu-heading view-add-heading" role="presentation">
                  {more.heading}
                </div>
                {more.items.map((item) => (
                  <button
                    key={item.key}
                    role="menuitem"
                    data-more={item.key}
                    onClick={() => {
                      setAdding(false);
                      item.pick();
                    }}
                  >
                    <strong>{item.name}</strong>
                    <span class="muted">{item.says}</span>
                  </button>
                ))}
              </>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

export function LayoutMark({ kind }: { kind: Layout['kind'] }) {
  const d = {
    table: 'M2.5 3.5h11v9h-11zM2.5 6.5h11M2.5 9.5h11M6.5 3.5v9',
    board: 'M2.5 3h3v10h-3zM6.5 3h3v6.5h-3zM10.5 3h3v8.5h-3z',
    list: 'M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01',
    gallery: 'M2.5 2.5h4.5v4.5H2.5zM9 2.5h4.5v4.5H9zM2.5 9h4.5v4.5H2.5zM9 9h4.5v4.5H9z',
    calendar: 'M2.5 3.5h11v10h-11zM2.5 6.8h11M5.5 2v3M10.5 2v3M5.5 9.5h.01M8 9.5h.01M10.5 9.5h.01M5.5 11.5h.01M8 11.5h.01',
    order: 'M2 3h3.5v3H2zM2 10h3.5v3H2zM6.8 6.5h3v3h-3zM11 6.5h3v3h-3zM5.5 4.5h1.3v2M5.5 11.5h1.3v-2M9.8 8H11',
    study: 'M4.5 2.5h9v8h-9zM2.5 5v8.5h9M7 5.5h4M7 7.5h3',
    chart: 'M2.5 2.5v11h11M5 10.5l2.6-3.2 2.3 1.7 3.6-4.5',
    graph: 'M4 3.2a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2zM12 5.2a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2zM6.6 10.6a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2zM5.6 5.2l4.8 1.2M4.6 6.4l1.4 4.3M10.8 7.9l-2.9 3.1',
    // A sheet with lines to fill in, and a box ticked: questions answered.
    form: 'M3.5 2.5h9v11h-9zM5.5 5h5M5.5 7.5h5M5.5 10.5h1.5v1.5H5.5zM8.5 11.25h2',
  }[kind];
  return (
    <svg width="18" height="18" viewBox="0 0 16 16" aria-hidden="true" {...stroke}>
      <path d={d} />
    </svg>
  );
}

export interface LayoutMenuProps {
  /**
   * What the page sets of itself beside how the view is laid out (a board's card types): where it is given, the panel
   * is the page's Settings, with this first and the layout under a heading of its own.
   */
  settings?: ComponentChildren;
  layouts: Layout[];
  layout: Layout['kind'];
  onLayout: (kind: Layout['kind']) => void;
  /** What a table can be told about how it is drawn: each by name, whether it is on, and what turns it. */
  options: [string, boolean, (on: boolean) => void][];
  /**
   * The columns this view can show or leave out, in the order they stand
   * in it, each with whether it is shown, and what shows or leaves one
   * out. What a row is known by is not among them: it is always there
   * and always first.
   */
  columns?: { field: Field; shown: boolean; up?: boolean; down?: boolean }[];
  /** Turns a column on or off; what it hands back, where it hands back anything, settles once the change was answered (`pressed.ts`). */
  onColumn?: (name: string, shown: boolean) => unknown;
  /** Moves a column a place among the others: up the list is to the left in the table. Each says whether it has a place to go (`up`, `down`). */
  onMove?: (name: string, by: -1 | 1) => void;
  /**
   * The fields this view's records can be gathered by, which of them
   * they are, and what gathers them by another or by none. Not given
   * where the table has no such field: then nothing is offered.
   */
  groups?: Field[];
  group?: string | null;
  onGroup?: (name: string | null) => void;
  /** What it says of how many rows a page of it shows (`paging.ts`), and what changes it: a table's and a board's. */
  pages?: number | null;
  onPages?: (said: number | null) => void;
  /** The records the fields name, each called what it is known by where it is held to one (a card's kind, its parent). */
  named?: Named;
  /** What the view being laid out is called, and what calls it something else. */
  name: string;
  onRename: (name: string) => void;
  /** Takes the view away. Not given for the only one there is. */
  onRemove?: () => void;
  /** For a board: what every row has that its cards can say, each with whether they say it, and what turns one (`stamps.ts`). */
  properties?: { field: Field; shown: boolean }[];
  onProperty?: (name: string, shown: boolean) => unknown;
  /** Opens the same in the Tools panel beside the page, where the page has one (`tabletools.tsx`). */
  onPanel?: () => void;
  /** For a study: the texts that may answer what a row asks, the one that does, and what chooses another (`study.ts`). */
  answers?: Field[];
  answer?: string | null;
  onAnswer?: (name: string) => void;
  /** For a chart: what it draws, and what changes it (`chartpart.tsx`). */
  chart?: ChartOf;
}

/** A thing a view may be held to as it is said: a record a field names by what it is known by, anything else as it is. */
export function calledIn(thing: string, field: Field, named: Named | undefined): string {
  return named && (field.kind === 'record' || field.kind === 'records') ? bandCalled(thing, field, named).name : thing;
}

/** What a view laid out so can gather its records by a field that names something: a board, an order, a table and a list; a graph colours them by it. */
export const GROUPED = ['board', 'order', 'table', 'list', 'graph'];

/** Which columns a view laid out as `kind` shows and leaves out by a switch: a table's, a list's lines and a gallery's cards. */
export const COLUMNED = ['table', 'list', 'gallery'];

/**
 * The presses of a panel's switches not yet answered, and what presses one: each is drawn as it was pressed until what
 * `turn` handed back settles, whatever redraws the switch before then (`pressed.ts`).
 */
function usePresses(): [Presses, (turn: (name: string, on: boolean) => unknown, name: string, on: boolean) => void] {
  const [presses, setPresses] = useState<Presses>(() => new Map());
  const count = useRef(0);
  const press = (turn: (name: string, on: boolean) => unknown, name: string, on: boolean) => {
    const nth = (count.current += 1);
    setPresses((was) => pressed(was, name, on, nth));
    const done = () => setPresses((was) => answered(was, name, nth));
    void Promise.resolve(turn(name, on)).then(done, done);
  };
  return [presses, press];
}

/**
 * How a view is laid out: the ways there are, and what can be said about
 * the one in use. Drawn in the menu of whatever opens it. A part of the
 * Tools panel's list (`part`) draws only what its line is about: Layout
 * the ways and that way's options, Property visibility the switches of
 * what is shown.
 */
export function LayoutPanel({ settings, layouts, layout, onLayout, options, columns, onColumn, onMove, groups, group, onGroup, name, onRename, onRemove, properties, onProperty, answers, answer, onAnswer, chart, onPanel, onClose, box, inPanel, part }: LayoutMenuProps & { onClose: () => void; box?: Ref<HTMLDivElement>; inPanel?: boolean; part?: 'layout' | 'properties' }) {
  const now = layouts.find((one) => one.kind === layout) ?? layouts[0]!;
  const whole = part === undefined;
  const ways = whole || part === 'layout';
  const shown = whole || part === 'properties';
  // Its switches are a table's in the popover; as a line of the panel, of whatever shows some of the columns.
  const columned = whole ? now.kind === 'table' : COLUMNED.includes(now.kind);
  const [presses, press] = usePresses();
  const switches = columns && shownWith(columns, presses);
  const saying = properties && shownWith(properties, presses);
  // As a popover it is kept within what it opens in (a drawer, else the window): taller than the room under its button,
  // it is cut to that room and scrolls (card 1052: opened from the gear in the row under the tabs, it reached past a
  // drawer's foot).
  const fit = useRef<HTMLDivElement | null>(null);
  useLayoutEffect(() => {
    const menu = fit.current;
    if (!menu || inPanel || !whole) return;
    const drawer = menu.closest('.drawer');
    const foot = drawer ? drawer.getBoundingClientRect().bottom : window.innerHeight;
    const room = foot - menu.getBoundingClientRect().top - 8;
    if (menu.scrollHeight > room) {
      menu.style.maxHeight = `${Math.max(160, room)}px`;
      menu.style.overflowY = 'auto';
    }
  }, []);
  const held = (element: HTMLDivElement | null) => {
    fit.current = element;
    if (typeof box === 'function') box(element);
    else if (box) (box as { current: HTMLDivElement | null }).current = element;
  };
  return (
    // In the Tools panel it is a part of the panel, with nothing of a popover about it: no frame, nothing to put away.
    <div class={`${inPanel || !whole ? 'layout-panel' : 'layout-menu'}${settings && whole ? ' settings-panel' : ''}`} role={inPanel || !whole ? 'group' : 'dialog'} aria-label={part === 'properties' ? 'Property visibility' : settings && whole ? 'Settings' : 'Layout'} ref={held}>
      {/* The popover is for a quick change; the panel keeps it in sight beside the table while more is changed, as a long message is written beside a channel. */}
      {whole && !inPanel && onPanel && (
        <button
          type="button"
          class="ghost layout-to-panel"
          title={`Open the ${settings ? 'settings' : 'layout'} in Settings beside the table, which stays open as it is changed`}
          onClick={() => {
            onClose();
            onPanel();
          }}
        >
          {signs.openOut(14)}
          Open in the panel
        </button>
      )}
      {whole && settings}
      {whole && settings && (
        <div class="layout-heading settings-layout" role="heading" aria-level={3}>
          Layout <span class="faint">of this view</span>
        </div>
      )}
      {whole && (
      <input
        class="layout-name"
        aria-label="What this view is called"
        defaultValue={titled(name)}
        key={name}
        onFocusOut={(event) => {
          const next = event.currentTarget.value.trim();
          if (next && next !== titled(name)) onRename(next);
        }}
        onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
      />
      )}
      {ways && (
      <div class="layout-tiles" role="radiogroup" aria-label="Laid out as">
        {layouts.map((one) => (
          <button key={one.kind} class="layout-tile" role="radio" aria-checked={one.kind === now.kind} title={one.says} onClick={() => onLayout(one.kind)}>
            <LayoutMark kind={one.kind} />
            {one.name}
          </button>
        ))}
      </div>
      )}
      {ways && now.kind === 'table' &&
        options.map(([name, on, turn]) => (
          <label key={name} class="layout-option">
            <span class="grow">{name}</span>
            <input type="checkbox" role="switch" class="switch" checked={on} onChange={(event) => turn(event.currentTarget.checked)} />
          </label>
        ))}
      {/* A board, an order, a table and a list can gather their records, by a field that names something. */}
      {whole && groups && groups.length > 0 && onGroup && GROUPED.includes(now.kind) && (
        <label class="layout-option">
          <span class="grow">Group by</span>
          <select aria-label="Group by" value={group ?? ''} onChange={(event) => onGroup(event.currentTarget.value || null)}>
            <option value="">nothing</option>
            {groups.map((field) => (
              <option key={field.name} value={field.name}>
                {heading(field)}
              </option>
            ))}
          </select>
        </label>
      )}
      {/* What answers what a study asks: a text of its rows, its answer or its body where none is chosen. */}
      {ways && now.kind === 'study' && answers && onAnswer && (
        <label class="layout-option">
          <span class="grow">Answer</span>
          <select aria-label="Answer" value={answer ?? ''} onChange={(event) => onAnswer(event.currentTarget.value)}>
            {answer === null && <option value="">none</option>}
            {answers.map((field) => (
              <option key={field.name} value={field.name}>
                {heading(field)}
              </option>
            ))}
          </select>
        </label>
      )}
      {/* What a chart draws is chosen under its layout, as Notion's chart view is set up. */}
      {ways && now.kind === 'chart' && chart && <ChartSettings {...chart} />}
      {/* Which columns this view shows. One left out is a switch away, and is no more private for being left out. */}
      {shown && columned && switches && switches.length > 0 && onColumn && (
        <div class="layout-columns" role="group" aria-label="Columns shown">
          <div class="layout-heading">
            Columns <span class="faint">{switches.filter((one) => one.shown).length} of {switches.length} shown</span>
          </div>
          {/* The switches scroll under what they are headed by, which says how many are on however far down they are. */}
          <div class="layout-columns-all">
            {switches.map(({ field, shown, up, down }) => (
              <div key={field.name} class="layout-option layout-column">
                <span class="grow truncate">{heading(field)}</span>
                {/* A column is carried by its head; here it is moved a place by a key, which a drag is not. */}
                {onMove && (
                  <>
                    <button type="button" class="ghost icon layout-move" disabled={!up} aria-label={`Move ${heading(field)} up`} title="A place earlier: to the left, in the table" onClick={() => onMove(field.name, -1)}>
                      ↑
                    </button>
                    <button type="button" class="ghost icon layout-move" disabled={!down} aria-label={`Move ${heading(field)} down`} title="A place later: to the right, in the table" onClick={() => onMove(field.name, 1)}>
                      ↓
                    </button>
                  </>
                )}
                <input type="checkbox" role="switch" class="switch" aria-label={heading(field)} checked={shown} onChange={(event) => press(onColumn, field.name, event.currentTarget.checked)} />
              </div>
            ))}
          </div>
        </div>
      )}
      {/* What a board's cards say beside what is always on them: as a table's columns are turned on and off. */}
      {shown && now.kind === 'board' && saying && saying.length > 0 && onProperty && (
        <div class="layout-columns" role="group" aria-label="Properties shown">
          <div class="layout-heading">
            Properties <span class="faint">on each card: {saying.filter((one) => one.shown).length} of {saying.length} shown</span>
          </div>
          <div class="layout-columns-all">
            {saying.map(({ field, shown }) => (
              <label key={field.name} class="layout-option layout-column">
                <span class="grow truncate">{heading(field)}</span>
                <input type="checkbox" role="switch" class="switch" aria-label={heading(field)} checked={shown} onChange={(event) => press(onProperty, field.name, event.currentTarget.checked)} />
              </label>
            ))}
          </div>
        </div>
      )}
      {whole && onRemove && (
        <button
          class="ghost layout-remove"
          onClick={() => {
            onClose();
            onRemove();
          }}
        >
          Remove this view
        </button>
      )}
    </div>
  );
}

