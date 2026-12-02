// The Tools panel beside a table: how its view is laid out, filtered and
// sorted, a tab each (`tabletools.ts`), its chart where the page has one,
// and its Details, what else is done with the page (`tabledetails.tsx`), as
// the Tools panel is beside a channel and a document's comments beside its
// text.
//
// It is opened from the button at the end of the page's head and from the
// Layout popover's Open in the panel, and takes room beside the whole page,
// its head too, from the top of the page's area to its foot: the head
// narrows beside it as the table does, so that the table stays in sight and
// each change is seen as it is made. It comes and goes as those panels do
// (`toolsslide.ts`): the table is laid out once for an open and once for a
// close, and only the panel moves. It is as wide as it was left, by its
// edge (`besidewidth.ts`). On a phone it lies over the page as the drawer
// does, with the way back at its head. Whether it is open and which tab
// shows are the page's tab's, kept in the browser (`toolsKept`).
//
// What is in each tab is what the page's own controls are: the Layout tab
// is the layout popover's panel (`LayoutPanel`), drawn without a frame; the
// Filter tab the same switches as its Show only and the board's Filter
// (`OnlySwitches`); the Sort tab the board's orders, or for any other table
// the reader's own sort a column's head gives. Nothing is decided here.

import { DRAFT_SAYS } from '../drafts.ts';
import type { ComponentChildren } from 'preact';
import { sortedBy } from '../columns.ts';
import { DEFAULT_WIDTH } from '../context.ts';
import { drawn } from '../drawer.ts';
import { groupable } from '../ordered.ts';
import type { Only } from '../ordered.ts';
import { phone } from '../phone.ts';
import { heading } from '../table.ts';
import type { Field, Named, Row, Sort } from '../table.ts';
import { keepTools, tabOf, tabsOf, toolSaid, toolsKept } from '../tabletools.ts';
import type { TableTab } from '../tabletools.ts';
import { besideWidth } from './besidewidth.ts';
import { Edge } from './edge.tsx';
import { useSort } from './headmenu.tsx';
import { heldIn } from './laid.tsx';
import type { Views } from './laid.tsx';
import { calledIn, LayoutPanel, OnlySwitches } from './layouts.tsx';
import type { Holdable, LayoutMenuProps } from './layouts.tsx';
import type { Tool } from './pagehead.tsx';
import { useScope } from './returned.tsx';
import type { Slides } from './toolsslide.ts';
import { useSlid } from './toolsslide.ts';
import { signs } from './signs.tsx';

/** How the panel slides in and out beside the table (`toolsslide.ts`). */
export const TABLE_SLIDES: Slides = { panel: 'table-tools', coming: 'table-tools-coming', leaving: 'table-tools-leaving', of: 'Tools' };

/** How wide it was left: the reader's, for every table. */
const toolsWidth = besideWidth('client.tabletools.width');

/** The panel of a page, as its tab keeps it, and what opens, shows and puts it away. */
export interface Tools {
  beside: boolean;
  tab: TableTab;
  chart: boolean;
  /** Whether it comes in now, or is simply there; and what holds the table and it. */
  coming: boolean;
  box: { current: HTMLDivElement | null };
  style: Record<string, string>;
  show: (tab: TableTab) => void;
  away: () => void;
  /** The button at the end of the head; none where there is no tab to keep the panel by (the drawer). */
  tool?: Tool;
}

/** The panel of the page being drawn, which has a Chart tab where `chart` says so; none at all where `off` (a table in the drawer). */
export function useTableTools(chart = false, off = false): Tools {
  const scope = useScope();
  const key = off ? null : scope;
  const kept = key === null ? null : (toolsKept.value[key] ?? null);
  const beside = kept?.open ?? false;
  const tab = tabOf(kept?.tab, chart);
  const slid = useSlid(beside, TABLE_SLIDES);
  const put = (open: boolean, tab: TableTab) => key !== null && keepTools(key, { open, tab });
  const said = toolSaid(beside, chart);
  return {
    beside,
    tab,
    chart,
    coming: slid.coming,
    box: slid.box,
    style: toolsWidth.style(beside),
    show: (next) => put(true, next),
    away: () => put(false, tab),
    tool: key === null ? undefined : { ...said, mark: <PanelMark open={beside} />, pressed: beside, onPress: () => put(!beside, tab) },
  };
}

/** A panel at the right of a box, filled where it is open: the drawing of the head's button, as beside a channel. */
function PanelMark({ open }: { open: boolean }) {
  return (
    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
      <rect x="1.75" y="2.75" width="12.5" height="10.5" rx="2" fill="none" stroke="currentColor" stroke-width="1.3" />
      <path d="M10 2.75v10.5" fill="none" stroke="currentColor" stroke-width="1.3" />
      {open && <path d="M10.6 3.4h2.2a1 1 0 0 1 1 1v7.2a1 1 0 0 1-1 1h-2.2z" fill="currentColor" />}
    </svg>
  );
}

