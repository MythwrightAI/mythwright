// How somebody arranged the side panel, as the daemon keeps it with their
// account (`people::arranged`), and what it comes to on the page: their
// groups of channels and the channels pinned to the top (`channelgroups.ts`,
// a `Grouping`), what is pinned at the top of Resources (`lately.ts`), and
// the lines they hid from a project's tree (`hidden`, theirs alone: how
// the project is laid out for everybody is its outline, `outline.ts`).
//
// What is kept is text and nothing more: a channel by its id, a thing by
// how it is kept (`keptAs`: what an address said after its `#` before
// addresses were paths, which every pin from before says). Here is what
// goes between the two, and what is decided of what a browser kept before
// the account kept anything, with nothing of the page in it.

import type { Grouping } from './channelgroups.ts';
import { NO_GROUPS } from './channelgroups.ts';
import { isThing } from './lately.ts';
import type { PinTab } from './pinned.ts';
import type { Tab } from './tab.ts';
import { fromKept, keptAs, tabKey } from './tab.ts';

export interface Arrangement {
  /** The groups, in the order they were made, each with its channels. */
  groups: { id: string; name: string; channels: string[] }[];
  /** The channels pinned to the top. */
  pinned: string[];
  /** What is pinned in Resources, each by its address. */
  things: string[];
  /** The lines hidden from projects' trees, each `<project>/<key>` (`hiddenOf`); said only where there are any. */
  hidden?: string[];
  /** The Tools panel's own tabs kept beside every channel (`context.ts`); nothing where they were never said. */
  tools?: string[];
  /** The tabs pinned to a channel's Tools panel for oneself (`pinned.ts`); said only where there are any. */
  tabs?: PinTab[];
  /** A channel's pins hidden from oneself; said only where there are any. */
  unseen?: PinTab[];
}

/** What an arrangement says of the Tools panel, each part only where it says it. */
const toolsPart = (arrangement: Arrangement): Pick<Arrangement, 'tools' | 'tabs' | 'unseen'> => ({
  ...(arrangement.tools ? { tools: arrangement.tools } : {}),
  ...(arrangement.tabs?.length ? { tabs: arrangement.tabs } : {}),
  ...(arrangement.unseen?.length ? { unseen: arrangement.unseen } : {}),
});

export const NOTHING_ARRANGED: Arrangement = { groups: [], pinned: [], things: [] };

/** What the daemon hands of an arrangement. */
export interface KeptArrangement {
  /** Nothing where the account never kept one. */
  arrangement: Arrangement | null;
  /** How many times it was written: the later of two is told by it. */
  nth: number;
}

/** The groups and pins of channels an arrangement says. */
export function groupingFrom(arrangement: Arrangement): Grouping {
  if (!arrangement.groups.length && !arrangement.pinned.length) return NO_GROUPS;
  const of: Record<string, string> = {};
  for (const group of arrangement.groups) for (const channel of group.channels) of[channel] = group.id;
  return { groups: arrangement.groups.map(({ id, name }) => ({ id, name })), of, pinned: [...arrangement.pinned] };
}

/** The things an arrangement says are pinned, as tabs: an address that opens nothing that is kept to hand is passed over. */
export function thingsFrom(arrangement: Arrangement): Tab[] {
  const seen = new Set<string>();
  return arrangement.things.flatMap((address) => {
    const tab = fromKept(address);
    if (!tab || !isThing(tab) || seen.has(tabKey(tab))) return [];
    seen.add(tabKey(tab));
    return [tab];
  });
}

/** An arrangement of these groups and pins and these things, as it is kept. */
export function arrangementOf(grouping: Grouping, things: Tab[]): Arrangement {
  return {
    groups: grouping.groups.map((group) => ({ ...group, channels: Object.keys(grouping.of).filter((channel) => grouping.of[channel] === group.id) })),
    pinned: [...grouping.pinned],
    things: things.flatMap((thing) => keptAs(thing) ?? []),
  };
}

/** The same arrangement with its groups and pins of channels changed. */
export function withGrouping(arrangement: Arrangement, grouping: Grouping): Arrangement {
  return { ...arrangementOf(grouping, []), things: arrangement.things, ...hiddenPart(arrangement.hidden ?? []), ...toolsPart(arrangement) };
}

/** The same arrangement with what is pinned in Resources changed. */
export function withThings(arrangement: Arrangement, things: Tab[]): Arrangement {
  return { ...arrangement, things: arrangementOf(NO_GROUPS, things).things };
}

/** Whether an arrangement says nothing at all. */
export function isEmpty(arrangement: Arrangement): boolean {
  return !arrangement.groups.length && !arrangement.pinned.length && !arrangement.things.length && !arrangement.hidden?.length && Object.keys(toolsPart(arrangement)).length === 0;
}

/** The part that says what is hidden, where anything is: an arrangement that hides nothing says nothing of it, as the daemon hands it. */
const hiddenPart = (hidden: string[]): Pick<Arrangement, 'hidden'> => (hidden.length ? { hidden } : {});

