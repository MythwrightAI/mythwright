// The views of a list that is no table (a project's pipelines): laid out,
// filtered, sorted, gathered and saved under names as a table's are, by
// the one table view (`views/laid.tsx`), and kept in this browser, the
// reader's own, since the daemon keeps views of tables alone. A list is
// handed to `useViews` as a table with no row of its own in the daemon,
// with this door in place of the routes a table's views are saved by:
// every change is saved as it is made, and nothing is a draft.
//
// What a view comes to once saved is `savedIn`, of plain values, with its
// cases in `listviews.test.ts`.

import type { Collection } from './api.ts';
import type { Carried, Field, Saved, View } from './table.ts';

/** Where a list's views are saved, in place of the routes of a table's (`api.saveView`, `api.removeView`). */
export interface ViewsDoor {
  save(of: Collection, view: Saved & Partial<Carried>): Promise<Collection>;
  remove(of: Collection, view: string): Promise<Collection>;
}

/** A list's views with `sent` saved among them: in the place of the one it was called (`was`) or is called, else after the rest. */
export function savedIn(views: readonly View[], sent: Saved & Partial<Carried>): View[] {
  const { was, ...view } = sent;
  const saved: View = { ...view, by: view.by ?? null, saved: true };
  const at = views.findIndex((one) => one.name === (was ?? view.name));
  // Called what another is called, it takes that one's place: two views of a list never share a name.
  const others = views.filter((one, n) => n !== at && one.name !== view.name);
  if (at < 0) return [...others, saved];
  const before = views.slice(0, at).filter((one) => one.name !== view.name).length;
  return [...others.slice(0, before), saved, ...others.slice(before)];
}

/** A list's views without the one called `name`. */
export function removedFrom(views: readonly View[], name: string): View[] {
  return views.filter((one) => one.name !== name);
}

const keyOf = (project: string, name: string) => `client.listviews.${project}.${name}`;

/** The views of a list as this browser keeps them: none, where it keeps none or cannot be read. */
export function viewsKept(project: string, name: string): View[] {
  try {
    const read: unknown = JSON.parse(localStorage.getItem(keyOf(project, name)) ?? '[]');
    return Array.isArray(read) ? (read.filter((one) => one && typeof one === 'object' && typeof one.name === 'string' && typeof one.kind === 'string') as View[]) : [];
  } catch {
    return [];
  }
}

function keep(project: string, name: string, views: View[]): void {
  try {
    localStorage.setItem(keyOf(project, name), JSON.stringify(views));
  } catch {
    /* kept while the page is open, and not after */
  }
}

/**
 * A list of `project` called `name`, with these fields, as a table its views are laid out by: the views this browser
 * keeps, else its `first` (how wide its columns begin too, where it says) and any it begins with `also` (Activity's
 * Processes begins with its Pipelines), which stand as views everybody sees would, and are kept as any once changed.
 */
export function listTable(project: string, name: string, fields: Field[], first: Pick<View, 'name' | 'kind'> & Partial<View>, also: View[] = []): Collection {
  const kept = viewsKept(project, name);
  return { project, name, fields, views: kept.length > 0 ? kept : [{ ...first, by: null }, ...also.map((one) => ({ ...one, by: one.by ?? null }))], store: 'local', owner: null };
}

/**
 * Offers a view a list came to begin with after this browser kept views of its own (Activity's Processes, card 901),
 * once: put first among those kept, as a view it begins with stands, and never again once its reader removed it.
 */
export function offerOnce(project: string, name: string, view: View): void {
  const offered = `${keyOf(project, name)}.offered.${view.name}`;
  try {
    const kept = viewsKept(project, name);
    if (localStorage.getItem(offered) !== null) return;
    localStorage.setItem(offered, '1');
    if (kept.length > 0 && !kept.some((one) => one.name === view.name)) keep(project, name, [{ ...view, by: view.by ?? null }, ...kept]);
  } catch {
    /* offered while the page is open, and not after */
  }
}

/** The door a list's views are saved by: this browser. */
export const KEPT_HERE: ViewsDoor = {
  save: (of, view) => {
    const views = savedIn(of.views, view);
    keep(of.project, of.name, views);
    return Promise.resolve({ ...of, views });
  },
  remove: (of, name) => {
    const views = removedFrom(of.views, name);
    keep(of.project, of.name, views);
    return Promise.resolve({ ...of, views });
  },
};
