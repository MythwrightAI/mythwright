// What a reader has chosen of each view of a page and not saved with it:
// the words typed in its search, and on a board the filter and order chosen
// from its Filter and Sort until they are saved (`viewfind.ts`). As Notion
// has them, a view's search, filter and sort sit under its tab and act on
// that view alone, so each is kept by the view: a filter set on a board's
// Board is not its Table's. They are kept by the page's tab, in this
// browser, over the page being read again, and let go of with the tab, as
// the Tools panel beside a table is (`tabletools.ts`).

import { signal } from '@preact/signals';
import { SORTS } from './lanes.ts';
import type { Sort } from './lanes.ts';
import { says, wordsOf } from './matching.ts';
import type { Only } from './ordered.ts';
import type { Field, Row } from './table.ts';
import type { Chosen } from './viewfind.ts';

/** What is kept of one view: the words typed in its search, and what was chosen of its filter and order and not saved. */
export interface ViewKept {
  find?: string;
  chosen?: Chosen;
}

/** Every tab's views as they are kept: by the tab's scope, then by the view (`<project>.<table>.<view>`). */
export type ViewsKept = Record<string, Record<string, ViewKept>>;

/** Where every tab's is kept in the browser. */
export const SAVED_VIEWS = 'client.viewtools';

/** What is held to in each field, where it is a list of words; nothing where it is not. */
function onlyOf(read: unknown): Only | null {
  if (!read || typeof read !== 'object' || Array.isArray(read)) return null;
  const out: Only = {};
  for (const [name, any] of Object.entries(read as Record<string, unknown>)) {
    if (Array.isArray(any) && any.every((one) => typeof one === 'string') && any.length > 0) out[name] = any as string[];
  }
  return Object.keys(out).length > 0 ? out : null;
}

/** One view's, as the browser kept it: what makes no sense is left out, and nothing where nothing is left. */
function oneOf(read: unknown): ViewKept | null {
  if (!read || typeof read !== 'object' || Array.isArray(read)) return null;
  const { find, chosen } = read as Record<string, unknown>;
  const out: ViewKept = {};
  if (typeof find === 'string' && find !== '') out.find = find;
  if (chosen && typeof chosen === 'object' && !Array.isArray(chosen)) {
    const { only, sort } = chosen as Record<string, unknown>;
    out.chosen = { only: onlyOf(only), sort: SORTS.some((one) => one.sort === sort) ? (sort as Sort) : 'placed' };
  }
  return out.find !== undefined || out.chosen !== undefined ? out : null;
}

/** Every tab's views as the browser kept them: what makes no sense is left out, and all of it where nothing was kept. */
export function viewsKeptOf(saved: string | null | undefined): ViewsKept {
  let read: unknown = null;
  try {
    read = JSON.parse(saved ?? 'null');
  } catch {
    return {};
  }
  if (!read || typeof read !== 'object' || Array.isArray(read)) return {};
  const out: ViewsKept = {};
  for (const [scope, views] of Object.entries(read as Record<string, unknown>)) {
    if (!views || typeof views !== 'object' || Array.isArray(views)) continue;
    const kept: Record<string, ViewKept> = {};
    for (const [view, one] of Object.entries(views as Record<string, unknown>)) {
      const each = oneOf(one);
      if (each) kept[view] = each;
    }
    if (Object.keys(kept).length > 0) out[scope] = kept;
  }
  return out;
}

/** What is kept once a tab's view is as `now` says: nothing typed and nothing chosen is as nothing was kept, and is left out. */
export function keepingView(all: ViewsKept, scope: string, view: string, now: ViewKept | null): ViewsKept {
  const { [view]: _, ...others } = all[scope] ?? {};
  const tidy: ViewKept = {};
  if (now?.find) tidy.find = now.find;
  if (now?.chosen) tidy.chosen = now.chosen;
  const views = tidy.find !== undefined || tidy.chosen !== undefined ? { ...others, [view]: tidy } : others;
  const { [scope]: __, ...rest } = all;
  return Object.keys(views).length > 0 ? { ...rest, [scope]: views } : rest;
}

/** What is kept once a tab is closed: nothing of it, its drawer's and its parts' included (scopes under its key). */
export function lettingGo(all: ViewsKept, key: string): ViewsKept {
  const gone = (scope: string) => scope === key || scope.startsWith(`${key}\u0000`);
  if (!Object.keys(all).some(gone)) return all;
  return Object.fromEntries(Object.entries(all).filter(([scope]) => !gone(scope)));
}

/** What a row says that its view's search looks in: its id and every field's value that is words, a number or a list of them. */
function rowSays(row: Row, fields: Field[]): string[] {
  const out = [row.id];
  for (const field of fields) {
    const value = row.data[field.name];
    if (typeof value === 'string' || typeof value === 'number') out.push(String(value));
    else if (Array.isArray(value)) out.push(...value.filter((one) => typeof one === 'string' || typeof one === 'number').map(String));
  }
  return out;
}

/** The rows that have every word typed (in any case) in their id or a field's value: all of them, where nothing is typed. */
export function rowsSought(rows: Row[], typed: string, fields: Field[]): Row[] {
  const words = wordsOf(typed);
  return words.length === 0 ? rows : rows.filter((row) => says(words, rowSays(row, fields)));
}

function readAll(): ViewsKept {
  try {
    return viewsKeptOf(localStorage.getItem(SAVED_VIEWS));
  } catch {
    return {};
  }
}

/** Every tab's views, as they are on this page and kept in the browser. */
export const viewsKept = signal<ViewsKept>(typeof localStorage === 'undefined' ? {} : readAll());

function put(next: ViewsKept): void {
  if (next === viewsKept.peek()) return;
  viewsKept.value = next;
  try {
    if (Object.keys(next).length > 0) localStorage.setItem(SAVED_VIEWS, JSON.stringify(next));
    else localStorage.removeItem(SAVED_VIEWS);
  } catch {
    /* kept while the page is, and not over reading it again */
  }
}

/** Keeps a tab's view as `now` says, or with `null` lets it go. */
export function keepView(scope: string, view: string, now: ViewKept | null): void {
  put(keepingView(viewsKept.peek(), scope, view, now));
}

/** Lets go of everything kept of a tab's views, as a tab that is closed does. */
export function forgetViews(key: string): void {
  put(lettingGo(viewsKept.peek(), key));
}
