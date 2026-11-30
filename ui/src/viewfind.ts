// What the row of a board's views finds and holds its cards to, for the
// whole view at once, in every way it is laid out: the words typed in its
// search, which are the reader's and kept with nothing, and the filter and
// order chosen from its Filter and Sort, which are the reader's too until
// they are saved with the view (its `only` and `sort`), as Notion's view
// bar has them. What one column says of its own cards (`lanes.ts`) is
// applied on top. Nothing here holds the page, so that its tests can read it.

import type { Item } from './api.ts';
import { SORTS } from './lanes.ts';
import type { Sort } from './lanes.ts';
import { wordsOf, says } from './matching.ts';
import { holds } from './ordered.ts';
import type { Only } from './ordered.ts';
import { holding as stampHolding } from './stamps.ts';
import type { Field, Row, View } from './table.ts';

/** The fields of a board the whole view's Filter offers, in its order, each as its menu says it. */
export const WHOLE: { field: string; label: string }[] = [
  { field: 'labels', label: 'Label' },
  { field: 'kind', label: 'Kind' },
  { field: 'assignee', label: 'Assigned to' },
  { field: 'part_of', label: 'Part of' },
  { field: 'status', label: 'Column' },
  { field: 'due', label: 'Due' },
  { field: 'priority', label: 'Priority' },
];

/** What somebody is called where a card is given to them: `agent:ada` is ada, where nothing better is known. */
const bare = (actor: string) => actor.replace(/^[a-z]+:/, '');

/**
 * Whether a card has every word typed (in any case) in its id, title,
 * details, labels or whom it is given to, by their name (`named`) or as
 * they are written.
 */
export function sought(item: Item, words: string[], named: (actor: string) => string = bare): boolean {
  if (words.length === 0) return true;
  const who = item.assignee ? [item.assignee, bare(item.assignee), named(item.assignee)] : [];
  return says(words, [item.id, item.title, item.body, item.labels.join('\n'), ...who]);
}

/** The cards that have what was typed, as `sought` finds them: all of them, where nothing is. */
export function soughtIn(items: Item[], typed: string, named?: (actor: string) => string): Item[] {
  const words = wordsOf(typed);
  return words.length === 0 ? items : items.filter((item) => sought(item, words, named));
}

/** A piece of what a card's face says: marked where it is a word that was typed. */
export interface Piece {
  text: string;
  marked: boolean;
}

/** What a card's face says, in pieces, each word typed marked wherever it is, in any case; one piece where none is. */
export function marks(text: string, words: string[]): Piece[] {
  const lower = text.toLowerCase();
  const spans: [number, number][] = [];
  for (const word of words) {
    if (!word) continue;
    for (let at = lower.indexOf(word); at >= 0; at = lower.indexOf(word, at + 1)) spans.push([at, at + word.length]);
  }
  if (spans.length === 0) return [{ text, marked: false }];
  spans.sort((a, b) => a[0] - b[0] || b[1] - a[1]);
  const joined: [number, number][] = [];
  for (const span of spans) {
    const last = joined.at(-1);
    if (last && span[0] <= last[1]) last[1] = Math.max(last[1], span[1]);
    else joined.push([...span]);
  }
  const out: Piece[] = [];
  let from = 0;
  for (const [start, end] of joined) {
    if (start > from) out.push({ text: text.slice(from, start), marked: false });
    out.push({ text: text.slice(start, end), marked: true });
    from = end;
  }
  if (from < text.length) out.push({ text: text.slice(from), marked: false });
  return out;
}

/** What the reader has chosen of the whole view: what it is held to and the order it is shown in. */
export interface Chosen {
  only: Only | null;
  sort: Sort;
}

/** What is held to nothing in a field is not held to there; nothing at all, where nothing is left. */
export function tidied(only: Only | null | undefined): Only | null {
  const kept = Object.entries(only ?? {}).filter(([, any]) => any.length > 0);
  return kept.length > 0 ? Object.fromEntries(kept) : null;
}

/** What the view, as it is saved, is held to and ordered by. */
export function savedOf(view: Pick<View, 'only' | 'sort'>): Chosen {
  return { only: tidied(view.only), sort: (view.sort as Sort | null | undefined) ?? 'placed' };
}

/** Whether two choices of the view come to the same: the same things held to in each field, whatever their order, and the same order. */
export function alike(a: Chosen, b: Chosen): boolean {
  const said = (only: Only | null) =>
    JSON.stringify(
      Object.entries(tidied(only) ?? {})
        .map(([name, any]) => [name, [...any].sort()] as const)
        .sort(([x], [y]) => x.localeCompare(y)),
    );
  return a.sort === b.sort && said(a.only) === said(b.only);
}

