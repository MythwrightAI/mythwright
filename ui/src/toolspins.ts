// The tabs of a channel's Tools panel as the page has them, and changing
// them: the panel's own (which of Media, Channel, Board and Docs the reader
// keeps), the channel's pins for everybody in it, and the reader's own.
//
// The panel's own tabs and the reader's pins are kept with their account
// (`people::arranged`: `tools`, `tabs` and `unseen`), so that they follow
// them to every browser they sign in to; this browser keeps the panel's own
// as well, as it always did, only so that the panel is drawn at once. A
// browser that kept them before they were the account's hands them over
// once, the first time the account's arrangement is read and says none.
//
// The channel's pins are the channel's (`/api/channels/{id}/pins`): read
// for a channel when its panel first shows, and again whenever the daemon
// says they changed (`channel.pins`, which says nothing of what they show)
// and when the stream is back. Pinning and unpinning them is its managers'
// (`manages`), and the daemon asks again.

import { effect, signal } from '@preact/signals';
import { call } from './api.ts';
import type { Channel } from './api.ts';
import { arrange, arrangedRead, arrangement, writesArranged } from './arrangedkept.ts';
import { keptOf, tabsOf } from './context.ts';
import { stream } from './events.ts';
import { manages } from './managed.ts';
import type { Pinned, PublicPin } from './pinned.ts';
import { pinKey, withMine, withUnseen } from './pinned.ts';
import { workspaces } from './spaces.ts';
import { spaceOf, spaceOfChannel } from './workspaces.ts';
import { active, attempt, channels, contextTabs, keepContext, keptContext, me, projects, tellsTools, toast } from './store.ts';

/** The pins of each channel whose panel was shown, for everybody in it, as whoever is signed in may read them. */
export const everyonePins = signal<Record<string, PublicPin[]>>({});

const path = (channel: string) => `/channels/${encodeURIComponent(channel)}/pins`;

/** Reads the pins of `channel` again: none, where they cannot be read. */
export async function readPins(channel: string): Promise<void> {
  const read = await call<{ pins: PublicPin[] }>('GET', path(channel)).catch(() => ({ pins: [] }));
  everyonePins.value = { ...everyonePins.peek(), [channel]: read.pins };
}

/** The pins of `channel`, read the first time they are asked for. */
export function pinsOf(channel: string): PublicPin[] {
  const had = everyonePins.value[channel];
  if (had === undefined) {
    everyonePins.value = { ...everyonePins.peek(), [channel]: [] };
    void readPins(channel);
  }
  return had ?? [];
}

stream.on('channel.pins', (event) => {
  const channel = event.data?.channel;
  if (typeof channel === 'string' && channel in everyonePins.peek()) void readPins(channel);
});
stream.onStatus((up) => {
  if (up) for (const channel of Object.keys(everyonePins.peek())) void readPins(channel);
});
// Somebody else signed in reads every channel's again, as they may.
let signedAs: string | undefined;
effect(() => {
  const actor = me.value?.actor;
  if (actor === signedAs) return;
  signedAs = actor;
  everyonePins.value = {};
});

/** Whether whoever is signed in may pin to `channel` for everybody in it: its managers, as the daemon holds it. */
export function managesPins(channel: Channel | undefined): boolean {
  const who = me.value;
  return !!channel && !!who && manages(channel, { actor: who.actor, scopes: who.principal.scopes });
}

/** Pins `tab` to `channel`'s panel for the reader alone, kept with their account. */
export function pinForMe(channel: string, tab: Pinned): Promise<void> {
  return arrange((now) => withMine(now, channel, tab, true));
}

/** Unpins one of the reader's own from `channel`'s panel. */
export function unpinForMe(channel: string, tab: Pinned): Promise<void> {
  return arrange((now) => withMine(now, channel, tab, false));
}

/** Hides a pin of `channel`'s from the reader alone, or brings it back. */
export function hideForMe(channel: string, tab: Pinned, hidden = true): Promise<void> {
  return arrange((now) => withUnseen(now, channel, tab, hidden));
}

