// Groups at the door and on view (card 1065): which groups somebody is
// in, and for each scope they hold whether it is their own or which group
// gives it, so that taking them out of a group says what they lose.
//
// What each group holds is the daemon's to tell whoever manages the
// factory alone (`holds` of `/api/groups`); to anybody else a group is its
// name and who is in it, and nothing here says what it gives them. The
// groups are read once, shared by everything that shows them, and read
// again as something is said of a group (`identity.group.*`): nothing
// polls.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { covers } from './holds.ts';
import type { PeopleGroup } from './peoplegroups.ts';

/** Where one scope somebody holds comes from: their own, the groups that give it, or both. */
export interface Whence {
  scope: string;
  own: boolean;
  /** The names of the groups that give it, in their order. */
  by: string[];
}

/** Every group as last read; `null` until read, and where it could not be. */
export const groupsKnown = signal<PeopleGroup[] | null>(null);

let reading: Promise<void> | null = null;
/** Whether the groups were asked for again while a reading was under way, which may have begun before the change. */
let again = false;

/**
 * Reads the groups, once at a time: asked again while a reading is under way, they are read once more after it, since
 * that reading may have been answered before what was said of them was so.
 */
export function readGroups(): Promise<void> {
  if (reading) {
    again = true;
    return reading;
  }
  reading = call<{ groups: PeopleGroup[] }>('GET', '/groups')
    .then(
      (answer) => {
        groupsKnown.value = answer.groups;
      },
      () => undefined,
    )
    .finally(() => {
      reading = null;
      if (again) {
        again = false;
        void readGroups();
      }
    });
  return reading;
}

/** The groups `actor` is in, by name. */
export function groupsOf(actor: string, groups: PeopleGroup[]): PeopleGroup[] {
  return groups.filter((group) => group.members.includes(actor)).sort((one, other) => one.name.localeCompare(other.name));
}

/** Whether what each of `groups` holds is known to whoever reads them: only to whoever manages the factory. */
export const holdsKnown = (groups: PeopleGroup[]): boolean => groups.every((group) => group.holds !== undefined);

/**
 * For each scope held, of `own` and of what `groups` hold, in that order and each once: whether it is held as one's
 * own, and which groups give it. A scope one holds by an area whole (`board` for `board:read`) is one's own.
 */
export function whence(own: string[], groups: PeopleGroup[]): Whence[] {
  const scopes: string[] = [];
  for (const scope of [...own, ...groups.flatMap((group) => group.holds ?? [])]) if (!scopes.includes(scope)) scopes.push(scope);
  return scopes.map((scope) => ({
    scope,
    own: covers(own, scope),
    by: groups.filter((group) => covers(group.holds ?? [], scope)).map((group) => group.name),
  }));
}

/** What taking somebody who holds `own` out of `group` takes from them: what it gives that nothing else they hold does. */
export function loses(group: PeopleGroup, own: string[], groups: PeopleGroup[]): string[] {
  const others = groups.filter((one) => one.id !== group.id).flatMap((one) => one.holds ?? []);
  return (group.holds ?? []).filter((scope) => !covers(own, scope) && !covers(others, scope));
}

/** Where a scope comes from, in words: `owned` is how one's own is said (`its own`, `their own`). */
export function whenceSaid(one: Whence, owned: string): string {
  const groups = one.by.join(', ');
  if (one.own && groups) return `${owned}, and ${groups}`;
  return one.own ? owned : groups;
}

/** What leaving a group takes, in words. */
export function losesSaid(lost: string[]): string {
  return lost.length === 0 ? 'Leaving it takes nothing: everything it gives is held otherwise too.' : `Leaving it takes ${lost.join(', ')}.`;
}

/** The groups chosen at a door, as their ids, with one more chosen or taken out. */
export function toggled(chosen: string[], id: string, on: boolean): string[] {
  return on ? (chosen.includes(id) ? chosen : [...chosen, id]) : chosen.filter((one) => one !== id);
}
