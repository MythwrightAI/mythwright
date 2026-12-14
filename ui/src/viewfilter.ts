// What a view says it is filtered and sorted by, read the same however it
// was saved: its `filter` and `sorts` as a view is saved now, and what a view
// saved before said (`only`, the things each column was held to; a board's
// `sort`, one of four orders), as the same. Plain values that `table.ts` can
// carry from one way of laying a view out to another; what a condition does
// is `filtering.ts`'s. Nothing here imports from the page.

import type { Clause } from './filtergroups.ts';
import type { Sort, View } from './table.ts';

/** One condition of a view's filter, as the view keeps it: a column, what it is to be, and what it is given. */
export interface Condition {
  field: string;
  is: string;
  value?: unknown;
}

/** One part of a view's filter: a condition, or a group of them joined by and or by or (`filtergroups.ts`). */
export type FilterPart = Clause<Condition>;

/** How far back a time is held to, widest first, as a view from before said it (`stamps.ts` `REACHES`). */
const WIDEST = ['quarter', 'month', 'week', 'day', 'hour'];

/** What a view was held to before a filter could say more, as conditions: each column any of the things, a time since how far back. */
export function fromOnly(only: Record<string, string[]> | null | undefined, kindOf: (name: string) => string | undefined): Condition[] {
  return Object.entries(only ?? {})
    .filter(([, any]) => any.length > 0)
    .map(([field, any]): Condition => {
      if (kindOf(field) !== 'time') return { field, is: 'any', value: [...any] };
      const widest = WIDEST.find((word) => any.includes(word));
      return widest ? { field, is: 'since', value: widest } : { field, is: 'since' };
    });
}

/** What a board's order from before comes to as columns: the newest made first, the highest priority first, the soonest wanted first. */
export const ORDERS: Record<string, Sort[]> = {
  newest: [{ field: 'created', down: true }],
  priority: [{ field: 'priority', down: false }],
  due: [{ field: 'due', down: false }],
};

/** What a view's records are sorted by, one column after another: as it says, or as a board's order from before comes to. */
export function sortsOf(view: Pick<View, 'sorts' | 'sort'> | null | undefined): Sort[] {
  if (view?.sorts && view.sorts.length > 0) return view.sorts.map((one) => ({ field: one.field, down: one.down === true }));
  return ORDERS[view?.sort ?? ''] ?? [];
}

/** The board's order from before that sorts come to, where they come to one (`placed` for none); nothing for any other. */
export function orderOf(sorts: Sort[]): 'placed' | 'newest' | 'priority' | 'due' | null {
  if (sorts.length === 0) return 'placed';
  const found = Object.entries(ORDERS).find(([, one]) => one.length === sorts.length && one.every((sort, nth) => sort.field === sorts[nth]!.field && sort.down === sorts[nth]!.down));
  return (found?.[0] as 'newest' | 'priority' | 'due' | undefined) ?? null;
}

/** Sorts as the daemon is asked them: each column, greatest first written after `-`, by commas. */
export function sortsSaid(sorts: Sort[]): string {
  return sorts.map((one) => `${one.down ? '-' : ''}${one.field}`).join(',');
}

/** Sorts said as one or as a list, as a list: none where none is said. */
export function sortList(sort: Sort | Sort[] | null | undefined): Sort[] {
  return Array.isArray(sort) ? sort : sort ? [sort] : [];
}

/** The same sorts with the one at `from` put at `to`: what a line of Sort carried, or moved by the arrows, comes to. */
export function movedTo(sorts: Sort[], from: number, to: number): Sort[] {
  const next = [...sorts];
  const [one] = next.splice(from, 1);
  if (one) next.splice(Math.max(0, Math.min(to, next.length)), 0, one);
  return next;
}