/** How a line of a project's tree is said among what is hidden: the project's id and the line's key in its outline. */
export const hiddenAs = (project: string, thing: string): string => `${project}/${thing}`;

/** The keys of the lines somebody hid from `project`'s tree, in the order they hid them. */
export function hiddenOf(arrangement: Arrangement, project: string): string[] {
  const of = `${project}/`;
  return (arrangement.hidden ?? []).filter((one) => one.startsWith(of)).map((one) => one.slice(of.length));
}

/** The same arrangement with the line `thing` of `project` hidden from its tree, or shown again; one hidden already stays where it was. */
export function withHidden(arrangement: Arrangement, project: string, thing: string, hidden: boolean): Arrangement {
  const one = hiddenAs(project, thing);
  const rest = (arrangement.hidden ?? []).filter((each) => each !== one);
  const next = hidden ? ((arrangement.hidden ?? []).includes(one) ? (arrangement.hidden ?? []) : [...rest, one]) : rest;
  const { hidden: _, ...others } = arrangement;
  return { ...others, ...hiddenPart(next) };
}

/** The same arrangement with every line of `project` shown again. */
export function shownAgain(arrangement: Arrangement, project: string): Arrangement {
  const { hidden: _, ...others } = arrangement;
  return { ...others, ...hiddenPart((arrangement.hidden ?? []).filter((one) => !one.startsWith(`${project}/`))) };
}

/**
 * What is done with what a browser kept before arrangements were the
 * account's, the first time the account's is read: sent to be kept where
 * the account keeps none and the browser has anything (`send`), and taken
 * out of the browser either way, without merging, where the account keeps
 * one already.
 */
export function takenUp(account: Arrangement | null, before: { grouping: Grouping; pinned: Tab[] }): { send: Arrangement | null } {
  if (account) return { send: null };
  const kept = arrangementOf(before.grouping, before.pinned);
  return { send: isEmpty(kept) ? null : kept };
}

/** Whether what was heard is later than what the page has: an answer and what is said of it may come in either order. */
export function isLater(had: number, heard: number): boolean {
  return heard > had;
}

/** A change of an arrangement, worked out from it as the account keeps it (`arrangedkept.ts`). */
export type ArrangementChange = (now: Arrangement) => Arrangement;

/**
 * What the page draws while changes asked here are on their way: the
 * arrangement as the account keeps it (an answer, a reading, or what
 * another page said), with each of those changes made over it in the
 * order they were asked. Drawn as it came, the answer to one change took
 * every change asked after it off the page until that one was answered:
 * two channels carried out of their group in the time one is saved, the
 * first was back in its group as the second was let go. A change is a
 * function of what the account keeps, so made over what already holds it
 * (said before its answer came) it comes to the same.
 */
export function drawnOver(kept: Arrangement, waiting: readonly ArrangementChange[]): Arrangement {
  return waiting.reduce((now, change) => change(now), kept);
}

/**
 * The arrangement as a browser keeps a copy of it, only so that the panel
 * is drawn at once before the account's is read: without the channels the
 * page does not list (taken away, or kept from whoever reads it) and the
 * things it knows to be gone, so that the browser keeps nothing of them.
 * `listed` is nothing while the channels were not read.
 */
export function copyOf(arrangement: Arrangement, listed: Set<string> | null, gone: (thing: Tab) => boolean): Arrangement {
  const there = (channel: string) => listed === null || listed.has(channel);
  return {
    groups: arrangement.groups.map((group) => ({ ...group, channels: group.channels.filter(there) })),
    pinned: arrangement.pinned.filter(there),
    things: arrangement.things.filter((address) => {
      const tab = fromKept(address);
      return !tab || !gone(tab);
    }),
    ...hiddenPart(arrangement.hidden ?? []),
    ...toolsPart(arrangement),
  };
}

/** A copy a browser kept, read: anything that is not one is nothing. */
export function copyRead(saved: string | null | undefined): Arrangement | null {
  if (!saved) return null;
  try {
    const read = JSON.parse(saved) as Partial<Arrangement> | null;
    if (typeof read !== 'object' || read === null || Array.isArray(read)) return null;
    const texts = (list: unknown) => (Array.isArray(list) ? list.filter((one): one is string => typeof one === 'string') : []);
    const groups = (Array.isArray(read.groups) ? read.groups : []).flatMap((group) =>
      group && typeof group.id === 'string' && typeof group.name === 'string' ? [{ id: group.id, name: group.name, channels: texts(group.channels) }] : [],
    );
    const pins = (list: unknown) => (Array.isArray(list) ? list.filter((one): one is PinTab => typeof one?.channel === 'string' && typeof one?.tab?.kind === 'string') : []);
    const tools = Array.isArray(read.tools) ? texts(read.tools) : undefined;
    return { groups, pinned: texts(read.pinned), things: texts(read.things), ...hiddenPart(texts(read.hidden)), ...toolsPart({ ...NOTHING_ARRANGED, tools, tabs: pins(read.tabs), unseen: pins(read.unseen) }) };
  } catch {
    return null;
  }
}
