// The Tools panel beside a table: how its view is laid out (`tabletools.ts`),
// its chart where the page has one,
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
// is the layout popover's panel (`LayoutPanel`), drawn without a frame. A
// view's filter and sort drop down under its Filter and Sort
// (`viewtune.tsx`), whose editors a line here can draw too. Nothing is
// decided here.

import type { ComponentChildren } from 'preact';
import { DEFAULT_WIDTH } from '../context.ts';
import { drawn } from '../drawer.ts';
import { groupable } from '../ordered.ts';
import { phone } from '../phone.ts';
import type { Row } from '../table.ts';
import { keepTools, tabOf, tabsOf, toolSaid, toolsKept } from '../tabletools.ts';
import type { TableTab } from '../tabletools.ts';
import { besideWidth } from './besidewidth.ts';
import { Edge } from './edge.tsx';
import type { Views } from './laid.tsx';
import { LayoutPanel } from './layouts.tsx';
import type { LayoutMenuProps } from './layouts.tsx';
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

interface Props {
  tools: Tools;
  /** The layout popover's panel, as the page draws it. */
  layout: LayoutMenuProps;
  /** The page's chart, where it has one. */
  chart?: () => ComponentChildren;
  /** What a record of it is called: a card, a document. */
  what: string;
  /** What else is done with the page, which its head's gear once held (`TableDetails`). */
  details: () => ComponentChildren;
}

export function TableTools({ tools, layout, chart, details }: Props) {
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
        {tab === 'layout' && <LayoutPanel {...layout} onPanel={undefined} onClose={() => undefined} inPanel />}
        {tab === 'chart' && chart?.()}
        {tab === 'details' && details()}
      </div>
    </aside>
  );
}

/**
 * The panel of a table's page that is not a board (`laid.tsx`): its layout
 * as its popover has it, its chart where the page hands one
 * (`rowschart.tsx`), and its Details.
 */
export function ViewsTools({ tools, views, rows, what, chart, details }: { tools: Tools; views: Views; rows: Row[] | null; what: string; chart?: () => ComponentChildren; details: () => ComponentChildren }) {
  return (
    <TableTools
      tools={tools}
      what={what}
      // A list is drawn from every row in hand, so what two of them share is offered to gather it by, as the popover does.
      layout={{ ...views.menu, groups: rows && views.layout === 'list' ? groupable(views.fields, views.of.name, null, views.group, rows) : views.menu.groups }}
      chart={chart}
      details={details}
    />
  );
}
