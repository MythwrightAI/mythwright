// Each project's environments as the page has them: read once a project
// is listed, and read again for a project when something is said of its
// environments (`project.environment.*`). What one is, and what is shown
// of it, is `projectenvs.ts`; the daemon answers with no secret's value.
//
// It is what the side panel goes by to list a project's Environments,
// what an apply goes by to ask which one, and what Activity goes by to
// say that something runs under none.

import { effect, signal } from '@preact/signals';
import { gathered } from './gathered.ts';
import { coalesce, stream } from './events.ts';
import type { Environment } from './projectenvs.ts';
import { projects } from './store.ts';

/** Each project's environments, by the project's id, as last read. */
export const environmentsOf = signal<Record<string, Environment[]>>({});

/** Who each project's environments as a whole are kept to, as last read (`envmembers.ts`): none for open; `refused`, the daemon's sentence, where they are kept from whoever is signed in. */
export const pagesOf = signal<Record<string, { members: string[]; refused?: string }>>({});

/** The names of `project`'s environments, as far as they were read. */
export const namesOf = (project: string | null | undefined): string[] =>
  project ? (environmentsOf.value[project] ?? []).map((one) => one.name) : [];

// Which reading of each project was last asked for, so that one in late says nothing.
const asked: Record<string, number> = {};

/** Reads `project`'s environments again. */
export async function readEnvironments(project: string): Promise<void> {
  const mine = (asked[project] = (asked[project] ?? 0) + 1);
  try {
    const read = await gathered<{ environments: Environment[]; members?: string[] }>(`/projects/${encodeURIComponent(project)}/environments`);
    if (mine !== asked[project]) return;
    environmentsOf.value = { ...environmentsOf.value, [project]: read.environments };
    pagesOf.value = { ...pagesOf.value, [project]: { members: read.members ?? [] } };
  } catch (err) {
    // Not one whoever is signed in may read, or kept from them: nothing is listed of it, and the page says why.
    if (mine !== asked[project]) return;
    const { [project]: _, ...rest } = environmentsOf.value;
    environmentsOf.value = rest;
    pagesOf.value = { ...pagesOf.value, [project]: { members: [], refused: err instanceof Error ? err.message : String(err) } };
  }
}

// Each project listed is read once; one that is gone is let go of, and
// all of them as somebody signs out (the list is then empty).
effect(() => {
  const listed = projects.value.map((project) => project.id);
  const held = environmentsOf.peek();
  const kept = Object.fromEntries(Object.entries(held).filter(([project]) => listed.includes(project)));
  if (Object.keys(kept).length !== Object.keys(held).length) environmentsOf.value = kept;
  for (const project of listed) if (!(project in asked)) void readEnvironments(project);
  for (const project of Object.keys(asked)) if (!listed.includes(project)) delete asked[project];
});

stream.on('project.environment.*', (event) => {
  const project = event.data.project;
  if (typeof project === 'string') void readEnvironments(project);
});

/** Runs and instances `project`'s environments name, as last read: what is said of one of these may change how one stands. */
function named(project: string): Set<string> {
  const ids = new Set<string>();
  for (const one of environmentsOf.peek()[project] ?? []) {
    for (const id of [one.last?.run, one.last?.instance, one.ran?.run, one.ran?.instance, ...(one.runs ?? []).map((run) => run.run)]) if (id) ids.add(id);
  }
  return ids;
}

/**
 * Follows how `project`'s environments stand, while something shows it
 * (the side panel's Environments line unfolded): read again as something
 * is applied in the project, and as an instance or a run the environments
 * name ends, since what each last ran is said from those; and where the
 * stream says it fell behind. What is changed of one is followed always.
 */
export function followEnvironments(project: string): () => void {
  void readEnvironments(project);
  const again = coalesce(() => void readEnvironments(project), 150);
  return stream.on(
    ['instance.started', 'instance.active', 'instance.finished', 'run.started', 'run.finished'],
    (event) => {
      const ids = named(project);
      const ours = event.data?.project === project || (event.source?.run && ids.has(event.source.run)) || (event.source?.instance && ids.has(event.source.instance));
      if (ours) again();
    },
    again,
  );
}
