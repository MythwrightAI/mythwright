// A blind council's seat channels (card 1076, P3; grouped in the side panel by card 1334): each agent that sits
// answers in a channel of the council's project kept to it and whoever added the council, called
// `@<council> in #<channel> · <agent>` (`seatChannel` in `behaviours/std/council-session.js`). The side panel draws
// each under its council, in the channel the council is a member of, as Notion nests a page under its parent, and not
// among the project's channels, where it is a channel of its own only to whoever arranged it so.

/** What a channel is, as far as finding seat channels goes. */
export interface Seated {
  id: string;
  name: string;
  project: string | null;
  kept?: boolean;
  title?: string;
  archived?: unknown;
  conversation?: boolean;
  members: { actor: string }[];
}

/** How the title of a seat channel of `council` in `channel` begins: the agent's name follows it. */
export function seatPrefix(council: string, channel: string): string {
  return `@${council} in #${channel} · `;
}

/** The seat channels of the council called `council` in `asking` that the reader has, by the agent each is of, in that order. */
export function seatChannelsOf<C extends Seated>(all: C[], asking: Seated, council: string): { agent: string; channel: C }[] {
  const prefix = seatPrefix(council, asking.name);
  return all
    .filter((one) => one.kept && !one.conversation && !one.archived && one.project === asking.project && (one.title ?? '').startsWith(prefix))
    .map((channel) => ({ agent: (channel.title ?? '').slice(prefix.length), channel }))
    .filter((one) => one.agent !== '')
    .sort((a, b) => a.agent.localeCompare(b.agent));
}

/** Every channel the reader has that is a seat channel of a council of a channel they have: drawn under that council. */
export function seatChannelIds(all: Seated[]): Set<string> {
  const ids = new Set<string>();
  for (const asking of all) {
    if (asking.kept && asking.conversation) continue;
    for (const member of asking.members) {
      if (!member.actor.startsWith('council:')) continue;
      for (const one of seatChannelsOf(all, asking, member.actor.slice('council:'.length))) ids.add(one.channel.id);
    }
  }
  return ids;
}
