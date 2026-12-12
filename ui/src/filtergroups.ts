// Conditions joined by and or by or, as Notion's filter groups are (card 1227): a filter is a list of parts every one of
// which holds, each part a condition or a group of parts that are all to hold (`{ all: [...] }`) or any one of them
// (`{ any: [...] }`), three deep at most. The same shape for a view's filter (`windowed::window::grouped`) and for which
// of an event's items a table filled from telemetry keeps (`[source] where`), each with conditions of its own kind: the
// helpers here know nothing of what a condition says. A condition given nothing to go by is left out of its group, and
// a group left with nothing out of its own, as the daemon does (`groupcases.json`). Plain values, cases in
// `filtergroups.test.ts`.

/** A group of parts: all of them to hold, or any one. */
export type Group<L> = { any: Clause<L>[] } | { all: Clause<L>[] };
/** One part of a filter: a condition, or a group. */
export type Clause<L> = L | Group<L>;
/** How a group's parts are joined. */
export type Join = 'all' | 'any';

/** How deep groups go: a group in a group in a group. */
export const MOST_DEPTH = 3;

/** Whether a part is a group, not a condition. */
export function isGroup<L>(part: Clause<L>): part is Group<L> {
  return typeof part === 'object' && part !== null && !('field' in part) && (Array.isArray((part as { any?: unknown }).any) || Array.isArray((part as { all?: unknown }).all));
}

/** How a group's parts are joined. */
export function joinOf<L>(group: Group<L>): Join {
  return 'any' in group ? 'any' : 'all';
}

/** A group's parts. */
export function partsOf<L>(group: Group<L>): Clause<L>[] {
  return 'any' in group ? group.any : group.all;
}

/** A group of `parts`, joined as `join` says. */
export function grouped<L>(join: Join, parts: Clause<L>[]): Group<L> {
  return join === 'any' ? { any: parts } : { all: parts };
}

/** Every condition of `parts`, those in groups too, in the order they are written. */
export function leavesOf<L>(parts: Clause<L>[]): L[] {
  return parts.flatMap((part) => (isGroup(part) ? leavesOf(partsOf(part)) : [part]));
}

/** How deep the groups of `parts` go: none is 0. */
export function depthOf<L>(parts: Clause<L>[]): number {
  return Math.max(0, ...parts.map((part) => (isGroup(part) ? 1 + depthOf(partsOf(part)) : 0)));
}

/**
 * Whether the parts hold, all of them (or, `join` any, one), each condition by `test`: true or false where it holds or
 * not, null where it holds nothing back, which leaves it out. Null where every part was left out.
 */
export function holdsOf<L>(parts: Clause<L>[], test: (leaf: L) => boolean | null, join: Join = 'all'): boolean | null {
  let said: boolean | null = null;
  for (const part of parts) {
    const one = isGroup(part) ? holdsOf(partsOf(part), test, joinOf(part)) : test(part);
    if (one === null) continue;
    said = said === null ? one : join === 'any' ? said || one : said && one;
  }
  return said;
}

/** Whether a row meets the parts: every one left out, it does. */
export function holds<L>(parts: Clause<L>[], test: (leaf: L) => boolean | null): boolean {
  return holdsOf(parts, test) ?? true;
}

/** The parts with each condition as `change` makes it. */
export function mapLeaves<L>(parts: Clause<L>[], change: (leaf: L) => L): Clause<L>[] {
  return parts.map((part) => (isGroup(part) ? grouped(joinOf(part), mapLeaves(partsOf(part), change)) : change(part)));
}

/** The parts as one builder shows them, with how its lines are joined: a list of one group "any of" is that group's
 * parts, any of them; any other list is its parts, all of them. */
export function topOf<L>(parts: Clause<L>[]): { join: Join; parts: Clause<L>[] } {
  const [only] = parts;
  if (parts.length === 1 && only !== undefined && isGroup(only) && joinOf(only) === 'any') return { join: 'any', parts: partsOf(only) };
  return { join: 'all', parts };
}

/** What one builder's lines come to as a list again: all of them side by side, any of them a group of its own. */
export function listOf<L>(join: Join, parts: Clause<L>[]): Clause<L>[] {
  if (join === 'all' || parts.length === 0) return parts;
  return [{ any: parts }];
}

/** How a group's line reads in a few words: `Any of 2 rules`, `All of 1 rule`. */
export function groupSaid<L>(group: Group<L>): string {
  const count = leavesOf(partsOf(group)).length;
  return `${joinOf(group) === 'any' ? 'Any' : 'All'} of ${count} ${count === 1 ? 'rule' : 'rules'}`;
}

/** The parts with only the conditions `keep` keeps: a group they leave empty goes too. */
export function retained<L>(parts: Clause<L>[], keep: (leaf: L) => boolean): Clause<L>[] {
  return parts.flatMap((part): Clause<L>[] => {
    if (!isGroup(part)) return keep(part) ? [part] : [];
    const inner = retained(partsOf(part), keep);
    return inner.length > 0 ? [grouped(joinOf(part), inner)] : [];
  });
}
