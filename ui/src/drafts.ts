// Whose a view of a table is, and what the reader changed of one and
// keeps to themselves until they save it for everybody: one model for
// every page that lays a table out (a board's filter and sort among it).
//
// A view is shared (everybody who may read the table sees it) or
// private (its owner alone: the factory's other people never see it, nor
// any agent). A new one is private. A change to a shared view (its
// filter, sort, columns, layout or lanes) is the reader's own draft, kept
// with their account by the daemon so that it follows them to every
// browser, until they save it for everybody or reset it; a change to
// their own private view is saved as it is made. The daemon hands each
// table out with the reader's drafts beside its views (`drafts`).
//
// Holds nothing of the page, so that its tests can read it.

import type { Carried, Saved, View } from './table.ts';

/** Whether only its owner sees the view: one made by somebody and not shared yet. */
export function isPrivate(view: Pick<View, 'visibility'> | undefined): boolean {
  return view?.visibility === 'private';
}

/** A table's views as the reader has them: each they changed and kept to themselves in place of the one it is a draft of. */
export function asDrafted(views: View[], drafts: View[] | undefined): View[] {
  if (!drafts || drafts.length === 0) return views;
  return views.map((view) => drafts.find((draft) => draft.name === view.name) ?? view);
}

/** The reader's draft of the view called `name`, where they keep one. */
export function draftOf(drafts: View[] | undefined, name: string): View | undefined {
  return drafts?.find((draft) => draft.name === name);
}

/**
 * Whether the daemon keeps a view called `name` of a table that keeps
 * `views`, with the reader's `drafts`: one of its views, or the reader's
 * own changes to the look it is drawn with where it keeps none. Its rows
 * are then read by that name, which is to be judged by the same table as
 * what the view is sorted and filtered by: judged by the table as it was
 * before a first change was saved, the rows were read for the change
 * without the name and at once again with it, and were drawn, taken
 * away and drawn again (`rowsread.ts` starts again on another asking).
 */
export function keptByName(views: View[], drafts: View[] | undefined, name: string): boolean {
  return views.some((view) => view.name === name) || draftOf(drafts, name) !== undefined;
}

/**
 * Where a change goes, for a table that keeps the views `kept` and is
 * drawn with `seen` (which has the look it is drawn with where it keeps
 * none): a new view, a view renamed and a change to one's own private
 * view are saved; a change to a view everybody sees is the reader's draft.
 */
export function goesTo(kept: View[], seen: View[], next: Pick<Saved, 'name' | 'was'>): 'draft' | 'save' {
  if (next.was !== undefined && next.was !== next.name) return 'save';
  if (!seen.some((view) => view.name === next.name)) return 'save';
  return isPrivate(kept.find((view) => view.name === next.name)) ? 'save' : 'draft';
}

/** What a view says, in one order and with nothing said where nothing is: what two that come to the same are written as. */
function said(view: Partial<Saved & Carried>): string {
  const { was: _, ...rest } = view;
  const only = Object.entries(rest.only ?? {})
    .filter(([, any]) => any.length > 0)
    .map(([name, any]) => [name, [...any].sort()] as const)
    .sort(([a], [b]) => a.localeCompare(b));
  // What it leaves out and which stamps it shows are sets, whatever order they were said in; its columns are an order.
  const set = (list: string[] | null | undefined) => (list && list.length > 0 ? [...list].sort() : null);
  const plain = Object.entries({ ...rest, only: only.length > 0 ? Object.fromEntries(only) : null, sort: rest.sort === 'placed' ? null : rest.sort, hides: set(rest.hides), stamps: rest.stamps === null || rest.stamps === undefined ? rest.stamps : [...rest.stamps].sort() })
    .filter(([, value]) => value !== null && value !== undefined && !(typeof value === 'object' && !Array.isArray(value) && Object.keys(value).length === 0))
    .sort(([a], [b]) => a.localeCompare(b));
  return JSON.stringify(plain, (_, value: unknown) => (value && typeof value === 'object' && !Array.isArray(value) ? Object.fromEntries(Object.entries(value).sort(([a], [b]) => a.localeCompare(b))) : value));
}

/** Whether a view the reader changed comes to the view as it is saved (both as a change sends them): their draft is then nothing. */
export function sameAs(next: Partial<Saved & Carried>, saved: Partial<Saved & Carried>): boolean {
  return said(next) === said(saved);
}

/** What the bar over a view the reader changed says, and what it offers whoever may change the table and whoever may not. */
export const DRAFT_SAYS = {
  said: 'Only you see these changes',
  save: 'Save for everyone',
  reset: 'Reset',
};

/** What a view's menu says of who sees it, once: private is private from the factory's other people, not from whoever runs the machine. */
export function whoSees(view: Pick<View, 'visibility'>): string {
  return isPrivate(view)
    ? 'Private: only you see this view, not the factory’s other people nor its agents. Whoever runs this machine can read everything the factory keeps.'
    : 'Shared: everybody who may read this table sees this view.';
}
