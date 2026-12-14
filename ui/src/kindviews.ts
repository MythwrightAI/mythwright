// A board of one card type (card 1032; the owner: "we should be able to see features as their own board, bugs as their
// own board, and tasks as their own board"): a saved view of the board, as Notion keeps one, laid out as a board and
// filtered to the cards of that type, offered in Add a view for each of the board's types. A type its board's hierarchy
// lets be part of others (its `parents`) is gathered by what each card is part of, so tasks stand in a band under the
// feature, bug or issue they belong to. Where a view of the board already shows one type and nothing else, Add a view
// opens it rather than making a second. Plain values: what the board's page does with them is `board.tsx`'s.

import { kindOf } from './kinds.ts';
import type { Condition } from './viewfilter.ts';
import type { Row, Saved, View } from './table.ts';

/** A board of one type, as Add a view offers it: the type, what the view is to be called, and the view there already is. */
export interface KindView {
  kind: string;
  title: string;
  name: string;
  /** The view already held to this type alone, which is opened instead of making another. */
  existing: string | null;
  /** Whether its cards are gathered by what each is part of: its type may be part of others. */
  grouped: boolean;
}

/** `Features`, `Stories`, `Fixes`: a type's name as a board of many of them is called. */
export function plural(title: string): string {
  if (/[^aeiou]y$/i.test(title)) return `${title.slice(0, -1)}ies`;
  if (/(s|x|z|ch|sh)$/i.test(title)) return `${title}es`;
  return `${title}s`;
}

/** The type a view is held to, alone: a filter of one condition, its `kind` any of one type. */
export function heldTo(view: Pick<View, 'filter'>): string | null {
  const [only, ...more] = view.filter ?? [];
  if (!only || more.length > 0 || !('field' in only) || only.field !== 'kind' || only.is !== 'any' || !Array.isArray(only.value) || only.value.length !== 1) return null;
  return typeof only.value[0] === 'string' ? only.value[0] : null;
}

/** The kinds, by id, a kind may be part of: none is no rule. */
export function parentsOfKind(row: Row): string[] {
  const said = row.data.parents;
  return Array.isArray(said) ? said.filter((one): one is string => typeof one === 'string' && one !== '') : [];
}

/** A board of each of the board's `kinds`, of a board whose cards may be part of others where `parted`. */
export function kindViews(kinds: Row[], views: View[], parted: boolean): KindView[] {
  return kinds.map((row) => {
    const { title } = kindOf(row);
    const existing = views.find((view) => view.kind === 'board' && heldTo(view) === row.id)?.name ?? null;
    return { kind: row.id, title, name: plural(title), existing, grouped: parted && parentsOfKind(row).length > 0 };
  });
}

/** The view a board of one type is saved as, named so no other view of the table is called the same. */
export function kindView(one: KindView, taken: string[]): Saved {
  const has = (name: string) => taken.some((other) => other.toLowerCase() === name.toLowerCase());
  let name = one.name;
  for (let nth = 2; has(name); nth++) name = `${one.name} ${nth}`;
  const filter: Condition[] = [{ field: 'kind', is: 'any', value: [one.kind] }];
  return { name, kind: 'board', filter, group: one.grouped ? 'part_of' : null };
}

/** What Add a view offers of `offered`: each type's board, opened where there is one (`look`) and made where not (`make`). */
export function kindsOffered(offered: KindView[], look: (name: string) => void, make: (one: KindView) => void) {
  return {
    heading: 'A board of one type',
    items: offered.map((one) => ({
      key: one.kind,
      name: one.name,
      says: one.existing ? `Open your view of ${one.title} cards` : `Only ${one.title} cards${one.grouped ? ', in a band under what each is part of' : ''}`,
      pick: () => (one.existing ? look(one.existing) : make(one)),
    })),
  };
}