/** Pins `tab` to `channel`'s panel for everybody in it; what the daemon refuses is said in its sentence. */
export async function pinForEveryone(channel: string, tab: Pinned): Promise<boolean> {
  const done = await attempt(() => call<{ pins: PublicPin[] }>('POST', path(channel), { tab }));
  if (done) everyonePins.value = { ...everyonePins.peek(), [channel]: done.pins };
  return !!done;
}

/** Unpins a pin of `channel`'s for everybody in it. */
export async function unpinForEveryone(channel: string, tab: Pinned): Promise<boolean> {
  const done = await attempt(() => call<{ pins: PublicPin[] }>('DELETE', `${path(channel)}?key=${encodeURIComponent(pinKey(tab))}`));
  if (done) everyonePins.value = { ...everyonePins.peek(), [channel]: done.pins };
  return !!done;
}

/** Pins `tab` to `channel`, for the reader or for everybody, and says where. */
export async function pinTo(channel: Channel, tab: Pinned, everyone: boolean, called: string): Promise<void> {
  if (everyone) {
    if (await pinForEveryone(channel.id, tab)) toast(`Pinned to ${called} for everyone in it.`);
    return;
  }
  await pinForMe(channel.id, tab);
  toast(`Pinned to ${called} for you.`);
}

// ---- the channel the reader is in ---------------------------------------------

/** The channel the reader was last in: what a page's Pin to a channel offers first. */
export const lastChannel = signal<string | null>(null);
effect(() => {
  const key = active.value;
  if (key.startsWith('channel:')) lastChannel.value = key.slice('channel:'.length);
});

/**
 * Every channel a page may be pinned to by the reader: those they are in, kept or open, and not archived; of a project's
 * page only those of the project's workspace (the owner, 2026-12-03: a table of one workspace offered a channel of
 * another). Pin to another channel's picker lists them all (`views/pinpicker.tsx`).
 */
export function pinnable(project?: string): Channel[] {
  const who = me.value?.actor;
  const space = project ? spaceOf(project, workspaces.value)?.id : undefined;
  const ours = (channel: Channel) => !space || spaceOfChannel(channel, workspaces.value, projects.value)?.id === space;
  return channels.value.filter((channel) => !channel.conversation && !channel.archived && channel.members.some((member) => member.actor === who) && ours(channel));
}

/** The channels a page's Pin to a channel offers: the one the reader was last in, then the rest they are in, by name, a few. */
export function channelsToPinTo(most = 6, project?: string): Channel[] {
  const mine = pinnable(project);
  const last = mine.find((channel) => channel.id === lastChannel.value);
  const rest = mine.filter((channel) => channel !== last).sort((a, b) => a.name.localeCompare(b.name));
  return (last ? [last, ...rest] : rest).slice(0, most);
}

// ---- the panel's own tabs, with the account --------------------------------------

/** What the browser kept of them before they were the account's: handed over once. */
const keptHere = typeof localStorage === 'undefined' ? null : keptContext('tabs');

// Each change of them is kept with the account, where it may be.
tellsTools((tabs) => {
  if (me.peek() && writesArranged()) void arrange((now) => ({ ...now, tools: tabs }));
});

// The account's, as they are told: drawn, and kept in this browser to be drawn at once next time.
effect(() => {
  const tools = arrangement.value.tools;
  if (!tools) return;
  const now = tabsOf(keptOf(tools));
  if (now.join() === contextTabs.peek().join()) return;
  contextTabs.value = now;
  keepContext('tabs', keptOf(now));
});

// Handed over once, the first time the account's is read and says none, from what this browser kept.
effect(() => {
  if (!arrangedRead.value || !me.value || arrangement.value.tools || keptHere === null || !writesArranged()) return;
  const tabs = contextTabs.peek();
  void arrange((now) => (now.tools ? now : { ...now, tools: tabs }));
});
