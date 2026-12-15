// An agent the factory does not start: a program somebody runs for
// themselves, which works with the factory's own command under a name of
// its own (`agents::external` in the daemon). It is listed with the
// agents, is given cards, and is asked nothing: no turn is ever its.
//
// So what a list says of one is not worked out from turns. It is how it
// stands with the factory (invited, joined, stopped), which the daemon
// says with the agent, and which cards it has in hand, read from the
// board of the project it is listed with: a card given to it that is in
// a column past the first and not the last. This holds nothing of the
// page, so that its tests can read it.

import { covers } from './holds.ts';
import { ago } from './util.ts';

/** What the slot of one says runs it: a word no package and no program may be called. */
export const EXTERNAL = 'external';

/** How one stands with the factory, as the daemon says it with the agent. */
export interface Standing {
  joined: boolean;
  invited_until: number | null;
  /** Since when it is connected: an event stream is open under its own credential. */
  connected?: number | null;
  /** When it was last connected, where it is away and ever was. */
  last_connected?: number | null;
  /** Whether that was until the factory stopped without a word, which is all that is known of when it left. */
  until_stopped?: boolean;
  /** When it last asked anything under its own credential, where it is working with no stream open (card 1490). */
  working?: number | null;
  /** When it last asked anything while it was working, where it is not working now and ever was. */
  last_worked?: number | null;
}

/** As much of an agent as this reads. */
export interface Outside {
  name: string;
  adapter: string;
  active: boolean;
  external?: Standing | null;
}

/** Whether an agent is one the factory does not start. */
export function isExternal(slot: { adapter: string } | null | undefined): boolean {
  return slot?.adapter === EXTERNAL;
}

/** As much of a card, and of its board, as this reads. */
export interface Carded {
  id: string;
  status: string;
  assignee: string | null;
  /** When it last changed, which moving it into a column is: what tells the card taken up last. */
  updated?: number;
}
export interface Boarded {
  columns: string[];
  items: Carded[];
}

/** The column a card is worked in, which the card's round moves a card into as its worker takes it (`behaviours::board`). */
export const WORKED = 'doing';

/**
 * The cards given to `name` that it is working on: in the column a card is worked in (card 1459: Staging, Review
 * and every column after Doing wait on somebody else, not on the agent). A board with no such column has its cards
 * in hand in a column past its first and not its last, which is all that is known of a column there. The card
 * changed last first, which is the one taken up last; a board of one column or two has nothing in hand.
 */
export function inHand<C extends Carded>(board: { columns: string[]; items: C[] } | null | undefined, name: string): C[] {
  if (!board) return [];
  const last = board.columns.length - 1;
  const actor = `agent:${name}`;
  const worked = board.columns.includes(WORKED);
  const held = board.items.filter((card) => {
    if (card.assignee !== actor) return false;
    if (worked) return card.status === WORKED;
    const at = board.columns.indexOf(card.status);
    return at > 0 && at < last;
  });
  return held.map((card, at) => ({ card, at })).sort((a, b) => (b.card.updated ?? 0) - (a.card.updated ?? 0) || a.at - b.at).map(({ card }) => card);
}

/** The cards given to `name` that are not done: in any column but the last. */
export function givenTo<C extends Carded>(board: { columns: string[]; items: C[] } | null | undefined, name: string): C[] {
  if (!board) return [];
  const last = board.columns.length - 1;
  const actor = `agent:${name}`;
  return board.items.filter((card) => card.assignee === actor && board.columns.indexOf(card.status) !== last);
}

/** How long from `now` until `until`, in the words an invitation is said in. */
export function within(until: number, now: number): string {
  const hours = (until - now) / 3_600_000;
  if (hours < 1.5) return 'the next hour';
  if (hours < 47.5) return `the next ${Math.round(hours)} hours`;
  return `the next ${Math.round(hours / 24)} days`;
}

/**
 * Whether one is connected, working, or when it last was either, in a few words: connected says an event stream is
 * open under its own credential and no more; working, that it asked something under it lately, with none open
 * (`agents::connected` in the daemon, card 1490).
 */
export function presenceOf(external: Standing | null | undefined, now: number): string {
  if (external?.connected) return 'connected';
  if (external?.working) return 'working';
  const connected = external?.last_connected ?? null;
  const worked = external?.last_worked ?? null;
  if (worked !== null && (connected === null || worked > connected)) return `away, last working ${ago(worked, now)}`;
  if (connected === null) return 'away, never connected';
  return `away, last connected ${ago(connected, now)}${external?.until_stopped ? ' until the factory stopped' : ''}`;
}

/** What its card says of whether it is connected, where it has joined and is in: what it means for whoever reads it. */
export function presenceSaid(slot: Outside, now: number): string | null {
  if (!slot.active || !slot.external?.joined) return null;
  if (slot.external.connected) return 'Connected: it is following what the factory tells it';
  if (slot.external.working) return `Working: it asked the factory something ${ago(slot.external.working, now)}, and reads what is said to it as it works`;
  return `${presenceOf(slot.external, now).replace(/^away/, 'Away')}: nothing answers what is said to it until it connects again`;
}

