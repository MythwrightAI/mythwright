// Which installed extensions a workspace uses (card 1080; the owner, 2026-12-07: "under factory lets include an
// extensions link that shows the extensions being used in that workspace"). One is used where an agent of one of the
// workspace's projects runs on its program, or a process of one of its blueprints runs in one of them. Read from what
// the client holds already (the agents) and what it reads as the line is unfolded (the projects' live processes).

/** What an installed extension is, as far as this asks. */
export interface Installed {
  name: string;
  title: string;
  agent: boolean;
  blueprints?: string[];
}

/** Why one is used here: the agents on its program, the blueprints of its that run, each by name. */
export interface Used<E extends Installed> {
  extension: E;
  agents: string[];
  blueprints: string[];
}

/**
 * The installed extensions, as used by the workspace whose projects are `here` and not: `agents` are the factory's
 * (an agent of no project is of no workspace's), `running` the blueprints of live processes, each with its project.
 * Both lists keep the order the extensions were installed in.
 */
export function usedHere<E extends Installed>(
  installed: readonly E[],
  agents: readonly { name: string; adapter: string; project: string | null }[],
  running: readonly { blueprint: string; project: string | null }[],
  here: ReadonlySet<string>,
): { used: Used<E>[]; unused: E[] } {
  const used: Used<E>[] = [];
  const unused: E[] = [];
  for (const extension of installed) {
    const on = agents.filter((agent) => agent.project !== null && here.has(agent.project) && agent.adapter === extension.name).map((agent) => agent.name);
    const own = (blueprint: string) => (extension.blueprints ?? []).includes(blueprint) || blueprint.startsWith(`${extension.name}/`);
    const runs = [...new Set(running.filter((one) => one.project !== null && here.has(one.project) && own(one.blueprint)).map((one) => one.blueprint))];
    if (on.length > 0 || runs.length > 0) used.push({ extension, agents: on, blueprints: runs });
    else unused.push(extension);
  }
  return { used, unused };
}

/** What a used one is said to be used by, in a few words: `3 agents`, `tracker/issues`, `2 agents, notes/page`. */
export function usedBy(one: Used<Installed>): string {
  const agents = one.agents.length === 0 ? [] : [one.agents.length === 1 ? one.agents[0]! : `${one.agents.length} agents`];
  return [...agents, ...one.blueprints].join(', ');
}
