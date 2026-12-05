// Who a project's environments are kept to, as the client shows it: the
// page's members (the environments as a whole) and an environment's own,
// each a person or an agent by their actor (`user:<id>`, `agent:<name>`).
// Open, with nobody named, to whoever may read the project; once anybody
// is named, to them and to whoever manages the environments (who may change
// their secrets). Worked out from what the daemon answers and nothing else.

import { covers } from './holds.ts';

/** A member as the list shows them. */
export interface Member {
  actor: string;
  name: string;
  kind: 'person' | 'agent';
}

/** Somebody who may be added, as the picker offers them. */
export interface Offered {
  who: string;
  name: string;
  kind: 'person' | 'agent';
}

/** Whoever holds `scopes` manages the environments: says who they are kept to, and sees every one. */
export const manages = (scopes: string[]): boolean => covers(scopes, 'environments:secrets');

/** Each member by name: a person by what the people known say, an agent by its own name, one not known by their actor. */
export function membersOf(actors: string[] | undefined, people: readonly { actor: string; name: string }[]): Member[] {
  return (actors ?? []).map((actor) => {
    if (actor.startsWith('agent:')) return { actor, name: actor.slice('agent:'.length), kind: 'agent' };
    return { actor, name: people.find((one) => one.actor === actor)?.name ?? 'Somebody', kind: 'person' };
  });
}

/** Those who may be added, by part of their name, people and agents, none already in: the ones whose names begin so first. */
export function addableOf(typed: string, agents: readonly string[], people: readonly { actor: string; name: string }[], members: readonly string[]): Offered[] {
  const word = typed.trim().toLowerCase();
  const all: (Offered & { actor: string })[] = [
    ...people.map((one) => ({ who: one.actor, actor: one.actor, name: one.name, kind: 'person' as const })),
    ...agents.map((name) => ({ who: `agent:${name}`, actor: `agent:${name}`, name, kind: 'agent' as const })),
  ].filter((one) => !members.includes(one.actor) && (word === '' || one.name.toLowerCase().includes(word)));
  const starts = (one: { name: string }) => (one.name.toLowerCase().startsWith(word) ? 0 : 1);
  return all.sort((a, b) => starts(a) - starts(b) || a.name.localeCompare(b.name)).map(({ who, name, kind }) => ({ who, name, kind }));
}

/**
 * Who may do the standard things with the environments: see them, their
 * variables' values (not their secrets) and their runs, and run one as its
 * rules allow. Everyone who may open the project, with nobody named, as a
 * project's people need nothing added by hand for the work of every day;
 * once members are named, they. The daemon's own default (`members::Looking`);
 * running takes `blueprints:run`, which a project's member holds.
 */
export function standardSaid(members: string[] | undefined): { who: string; may: string } {
  const named = (members?.length ?? 0) > 0;
  return {
    who: named ? 'Its members' : 'Everyone in the project',
    may: "See the environments, their variables and runs, and run one as its rules allow.",
  };
}

/**
 * What takes a right of its own, given apart, kept as granular as the daemon
 * holds them: secrets and members `environments:secrets`; an environment
 * made, removed or changed `projects:write`, `shell` and `secrets:use`
 * (`environments::asked::CHANGING`); fetching `projects:write` and `shell`.
 */
export const GRANULAR = {
  who: 'Given apart',
  may: 'Secrets and who the members are; adding or removing an environment, and changing its variables, builder or rules; fetching branches. Each is a right of its own, given to whom it is meant for.',
};

/** What the page's members come to, in a sentence. */
export function pageSaid(members: string[] | undefined): string {
  const many = members?.length ?? 0;
  if (many === 0) return 'Open: whoever may read the project sees its environments and does the standard things with them. Add members to keep them to those you name.';
  return `Kept to ${many === 1 ? 'one member' : `${many} members`} and whoever manages environments: nobody else sees this page or its environments.`;
}

/** What an environment's members come to, in a sentence. */
export function oneSaid(name: string, members: string[] | undefined): string {
  const many = members?.length ?? 0;
  if (many === 0) return `Open: whoever sees the project's environments sees ${name}, and may run it as their scopes let them.`;
  return `Kept to ${many === 1 ? 'one member' : `${many} members`} and whoever manages environments: only they see its variables, use its secrets and run it.`;
}
