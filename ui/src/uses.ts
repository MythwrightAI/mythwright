// What runs in each project, from the instances alive in the factory
// (`GET /api/instances?live=true`): each behaviour or blueprint with an
// instance alive there, by its name whatever version it runs. A project
// that runs nothing has no Behaviours line in the side panel
// (`behaviourlist.ts`, `listsRuns`).

import type { Instance } from './api.ts';
import { nameOf } from './behaving.ts';

/** What runs in a project. */
export interface Uses {
  /** Each name with an instance alive in the project, at any depth, once, in the order first met. */
  applied: string[];
}

/** What runs in each project, by its id, from the instances alive: an instance of no project runs in none. */
export function usesOf(instances: Pick<Instance, 'blueprint' | 'project'>[]): Record<string, Uses> {
  const by: Record<string, Uses> = {};
  for (const one of instances) {
    if (!one.project) continue;
    const uses = (by[one.project] ??= { applied: [] });
    const name = nameOf(one.blueprint);
    if (!uses.applied.includes(name)) uses.applied.push(name);
  }
  return by;
}

/** Whether an event may have changed what some project uses: an instance came or went. */
export function changesUse(topic: string): boolean {
  return ['instance.started', 'instance.active', 'instance.finished', 'instance.stopped', 'instance.failed'].includes(topic);
}
