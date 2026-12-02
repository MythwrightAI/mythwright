// What the Tools panel beside a table holds, as plain values (`views/tabletools.tsx` draws it).
//
// A table's page (a board, a library, any other table) has how its view
// is laid out in a panel beside it, opened from a
// button at the end of its head as a document's comments are, and from
// the Layout popover's Open in the panel. It takes room beside the table,
// so that the table stays in sight and a change is seen as it is made.
// Its tabs, in one order: Layout (all the popover holds), Chart where the
// page has a chart to show, and Details: what else is
// done with the page, which its head's gear once held. Whether it is open and
// which tab shows are kept by the page's tab, in this browser, over the
// page being read again, and let go of with the tab. A view's filter and
// sort are not here: they drop down under its Filter and Sort, as Notion's
// do (`views/viewtune.tsx`); a tab kept from before as one is Layout.

import { signal } from '@preact/signals';

/** A tab of the panel, by what it is kept as. */
export type TableTab = 'layout' | 'chart' | 'details';

/** Every tab, in the order they are drawn, each with what it is called. */
const TABS: { id: TableTab; name: string }[] = [
  { id: 'layout', name: 'Layout' },
  { id: 'chart', name: 'Chart' },
  // Last: the others are how the view is looked at, which is what the panel is opened for; this is the thing itself.
  { id: 'details', name: 'Details' },
];

/** The tabs a page's panel has: Chart only where the page has a chart to show. */
export function tabsOf(chart: boolean): { id: TableTab; name: string }[] {
  return TABS.filter((one) => chart || one.id !== 'chart');
}

/** The tab that shows for what was kept: one of the page's tabs, else Layout. */
export function tabOf(kept: unknown, chart: boolean): TableTab {
  return tabsOf(chart).some((one) => one.id === kept) ? (kept as TableTab) : 'layout';
}

/** What is kept of a tab's panel. */
export interface ToolsKept {
  open: boolean;
  tab: TableTab;
}

/** Where every tab's is kept in the browser, by the tab's key. */
export const SAVED_TOOLS = 'client.tabletools';

/** Every tab's panel as the browser kept it: what makes no sense is left out, and all of it where nothing was kept. */
export function keptOf(saved: string | null | undefined): Record<string, ToolsKept> {
  let read: unknown = null;
  try {
    read = JSON.parse(saved ?? 'null');
  } catch {
    return {};
  }
  if (!read || typeof read !== 'object' || Array.isArray(read)) return {};
  const out: Record<string, ToolsKept> = {};
  for (const [key, one] of Object.entries(read as Record<string, unknown>)) {
    if (!one || typeof one !== 'object') continue;
    const { open, tab } = one as Record<string, unknown>;
    if (typeof open !== 'boolean') continue;
    out[key] = { open, tab: TABS.some((each) => each.id === tab) ? (tab as TableTab) : 'layout' };
  }
  return out;
}

/** What is kept once a tab's panel is as `now` says: closed on Layout is as nothing was kept, and is left out. */
export function keeping(all: Record<string, ToolsKept>, key: string, now: ToolsKept | null): Record<string, ToolsKept> {
  const { [key]: _, ...rest } = all;
  return now && (now.open || now.tab !== 'layout') ? { ...rest, [key]: now } : rest;
}

/** What the head's button is called for whoever hears it read out, and what it says to whoever points at it. */
export function toolSaid(open: boolean, chart: boolean): { label: string; title: string } {
  const what = chart ? 'layout, chart and details' : 'layout and details';
  return { label: 'Tools', title: open ? `Put away its ${what}` : `Its ${what}, in a panel beside it` };
}

function readAll(): Record<string, ToolsKept> {
  try {
    return keptOf(localStorage.getItem(SAVED_TOOLS));
  } catch {
    return {};
  }
}

/** Every tab's panel, as it is on this page and kept in the browser. */
export const toolsKept = signal<Record<string, ToolsKept>>(typeof localStorage === 'undefined' ? {} : readAll());

/** Keeps a tab's panel as `now` says, or with `null` lets it go, as a tab that is closed does. */
export function keepTools(key: string, now: ToolsKept | null): void {
  const next = keeping(toolsKept.peek(), key, now);
  if (next === toolsKept.peek()) return;
  toolsKept.value = next;
  try {
    if (Object.keys(next).length > 0) localStorage.setItem(SAVED_TOOLS, JSON.stringify(next));
    else localStorage.removeItem(SAVED_TOOLS);
  } catch {
    /* kept while the page is, and not over reading it again */
  }
}