/** How the view is shown now: as the reader chose, where they chose something the view does not say, else as it is saved. */
export function chosenNow(view: Pick<View, 'only' | 'sort'>, draft: Chosen | null | undefined): Chosen {
  return draft ?? savedOf(view);
}

/** What the reader has chosen after one more change: nothing kept apart where it comes to what the view says. */
export function drafted(view: Pick<View, 'only' | 'sort'>, next: Chosen): Chosen | null {
  const tidy = { only: tidied(next.only), sort: next.sort };
  return alike(tidy, savedOf(view)) ? null : tidy;
}

/** A field the whole view's Filter offers, what it is called there, and the things there are to hold the view to in it. */
export interface Filtering {
  field: Field;
  label: string;
  things: string[];
}

/**
 * What the whole view's Filter offers, in its order: each field of
 * `WHOLE` the board keeps, then what every row has that the view shows
 * (`stamps`, when cards were made and last edited and by whom). A choice
 * offers what can be chosen, its columns the board's `columns`, a day the
 * days the cards are wanted by, soonest first, and anything else what any
 * card holds there; each with whatever the view is held to there now. A
 * field with nothing to offer is not offered.
 */
export function filters(fields: Field[], rows: Row[], columns: string[], only: Only | null | undefined, stamps: Field[] = []): Filtering[] {
  const own = WHOLE.flatMap(({ field: name, label }): Filtering[] => {
    const field = fields.find((one) => one.name === name);
    if (!field) return [];
    const now = only?.[name] ?? [];
    const there =
      name === 'status' ? [...columns, ...now.filter((one) => !columns.includes(one))] : field.kind === 'choice' ? [...field.of, ...now.filter((one) => !field.of.includes(one))] : [...new Set([...rows.flatMap((row) => holds(row, field)), ...now])].sort((a, b) => a.localeCompare(b, undefined, { numeric: true }));
    return there.length > 0 ? [{ field, label, things: there }] : [];
  });
  const stamped = stamps.map((stamp): Filtering => ({ ...stampHolding(stamp, rows, only), label: stamp.label_chosen ?? stamp.name }));
  return [...own, ...stamped.filter((one) => one.things.length > 0)];
}

/** What a field is called among the whole view's filters: as its Filter says it, or as its column is headed. */
export function filterCalled(name: string, fields: Field[]): string {
  return WHOLE.find((one) => one.field === name)?.label ?? fields.find((field) => field.name === name)?.label_chosen ?? name.replace(/[-_]/g, ' ');
}

/** One of what the whole view is held to, or the order it is in, said in a chip under the row of views and taken away by its ×. */
export interface Chip {
  /** The field it holds the view by; `sort` for the order. */
  key: string;
  /** What it is called: `Label`, `Sort`. */
  label: string;
  /** What it is held to there, each as it is and as it is said; for the order, the order. */
  things: { thing: string; said: string }[];
  /** The whole of it in words: `Label: ui or ops`, `Sort: Newest first`. */
  said: string;
}

/** The chips of how the view is shown now: a field at a time in the order the Filter offers them, then the order where it is not as placed. */
export function chipsOf(chosen: Chosen, fields: Field[], thing: (field: string, thing: string) => string = (_, one) => one): Chip[] {
  const at = (name: string) => {
    const nth = WHOLE.findIndex((one) => one.field === name);
    return nth < 0 ? WHOLE.length : nth;
  };
  const chip = (key: string, label: string, things: { thing: string; said: string }[]): Chip => ({ key, label, things, said: `${label}: ${things.map((one) => one.said).join(' or ')}` });
  const held = Object.entries(tidied(chosen.only) ?? {})
    .sort(([a], [b]) => at(a) - at(b) || a.localeCompare(b))
    .map(([name, any]) => chip(name, filterCalled(name, fields), any.map((one) => ({ thing: one, said: thing(name, one) }))));
  const order = SORTS.find((one) => one.sort === chosen.sort)?.label ?? chosen.sort;
  return [...held, ...(chosen.sort !== 'placed' ? [chip('sort', 'Sort', [{ thing: chosen.sort, said: order }])] : [])];
}

/** The same choice with the chip `key` taken away: that field held to nothing, or the order as placed. */
export function withoutChip(chosen: Chosen, key: string): Chosen {
  if (key === 'sort') return { ...chosen, sort: 'placed' };
  const only = { ...(chosen.only ?? {}) };
  delete only[key];
  return { ...chosen, only: tidied(only) };
}

/** A day as it is read where a view is held to it: `1 Dec 2026`; anything not a day as it is. */
export function daySaid(day: string): string {
  const [year, month, date] = day.split('-').map(Number);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || !year || !month || !date) return day;
  return new Date(year, month - 1, date).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
}