/** What holds a page (its head and its table) and, where it is open, its panel beside it, as tall as the page. */
export function TableWith({ tools, panel, children }: { tools: Tools; panel: () => ComponentChildren; children: ComponentChildren }) {
  return (
    <div class="table-with" ref={tools.box} style={tools.style}>
      <div class="table-main">{children}</div>
      {tools.beside && panel()}
    </div>
  );
}

/** The view as it is chosen and not saved, where that is the reader's until they keep it with the view (a board's). */
export interface Drafted {
  drafted: boolean;
  onSave?: () => void;
  onReset: () => void;
}

/** What the Filter tab holds the view by. */
export interface Filtered {
  filtering: Holdable[];
  only: Only | null;
  onOnly: (next: Only | null) => void;
  say: (field: Field, thing: string) => string;
  /** Where what is chosen is the reader's until saved; otherwise it is saved with the view at once, for everybody. */
  draft?: Drafted;
}

/** What the Sort tab offers: the orders of a board's whole view, or any column of a table, the reader's own. */
export type Sorted = { orders: { sort: string; label: string }[]; chosen: string; onOrder: (sort: string) => void; draft?: Drafted } | { columns: Field[]; sort: Sort | null; onSort: (next: Sort | null) => void };

interface Props {
  tools: Tools;
  /** The layout popover's panel, as the page draws it. */
  layout: LayoutMenuProps;
  filter: Filtered;
  sort: Sorted;
  /** The page's chart, where it has one. */
  chart?: () => ComponentChildren;
  /** What a record of it is called: a card, a document. */
  what: string;
  /** What else is done with the page, which its head's gear once held (`TableDetails`). */
  details: () => ComponentChildren;
}

export function TableTools({ tools, layout, filter, sort, chart, what, details }: Props) {
  // Where the page sets more of itself than its layout (a board's card types), its first tab is its Settings.
  const tabs = tabsOf(tools.chart && chart !== undefined).map((one) => (one.id === 'layout' && layout.settings ? { ...one, name: 'Settings' } : one));
  const tab = tabs.some((one) => one.id === tools.tab) ? tools.tab : 'layout';
  const named = tabs.find((one) => one.id === tab)?.name ?? 'Layout';
  return (
    // It says when it is where it will be, as the other panels do: at once where nothing slides it in.
    <aside class={tools.coming ? `table-tools ${TABLE_SLIDES.coming}` : 'table-tools'} aria-label="Table tools" ref={drawn}>
      <Edge what="tools panel" usual={DEFAULT_WIDTH} onWidth={toolsWidth.set} />
      <div class="context-tabs tabs-ruled">
        {/* On a phone it lies over the page, and the way back is at its own head. */}
        {phone.value && (
          <button class="ghost icon context-away" aria-label="Back to the table" onClick={tools.away}>
            <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
              <path d="M12.5 4.5 7 10l5.5 5.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </button>
        )}
        <div role="tablist" aria-label="Table tools" class="view-tabs-list">
          {tabs.map((one) => (
            <button key={one.id} role="tab" class="view-tab" aria-selected={one.id === tab} onClick={() => tools.show(one.id)}>
              {one.name}
            </button>
          ))}
        </div>
        {!phone.value && (
          // Put away to the right, the way it came, by the drawing the drawer's has.
          <button class="ghost icon context-away" aria-label="Close the tools panel" title="Close the tools panel" onClick={tools.away}>
            {signs.foldRight()}
          </button>
        )}
      </div>
      <div class="context-body table-tools-body" role="tabpanel" aria-label={named}>
        {/* Show only is the Filter tab's here: the layout is what it holds besides. */}
        {tab === 'layout' && <LayoutPanel {...layout} holdings={undefined} onPanel={undefined} onClose={() => undefined} inPanel />}
        {tab === 'filter' && <FilterTab {...filter} what={what} />}
        {tab === 'sort' && <SortTab sort={sort} what={what} />}
        {tab === 'chart' && chart?.()}
        {tab === 'details' && details()}
      </div>
    </aside>
  );
}

/** Reset and Save for everyone, while the reader's changes to the view are theirs alone: as the bar over the view has them (`drafted.tsx`). */
function DraftLine({ draft }: { draft?: Drafted }) {
  if (!draft?.drafted) return null;
  return (
    <div class="table-tools-draft">
      <span class="faint grow">{DRAFT_SAYS.said}</span>
      <button type="button" class="ghost" title="Back to the view as everybody sees it" onClick={draft.onReset}>
        {DRAFT_SAYS.reset}
      </button>
      {draft.onSave && (
        <button type="button" class="primary" title="Keep these changes with the view, for everybody who looks at it" onClick={draft.onSave}>
          {DRAFT_SAYS.save}
        </button>
      )}
    </div>
  );
}

