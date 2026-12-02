// What one column of a board shows of its cards, kept with the board's
// view (`lanes` of the view, by the column's name): its cards held to some
// labels, kinds, assignees or parents and to some words in them, and the
// order they are shown in. Chosen from the column's one menu
// (`views/columnmenu.tsx`); a column held to some says so in its head,
// `3 of 12`. Nothing here holds the page, so that its tests can read it.

import type { Item } from './api.ts';
import { holds, holding, shown } from './ordered.ts';
import type { Only } from './ordered.ts';
import type { Field, Lane, Row, View } from './table.ts';

export type Sort = NonNullable<Lane['sort']>;

/** The orders a column may show its cards in, the first the usual, each as its menu says it. */
export const SORTS: { sort: Sort; label: string }[] = [
  { sort: 'placed', label: 'As placed' },
  { sort: 'newest', label: 'Newest first' },
  { sort: 'priority', label: 'Priority' },
  { sort: 'due', label: 'Due soonest' },
];

/** The fields a column's cards may be held to by its menu, in its order: what each is called there. */
export const FILTERS: { field: string; label: string }[] = [
  { field: 'labels', label: 'Label' },
  { field: 'kind', label: 'Kind' },
  { field: 'assignee', label: 'Assigned to' },
  { field: 'part_of', label: 'Part of' },
];

/** What the view says of a column; nothing said is every card, as placed. */
export function laneOf(view: View, column: string): Lane {
  return view.lanes?.[column] ?? {};
}

/** Whether a column is held to some of its cards: by a field, or by words. */
export function filtering(lane: Lane): boolean {
  return Object.values(lane.only ?? {}).some((any) => any.length > 0) || (lane.text ?? '').trim() !== '';
}

/** Whether a column says anything at all: held to some, or in another order. */
export function says(lane: Lane): boolean {
  return filtering(lane) || (lane.sort ?? 'placed') !== 'placed';
}

/** How a number of cards is said where a column is held to some of them: `3 of 12`, else the whole. */
export function counted(shownCount: number, total: number, held: boolean): string {
  return held ? `${shownCount} of ${total}` : String(total);
}

/**
 * The cards of a column as its lane shows them: those its `only` holds
 * (each field one of what it names) and whose title or body has its text,
 * in its order, or in `whole`'s where it says none of its own (the order
 * the whole view is shown in; nothing, where `items` come in its order). `rows` are the same cards as rows of the
 * board, by id; `priorities` the board's priority words, highest first,
 * where it keeps them (a card that says none is `normal`).
 */
export function laneCards(items: Item[], rows: Row[], lane: Lane, fields: Field[], priorities: string[] = [], whole: Sort | null = 'placed'): Item[] {
  const held = new Set(shown(rows, lane.only, fields).map((row) => row.id));
  const words = (lane.text ?? '').trim().toLowerCase();
  const kept = items.filter((item) => held.has(item.id) && (!words || `${item.title}\n${item.body}`.toLowerCase().includes(words)));
  // Where the whole view is sorted by columns that come to none of these orders, its cards come in that order already.
  const sort = lane.sort ?? whole;
  return sort === null ? kept : sortedBy(kept, sort, priorities);
}

/** Cards in one of the orders a column or a whole view may show them in (`SORTS`), those alike as they were placed. */
export function sortedBy(items: Item[], sort: Sort | null | undefined, priorities: string[] = []): Item[] {
  const kept = [...items];
  const placed = (a: Item, b: Item) => a.position - b.position;
  switch (sort ?? 'placed') {
    case 'newest':
      return kept.sort((a, b) => b.created - a.created || placed(a, b));
    case 'priority': {
      const rank = (item: Item) => {
        const said = String(item.more?.priority ?? '') || 'normal';
        const at = priorities.indexOf(said);
        return at < 0 ? priorities.length : at;
      };
      return kept.sort((a, b) => rank(a) - rank(b) || placed(a, b));
    }
    case 'due': {
      const day = (item: Item) => item.due ?? '9999-12-31';
      return kept.sort((a, b) => day(a).localeCompare(day(b)) || placed(a, b));
    }
    default:
      return kept.sort(placed);
  }
}

/**
 * The view's lanes with `column`'s as `lane` says, and none for a column that says nothing; nothing where no column says anything.
 * A column's order is said where it is not the whole view's (`whole`), which a column that says none follows.
 */
export function withLane(view: View, column: string, lane: Lane, whole: Sort = 'placed'): Record<string, Lane> | null {
  const next: Record<string, Lane> = { ...(view.lanes ?? {}) };
  const tidy: Lane = {};
  const only = Object.fromEntries(Object.entries(lane.only ?? {}).filter(([, any]) => any.length > 0));
  if (Object.keys(only).length > 0) tidy.only = only;
  if ((lane.text ?? '').trim() !== '') tidy.text = lane.text!.trim();
  if (lane.sort && lane.sort !== whole) tidy.sort = lane.sort;
  if (Object.keys(tidy).length > 0) next[column] = tidy;
  else delete next[column];
  return Object.keys(next).length > 0 ? next : null;
}

/** The same lane with one thing of a field turned on or off. */
export function toggled(lane: Lane, field: string, thing: string, on: boolean): Lane {
  return { ...lane, only: holding(lane.only as Only | null | undefined, field, thing, on) };
}

/** The same lane held to nothing, in the order it was in. */
export function cleared(lane: Lane): Lane {
  return { sort: lane.sort ?? null };
}

/** For each field a column's menu holds cards to that the board keeps: the things its cards hold there, and whatever it is held to now. */
export function filterable(fields: Field[], rows: Row[], lane: Lane): { field: Field; label: string; things: string[] }[] {
  return FILTERS.flatMap(({ field: name, label }) => {
    const field = fields.find((one) => one.name === name);
    if (!field) return [];
    const things = new Set<string>(lane.only?.[name] ?? []);
    for (const row of rows) for (const thing of holds(row, field)) things.add(thing);
    return things.size > 0 ? [{ field, label, things: [...things].sort() }] : [];
  });
}
