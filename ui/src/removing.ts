// What removing a project whole takes away (card 1463), as the daemon counts it and as a person reads it.

/** What removing a project would take away, as the daemon counts it. */
export interface Going {
  running: { id: string; blueprint: string; key: string }[];
  agents: string[];
  channels: { id: string; name: string }[];
  tables: string[];
  cards: number;
}

/** Where what removing a project takes is read, and where it is removed. */
export const removing = (id: string) => `/projects/${encodeURIComponent(id)}/remove`;

/** What goes, in lines a person reads: a line a kind, each saying how many and which, and nothing of a kind there is none of. */
export function goingLines(going: Going): string[] {
  const named = (one: string, many: string, all: string[]) => (all.length === 0 ? null : `${all.length} ${all.length === 1 ? one : many}: ${all.join(', ')}`);
  return [
    named('running process', 'running processes', going.running.map((one) => one.blueprint.split('@')[0] ?? one.blueprint)),
    named('agent', 'agents', going.agents),
    named('channel', 'channels', going.channels.map((one) => `#${one.name}`)),
    named('table', 'tables', going.tables),
    going.cards > 0 ? `${going.cards} card${going.cards === 1 ? '' : 's'} on its board` : null,
  ].filter((line): line is string => line !== null);
}