function FilterTab({ filtering, only, onOnly, say, draft, what }: Filtered & { what: string }) {
  return (
    <section class="table-tools-part" aria-label="Filter">
      {filtering.length === 0 ? (
        <p class="faint">Nothing the {what}s hold is there to filter them by yet.</p>
      ) : (
        <OnlySwitches filtering={filtering} only={only} onOnly={onOnly} say={say} />
      )}
      {!draft && filtering.length > 0 && <p class="faint">Saved with the view as it is turned, for everybody who looks at it.</p>}
      {only && (
        <button type="button" class="ghost table-tools-clear" onClick={() => onOnly(null)}>
          Clear the filter
        </button>
      )}
      <DraftLine draft={draft} />
    </section>
  );
}

function SortTab({ sort, what }: { sort: Sorted; what: string }) {
  if ('orders' in sort) {
    return (
      <section class="table-tools-part" aria-label="Sort">
        <div class="layout-columns" role="radiogroup" aria-label={`The order of the ${what}s`}>
          {sort.orders.map((one) => (
            <button key={one.sort} type="button" role="radio" class="ghost layout-option table-tools-order" aria-checked={sort.chosen === one.sort} onClick={() => sort.onOrder(one.sort)}>
              <span class="grow">{one.label}</span>
              {sort.chosen === one.sort && <span aria-hidden="true">✓</span>}
            </button>
          ))}
        </div>
        <DraftLine draft={sort.draft} />
      </section>
    );
  }
  const { columns, onSort } = sort;
  const now = sort.sort;
  return (
    <section class="table-tools-part" aria-label="Sort">
      <div class="layout-columns" role="group" aria-label="Sort by">
        <div class="layout-heading">
          Sort by <span class="faint">{now ? (columns.find((field) => field.name === now.field) ? heading(columns.find((field) => field.name === now.field)!) : now.field) : `as the ${what}s were added`}</span>
        </div>
        <div class="layout-columns-all">
          {columns.map((field) => {
            const on = now?.field === field.name ? now : null;
            return (
              <div key={field.name} class="layout-option layout-column">
                <span class="grow truncate">{heading(field)}</span>
                <button type="button" class="ghost icon layout-move" aria-label={`Sort by ${heading(field)}, least first`} aria-pressed={on !== null && !on.down} title="Least first; pressed again, as they were added" onClick={() => onSort(sortedBy(now, field.name, false))}>
                  ↑
                </button>
                <button type="button" class="ghost icon layout-move" aria-label={`Sort by ${heading(field)}, greatest first`} aria-pressed={on !== null && on.down} title="Greatest first; pressed again, as they were added" onClick={() => onSort(sortedBy(now, field.name, true))}>
                  ↓
                </button>
              </div>
            );
          })}
        </div>
      </div>
      <p class="faint">Your own order, kept in this browser: nobody else's view of it changes.</p>
      {now && (
        <button type="button" class="ghost table-tools-clear" onClick={() => onSort(null)}>
          Clear the sort
        </button>
      )}
    </section>
  );
}

/**
 * The panel of a table's page that is not a board (`laid.tsx`): its layout
 * as its popover has it, its Show only as the Filter, saved with the view as
 * the popover's are, the reader's own sort by any column it shows, and its
 * chart where the page hands one (`rowschart.tsx`), and its Details.
 */
export function ViewsTools({ tools, views, rows, named, what, chart, details }: { tools: Tools; views: Views; rows: Row[] | null; named?: Named; what: string; chart?: () => ComponentChildren; details: () => ComponentChildren }) {
  const [sort, setSort] = useSort(views.heads.at);
  const shown = views.heads.fields.filter((field) => !views.hides.includes(field.name) && (!field.stamp || views.stamps.includes(field)));
  return (
    <TableTools
      tools={tools}
      what={what}
      // A list is drawn from every row in hand, so what two of them share is offered to gather it by, as the popover does.
      layout={{ ...views.menu, groups: rows && views.layout === 'list' ? groupable(views.fields, views.of.name, null, views.group, rows) : views.menu.groups }}
      filter={{
        // What the layout popover offers to hold the view to: on a study, the texts two of its cards share too (a page of
        // them), which on a page with this panel is held to here and nowhere else.
        filtering: heldIn(views, rows ?? []).map((one) => ({ ...one, label: heading(one.field) })),
        only: views.only,
        onOnly: views.hold,
        say: (field, thing) => calledIn(thing, field, named),
      }}
      sort={{ columns: shown, sort, onSort: setSort }}
      chart={chart}
      details={details}
    />
  );
}