/** What a list of who is somewhere marks beside one, where it has joined and is in: away, working with no stream open, or nothing for connected. */
export function markOf(slot: Outside): 'away' | 'working' | null {
  if (isAway(slot)) return 'away';
  return slot.active && slot.external?.joined && !slot.external.connected && slot.external.working ? 'working' : null;
}

/** Whether it is away: joined, in, with no stream open, and not working. */
export function isAway(slot: Outside): boolean {
  return slot.active && !!slot.external?.joined && !slot.external.connected && !slot.external.working;
}

/** How one stands, in a few words: whether it has joined, whether an invitation waits, and whether it is connected. */
export function standingOf(slot: Outside, now: number): string {
  if (!slot.active) return 'stopped';
  const until = slot.external?.invited_until ?? null;
  const waits = until !== null && until > now;
  if (slot.external?.joined) return ['joined', waits ? 'invited again' : '', presenceOf(slot.external, now)].filter(Boolean).join(' · ');
  return waits ? 'invited · has yet to join' : 'not joined';
}

/** What a list says an external agent is doing, as it says it of any agent. */
export interface Doing {
  state: 'stopped' | 'working' | 'idle';
  words: string;
}

/**
 * What a list says one is doing: stopped, whatever else is known of it;
 * else at work, with the card it has in hand, and how many more where it
 * has several; else how it stands with the factory. Nothing here says it
 * is idle: what it is at is its own to know, and only a card says.
 */
export function externalDoing(slot: Outside, cards: Carded[], now: number): Doing {
  if (!slot.active) return { state: 'stopped', words: 'stopped' };
  const [first, ...more] = cards;
  if (first) return { state: 'working', words: more.length > 0 ? `working on ${first.id} and ${more.length} more` : `working on ${first.id}` };
  return { state: 'idle', words: standingOf(slot, now) };
}

/** How long an invitation may be said to work, each as the daemon reads it and as it is offered. */
export const LASTS: [string, string][] = [
  ['1h', 'an hour'],
  ['12h', '12 hours'],
  ['1d', 'a day'],
  ['3d', '3 days'],
  ['7d', 'a week'],
  ['14d', '14 days'],
];

/** What a new one is offered to hold: what an agent usually does, as far as whoever invites holds it. Nobody gives what they do not hold. */
export function offeredScopes(usual: string[], mine: string[]): string[] {
  return usual.filter((scope) => covers(mine, scope));
}

/** What a name comes to as the daemon makes one of it: lowercase letters, digits and dashes. */
export function nameOf(typed: string): string {
  return typed
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

/** What the command that joins is, where its program reaches the daemon at `origin`. */
export function joinCommand(cli: string, origin: string): string {
  return `${cli} agent join --url ${origin}`;
}

/** Something said in the journal, as much of it as this reads. */
export interface Said {
  seq: number;
  ts: number;
  topic: string;
  source?: { actor?: string };
  data: any;
}

/** One thing an agent did, in words, and when. */
export interface Did {
  key: string;
  ts: number;
  words: string;
}

/**
 * What `name` did, of what was read of the journal, newest first as it
 * was handed: the cards it moved, changed, added and spoke on, and what
 * it said in channels, as `channelName` calls them. Only what says it
 * did it: an event of somebody else's about a card of its own is not its
 * doing.
 */
export function didOf(events: Said[], name: string, channelName: (id: string) => string | null): Did[] {
  const actor = `agent:${name}`;
  const text = (value: unknown) => (typeof value === 'string' ? value : '');
  const out: Did[] = [];
  for (const event of events) {
    const data = event.data ?? {};
    const by = event.topic === 'channel.message' ? text(data.author) : (event.source?.actor ?? text(data.by));
    if (by !== actor) continue;
    let words = '';
    if (event.topic === 'board.item.moved') words = `moved ${text(data.id)} from ${text(data.from)} to ${text(data.to)}`;
    else if (event.topic === 'board.item.created') words = `added ${text(data.id)}`;
    else if (event.topic === 'board.item.updated') words = text(data.assignee) === actor && Array.isArray(data.changed) && data.changed.includes('assignee') ? `took ${text(data.id)}` : `changed ${text(data.id)}`;
    else if (event.topic === 'record.commented') words = `said on ${text(data.id)}: ${text(data.body)}`;
    else if (event.topic === 'channel.message') {
      const channel = channelName(text(data.channel));
      words = `said in ${channel ? `#${channel}` : 'a channel'}: ${text(data.body)}`;
    }
    if (words) out.push({ key: `${event.seq} ${event.topic}`, ts: event.ts, words });
  }
  return out;
}
