// What the Tools panel beside a table holds, as plain values (`views/tabletools.tsx` draws it).
//
// A table's page (a board, a library, any other table) has a panel beside
// it, opened from a button at the end of its head as a document's comments
// are. It takes room beside the table, so that the table stays in sight
// and a change is seen as it is made. It is one list, Settings (Details until
// card 1106, when it was called what the gear's tip says), as Notion's
// view settings are: how the view is looked at (its name, layout, which
// properties it shows, its filter, sort, group and chart, a link to it),
// then the table itself (what declares it, its properties, what acts on it
// by itself, its rows in the Trash, its data, the tables beside it, pins,
// activity, when it was last edited). A line that has more opens it in the
// panel's place (a part), with the way back to the list at the head; a
// part may open one of its own (a filter's condition, a column's type),
// each said by a path: `filter`, `filter/2`, `edit/points/type`. Which
// part shows, and whether the panel is open, are kept by the page's tab,
// in this browser, over the page being read again, and let go of with the
// tab.

import { signal } from '@preact/signals';

/** Where the panel is: `''` for the list, else the path of the part that shows (`filter`, `filter/2`, `edit/points`). */
export type ToolsAt = string;

/** The parts a line of the list opens, each with what its head says. A part's own parts are said by its path after it. */
export const PARTS: { id: string; name: string }[] = [
  { id: 'layout', name: 'Layout' },
  { id: 'properties', name: 'Property visibility' },
  { id: 'filter', name: 'Filter' },
  { id: 'sort', name: 'Sort' },
  { id: 'group', name: 'Group' },
  { id: 'dependencies', name: 'Dependencies' },
  { id: 'load', name: 'Load limit' },
  { id: 'colours', name: 'Conditional colour' },
  { id: 'chart', name: 'Chart' },
  { id: 'types', name: 'Card types' },
  { id: 'edit', name: 'Edit properties' },
  { id: 'automations', name: 'Automations' },
  { id: 'archived', name: 'Archived rows' },
  // Chat about this… (card 1105): the channels, and one of them shown in the panel at `chat/<channel>`.
  { id: 'chat', name: 'Chat' },
  // A project's Telemetry, in the Settings of its Pipelines page (card 1191, `views/telemetry.tsx`).
  { id: 'telemetry', name: 'Telemetry' },
];

/** What the panel's head says where it is: Settings at the list, as the gear that opens it is called, else the part's name. */
export function headOf(at: ToolsAt): string {
  const first = at.split('/')[0];
  return PARTS.find((one) => one.id === first)?.name ?? 'Settings';
}

/** Where the way back goes from `at`: one step nearer the list. */
export function backOf(at: ToolsAt): ToolsAt {
  const steps = at.split('/');
  steps.pop();
  return steps.join('/');
}

/** Where the panel is for what was kept: a part the page has (`has`), with its own path; else the list. */
export function atOf(kept: unknown, has: (part: string) => boolean): ToolsAt {
  if (typeof kept !== 'string' || kept === '') return '';
  const first = kept.split('/')[0]!;
  return PARTS.some((one) => one.id === first) && has(first) && kept.split('/').every((step) => step !== '') ? kept : '';
}

/** What is kept of a tab's panel. */
export interface ToolsKept {
  open: boolean;
  at: ToolsAt;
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
    const { open, at, tab } = one as Record<string, unknown>;
    if (typeof open !== 'boolean') continue;
    // A page may lose a part (a chart): it is asked again of the page as it is drawn (`atOf`).
    out[key] = { open, at: atOf(at ?? tabWas(tab), () => true) };
  }
  return out;
}

/**
 * The part a tab kept before the panel was one list was: Layout and Chart are parts, Details (now Settings) is the list, and a Filter
 * or Sort tab from before those dropped down under the view was Layout.
 */
function tabWas(tab: unknown): unknown {
  return tab === 'details' ? '' : tab === 'filter' || tab === 'sort' ? 'layout' : tab;
}

/** What is kept once a tab's panel is as `now` says: closed on the list is as nothing was kept, and is left out. */
export function keeping(all: Record<string, ToolsKept>, key: string, now: ToolsKept | null): Record<string, ToolsKept> {
  const { [key]: _, ...rest } = all;
  return now && (now.open || now.at !== '') ? { ...rest, [key]: now } : rest;
}

/** What the head's button is called for whoever hears it read out, and what it says to whoever points at it. */
export function toolSaid(open: boolean): { label: string; title: string } {
  // The gear, as on every page's head (the owner, 2026-12-03: "make the side panel a gear icon"), called what it opens.
  return { label: 'Page settings', title: open ? 'Close settings' : 'Settings' };
}

/** Which line the keyboard goes to from the line at `at` of `count`, by a key; nothing for a key that moves it nowhere. */
export function steppedTo(key: string, at: number, count: number): number | null {
  if (count === 0) return null;
  if (key === 'ArrowDown') return at < 0 ? 0 : Math.min(count - 1, at + 1);
  if (key === 'ArrowUp') return at < 0 ? count - 1 : Math.max(0, at - 1);
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  return null;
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

/** The tab whose panel was last asked to take the keyboard where it is opened (by a command, a view's menu, a line). */
export const toolsFocus = signal<string | null>(null);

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

/** Opens a tab's panel at `at`, and has it take the keyboard there, as something the reader asked for by keys would. */
export function askTools(key: string, at: ToolsAt): void {
  toolsFocus.value = key;
  keepTools(key, { open: true, at });
}
