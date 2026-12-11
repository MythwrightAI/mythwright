// The Tools panel beside a table: one list, Settings, of the view's settings
// and the table's (`tabletools.ts`), as Notion's view settings are: the
// view's name, layout, what it shows, its filter, sort, group and chart and a
// link to it (`viewparts.tsx`), then the table itself (`tabledetails.tsx`,
// `tableparts.tsx`). A line with more opens it in the list's place, with the
// way back at the panel's head; Escape and Backspace go back, the keyboard
// on the line that opened the part; the arrows go through the lines and
// Enter opens one.
//
// It is opened from the button at the end of the page's head, from a view
// tab's Settings, the palette's Settings of this page and the Layout
// popover's Open in the panel, and takes room beside the whole page, its
// head too, from the top of the page's area to its foot: the head narrows
// beside it as the table does, so that the table stays in sight and each
// change is seen as it is made. It comes and goes as those panels do
// (`toolsslide.ts`): the table is laid out once for an open and once for a
// close, and only the panel moves. It is as wide as it was left, by its
// edge (`besidewidth.ts`). On a phone it lies over the page as the drawer
// does, with the way back at its head. Whether it is open and which part
// shows are the page's tab's, kept in the browser (`toolsKept`).
//
// What is in each part is what the page's own controls are: Layout is the
// layout popover's panel, drawn without a frame; Filter and Sort the
// editors the dropdowns under the view draw, on the same state. Nothing is
// decided here.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { DEFAULT_WIDTH } from '../context.ts';
import { drawn } from '../drawer.ts';
import { groupable } from '../ordered.ts';
import { phone } from '../phone.ts';
import type { Row, View } from '../table.ts';
import { atOf, backOf, headOf, keepTools, steppedTo, toolSaid, toolsFocus, toolsKept } from '../tabletools.ts';
import type { ToolsAt } from '../tabletools.ts';
import { besideWidth } from './besidewidth.ts';
import { TAKES } from './dropdown.tsx';
import { Edge } from './edge.tsx';
import { tuneOf } from './laid.tsx';
import type { Views } from './laid.tsx';
import type { LayoutMenuProps } from './layouts.tsx';
import type { Tool } from './pagehead.tsx';
import { useOneAtATime } from './oneside.ts';
import { useScope } from './returned.tsx';
import type { Slides } from './toolsslide.ts';
import { useSlid } from './toolsslide.ts';
import { PanelHead } from './panelhead.tsx';
import { signs } from './signs.tsx';
import { TableDetails } from './tabledetails.tsx';
import type { Detail, DetailsOf, ToolLine } from './tabledetails.tsx';
import { ArchivedPart, AutomationsPart, EditPart } from './tableparts.tsx';
import { ChatPart } from './chatabout.tsx';
import { lookedAt } from './chatlooked.ts';
import { viewHas, viewLines, ViewPart } from './viewparts.tsx';
import { useTuned } from './viewtune.tsx';
import type { TuneProps } from './viewtune.tsx';

/** How the panel slides in and out beside the table (`toolsslide.ts`). */
export const TABLE_SLIDES: Slides = { panel: 'table-tools', coming: 'table-tools-coming', leaving: 'table-tools-leaving', of: 'Tools' };

/** How wide it was left: the reader's, for every table. */
const toolsWidth = besideWidth('client.tabletools.width');

/** The panel of a page, as its tab keeps it, and what opens, shows and puts it away. */
export interface Tools {
  beside: boolean;
  /** Where it is: the list (`''`), or a part's path. */
  at: ToolsAt;
  chart: boolean;
  /** Whether it comes in now, or is simply there; and what holds the table and it. */
  coming: boolean;
  box: { current: HTMLDivElement | null };
  style: Record<string, string>;
  /** Opens it at `at`; `keys` where it is to take the keyboard there, as something asked for by keys would. */
  show: (at: ToolsAt, keys?: boolean) => void;
  away: () => void;
  /** The tab it is kept by: none where there is no tab to keep the panel by (the drawer). */
  key: string | null;
  /** The button at the end of the head; none where there is no tab to keep the panel by (the drawer). */
  tool?: Tool;
}

