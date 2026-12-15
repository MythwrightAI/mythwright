// What waits unread in each channel, by who said it (card 1478): people and agents on one side, and on the other the
// factory's tools (its bot, a project's conductor, what the factory itself wrote), whose share is read apart with one
// press. With the newest thing said there, which the inbox's list of what is unread in a workspace shows. These are
// plain values; what follows the stream is `unreadheard.ts`.

import { actorKind, isBot } from './util.ts';

/** The newest thing said in a channel that waits unread. */
export interface Newest {
  author: string;
  author_name: string;
  body: string;
  at: number;
}

/** What waits unread in one channel: how many from people and agents, how many from tools, and the newest. */
export interface Waiting {
  people: number;
  tools: number;
  newest: Newest | null;
}

/** Whether `actor` is one of the factory's tools: its bot, a conductor, or what the factory wrote itself. */
export function isTool(actor: string): boolean {
  const kind = actorKind(actor);
  return isBot(kind) || kind === 'system';
}

/**
 * What waits once `said` was counted unread in its channel, where the channel's count (`unread`) went past what was
 * known of it; and once a channel's count went down (it was read), what is known of it is let go, since what of it was
 * read is not known here.
 */
export function counted(was: Record<string, Waiting>, unread: Record<string, number>, said: Newest & { channel: string }): Record<string, Waiting> {
  const now = unread[said.channel] ?? 0;
  const one = was[said.channel] ?? { people: 0, tools: 0, newest: null };
  const more = now - (one.people + one.tools);
  if (more <= 0) return was;
  const tool = isTool(said.author);
  const newest = { author: said.author, author_name: said.author_name, body: said.body, at: said.at };
  return { ...was, [said.channel]: { people: one.people + (tool ? 0 : more), tools: one.tools + (tool ? more : 0), newest } };
}

/** What is known of each channel kept only where its count is what was counted: a channel read, or counted otherwise, is let go. */
export function kept(was: Record<string, Waiting>, unread: Record<string, number>): Record<string, Waiting> {
  const out: Record<string, Waiting> = {};
  let changed = false;
  for (const [channel, one] of Object.entries(was)) {
    const now = unread[channel] ?? 0;
    if (now > 0 && now >= one.people + one.tools) out[channel] = one;
    else changed = true;
  }
  return changed ? out : was;
}

/** How many of `count` in `channel` are said by people and agents, and how many by tools: one never counted by who is a person's. */
export function split(channel: string, count: number, known: Record<string, Waiting>): { people: number; tools: number } {
  const one = known[channel];
  const tools = Math.min(count, one?.tools ?? 0);
  return { people: count - tools, tools };
}

/** The same of several channels together. */
export function splitAll(channels: string[], unread: Record<string, number>, known: Record<string, Waiting>): { people: number; tools: number } {
  return channels.reduce(
    (sum, channel) => {
      const one = split(channel, unread[channel] ?? 0, known);
      return { people: sum.people + one.people, tools: sum.tools + one.tools };
    },
    { people: 0, tools: 0 },
  );
}

/** What a split says, as a line of the inbox says it. */
export function splitSays({ people, tools }: { people: number; tools: number }): string {
  const parts = [people > 0 ? `${people} from people and agents` : '', tools > 0 ? `${tools} from tools` : ''].filter(Boolean);
  return parts.join(' · ');
}

/**
 * The counts and what is known once the tools' share of `channels` is read: each channel's count less its tools', a
 * channel with nothing left let go, and what people and agents said there kept unread.
 */
export function toolsRead(channels: string[], unread: Record<string, number>, known: Record<string, Waiting>): { unread: Record<string, number>; known: Record<string, Waiting> } {
  const counts = { ...unread };
  const kept = { ...known };
  for (const channel of channels) {
    const one = known[channel];
    if (!one || one.tools === 0) continue;
    const left = Math.max(0, (counts[channel] ?? 0) - one.tools);
    if (left === 0) {
      delete counts[channel];
      delete kept[channel];
    } else {
      counts[channel] = left;
      // The newest said by a tool is read too: what is shown is then what a person or an agent said, where that is known.
      kept[channel] = { people: one.people, tools: 0, newest: one.newest && isTool(one.newest.author) ? null : one.newest };
    }
  }
  return { unread: counts, known: kept };
}

/** The channels among `channels` where something waits, the one said in last first; one with nothing known of when, last. */
export function newestFirst<C extends { id: string }>(channels: C[], unread: Record<string, number>, known: Record<string, Waiting>): C[] {
  return channels.filter((one) => (unread[one.id] ?? 0) > 0).sort((a, b) => (known[b.id]?.newest?.at ?? 0) - (known[a.id]?.newest?.at ?? 0));
}