/** The panel of the page being drawn, which has a Chart line where `chart` says so; none at all where `off` (a table in the drawer). */
export function useTableTools(chart = false, off = false): Tools {
  const scope = useScope();
  const key = off ? null : scope;
  const kept = key === null ? null : (toolsKept.value[key] ?? null);
  const beside = kept?.open ?? false;
  const at = atOf(kept?.at, (part) => part !== 'chart' || chart);
  const slid = useSlid(beside, TABLE_SLIDES);
  const put = (open: boolean, at: ToolsAt) => key !== null && keepTools(key, { open, at });
  // One thing at a time at the right of the page (card 881): opened, it puts away a drawer; a drawer opened puts it away,
  // and it comes back where it was as that drawer is put away.
  const keptAt = () => (key === null ? '' : atOf(toolsKept.peek()[key]?.at, () => true));
  useOneAtATime(
    beside,
    () => key !== null && keepTools(key, { open: false, at: keptAt() }),
    () => key !== null && keepTools(key, { open: true, at: keptAt() }),
  );
  const said = toolSaid(beside);
  return {
    beside,
    at,
    chart,
    coming: slid.coming,
    box: slid.box,
    style: toolsWidth.style(beside),
    show: (next, keys = false) => {
      if (keys && key !== null) toolsFocus.value = key;
      put(true, next);
    },
    away: () => put(false, at),
    key,
    tool: key === null ? undefined : { ...said, mark: signs.gear(), pressed: beside, onPress: () => put(!beside, at) },
  };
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
  /** How the view is laid out, as the layout popover has it. */
  layout: LayoutMenuProps;
  /** Its filter and sort, as the dropdowns under its tabs hold them. */
  tune: TuneProps;
  /** The view looked at, and the table it is a view of. */
  view: View;
  of: { project: string; name: string };
  /** The page's chart, where it has one. */
  chart?: () => ComponentChildren;
  /** What else is done with the page, which its head's gear once held (`TableDetails`); none where the page draws its own list. */
  details?: DetailsOf;
  /**
   * The list in place of a table's Details, where the page is no table of the daemon's (the Pipelines page, card 883): handed
   * the view's name and its View settings, and what opens a part. Such a page has no table's parts (its properties,
   * automations, rows in the Trash).
   */
  list?: (view: { top: ComponentChildren; group: Detail }, open: (at: ToolsAt) => void) => ComponentChildren;
  /** Parts of the page's own, by their ids in `PARTS`, each drawn in the list's place (the Pipelines page's Telemetry, card 1191). */
  parts?: Record<string, () => ComponentChildren>;
  /** Read again once the table's columns change, where the page does not follow them by itself. */
  then?: () => void;
}

/** Whether a key is written into what has the keyboard, and so is no key of the panel's: a box, a list, a field. */
function written(target: HTMLElement): boolean {
  return target.matches('textarea, select, [contenteditable], [contenteditable] *, input:not([type="checkbox"]):not([type="radio"]):not([type="button"])');
}

export function TableTools({ tools, layout, tune, view, of, chart, details, list, parts, then }: Props) {
  const tuned = useTuned(tune);
  const viewOf = { layout, tune: tuned, of, chart: tools.chart && chart !== undefined };
  // A part the page does not have now (a chart of a board, Group of a gallery) shows the list.
  const has = (part: string) => (parts?.[part] !== undefined ? true : part === 'types' ? layout.settings !== undefined : part === 'edit' || part === 'automations' || part === 'archived' || part === 'chat' ? details !== undefined : viewHas(viewOf, part));
  const at = tools.at !== '' && has(tools.at.split('/')[0]!) ? tools.at : '';
  const body = useRef<HTMLDivElement>(null);
  // Where it was before it was last moved here, to give the keyboard to what opened what it came back from.
  const was = useRef<{ from: ToolsAt } | null>(null);
  const go = (next: ToolsAt) => {
    was.current = { from: at };
    tools.show(next);
  };
  // The keyboard is taken where something asked it to be (keys, a line, the way back): onto the line of what it came
  // back from, else what the part asks to have it first, else its first line. A page read again is not moved to.
  const asking = toolsFocus.value !== null && toolsFocus.value === tools.key;
  useLayoutEffect(() => {
    const asked = asking;
    const moved = was.current;
    was.current = null;
    if (!asked && !moved) return;
    if (asked) toolsFocus.value = null;
    const box = body.current;
    if (!box) return;
    const back = moved && moved.from.startsWith(at) && moved.from !== at ? box.querySelector<HTMLElement>(`[data-line="${CSS.escape(moved.from)}"]`) : null;
    const first = back ?? box.querySelector<HTMLElement>('[data-first]') ?? [...box.querySelectorAll<HTMLElement>(TAKES)].find((one) => one.getClientRects().length > 0);
    first?.focus({ preventScroll: false });
  }, [at, tools.beside, asking]);
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
    const target = event.target as HTMLElement;
    // Anywhere in the panel, its head's way back too, Escape and Backspace go back a step.
    if (at !== '' && (event.key === 'Escape' || (event.key === 'Backspace' && !written(target)))) {
      event.preventDefault();
      event.stopPropagation();
      go(backOf(at));
      return;
    }
    // The arrows go through what can be pressed; in a box they are the box's, but for the view's name, a line of the list.
    const lines = event.key === 'ArrowDown' || event.key === 'ArrowUp' || ((event.key === 'Home' || event.key === 'End') && !written(target));
    if (!lines || !body.current?.contains(target) || (written(target) && !target.matches('.tools-name'))) return;
    const all = [...body.current.querySelectorAll<HTMLElement>(TAKES)].filter((one) => one.getClientRects().length > 0);
    const to = steppedTo(event.key, all.indexOf(target), all.length);
    if (to === null) return;
    event.preventDefault();
    all[to]!.focus();
  };
  // A board's card types are its own settings, first among the board's.
  const settings: ToolLine[] = layout.settings ? [{ label: 'Card types', mark: signs.setUp(), opens: 'types', act: () => go('types') }] : [];
  const first = at.split('/')[0];
  const part =
    at === '' ? (
      details ? <TableDetails {...details} open={go} view={viewLines(viewOf, go)} settings={settings} /> : list?.(viewLines(viewOf, go), go)
    ) : first !== undefined && parts?.[first] ? (
      parts[first]!()
    ) : first === 'chart' ? (
      chart?.()
    ) : first === 'types' ? (
      <div class="layout-panel tools-types">{layout.settings}</div>
    ) : first === 'edit' && details ? (
      <EditPart at={at} table={details.table} view={view} rows={details.rows} open={go} then={then} />
    ) : first === 'automations' && details ? (
      <AutomationsPart at={at} table={details.table} board={details.tab.kind === 'board'} tune={tuned} what={details.what ?? 'record'} open={go} />
    ) : first === 'archived' && details ? (
      <ArchivedPart table={details.table} what={details.what ?? 'record'} />
    ) : first === 'chat' && details ? (
      <ChatPart at={at} looked={lookedAt(details.table, view, tuned)} open={go} />
    ) : (
      <ViewPart at={at} view={viewOf} open={go} />
    );
  const named = headOf(at);
  return (
    // It says when it is where it will be, as the other panels do: at once where nothing slides it in.
    <aside class={tools.coming ? `table-tools ${TABLE_SLIDES.coming}` : 'table-tools'} aria-label="Page settings" ref={drawn} onKeyDown={onKeyDown}>
      <Edge what="settings" usual={DEFAULT_WIDTH} onWidth={toolsWidth.set} />
      {/* Its head is every right panel's, the drawer's too (card 881): the way back where a part shows, what shows (Details, or
          the part's name), and the » that puts it away; on a phone, where it lies over the page, the way back at the list is to the table. */}
      <PanelHead
        class="tools-head"
        first={
          phone.value && at === '' ? (
            <button class="ghost icon context-away" aria-label="Back to the table" onClick={tools.away}>
              {signs.back(20)}
            </button>
          ) : at !== '' ? (
            <button type="button" class="ghost icon tools-back" aria-label={`Back to ${headOf(backOf(at))}`} title={`Back to ${headOf(backOf(at))}: Escape`} onClick={() => go(backOf(at))}>
              {signs.back(phone.value ? 20 : 16)}
            </button>
          ) : null
        }
        title={named}
        titleClass="tools-title"
        away={phone.value ? null : { class: 'context-away', label: 'Close settings', title: 'Close settings', onPress: tools.away }}
      />
      <div class={`context-body table-tools-body${at === '' ? ' tools-at-list' : ' tools-at-part'}`} role="group" aria-label={named} data-part={first || undefined} ref={body}>
        {part}
      </div>
    </aside>
  );
}

/**
 * The panel of a table's page that is not a board (`laid.tsx`): its view's settings as its popover and the row under
 * its tabs have them, its chart where the page hands one (`rowschart.tsx`), and its Details.
 */
export function ViewsTools({ tools, views, rows, what, chart, details, list, parts, counted, own = [] }: { tools: Tools; views: Views; rows: Row[] | null; what: string; chart?: () => ComponentChildren; details?: DetailsOf; list?: Props['list']; parts?: Props['parts']; counted?: { count: number; of: number } | null; own?: string[] }) {
  const tune = tuneOf(views, rows, counted ?? null, what);
  return (
    <TableTools
      tools={tools}
      // A list is drawn from every row in hand, so what two of them share is offered to gather it by, as the popover does.
      layout={{ ...views.menu, groups: rows && (views.layout === 'list' || views.layout === 'graph') ? groupable(views.fields, views.of.name, null, views.group, rows) : views.menu.groups }}
      // A layout the page draws itself (a library's list by folder) colours nothing by rules, and offers none.
      tune={own.includes(views.layout) ? { ...tune, onColours: undefined } : tune}
      view={views.view}
      of={views.of}
      chart={chart}
      details={details}
      list={list}
      parts={parts}
    />
  );
}
