// The blueprints each project runs as the page has them
// (`GET /api/projects/{id}/blueprints`): read where something shows them
// (the project's Blueprints page, its Blueprints line unfolded in the
// side panel) and again, gathered, as an instance of the project begins,
// ends or comes to run something else, as a run of one of its instances
// begins or ends, as a blueprint is loaded or made current, and where the
// stream says it fell behind. Nothing is read on a timer, and nothing is
// followed once nothing shows them. What is said of each is
// `blueprintlist.ts`.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { ordered } from './blueprintlist.ts';
import type { Listed } from './blueprintlist.ts';
import { coalesce, stream } from './events.ts';

/** What was last read of each project's blueprints, by the project's id. */
export const blueprintsOf = signal<Record<string, Listed[]>>({});
/** How many texts from before run in each project, which are no blueprints and are not listed. */
export const textsOf = signal<Record<string, number>>({});
/** Why the last reading of a project's blueprints failed, in the daemon's words. */
export const blueprintsFailed = signal<Record<string, string>>({});
/** Whether a project's blueprints are being read now. */
export const blueprintsReading = signal<Record<string, boolean>>({});

const readers = new Map<string, () => void>();

/** Reads `project`'s blueprints again, once for a burst of asking. */
export function readBlueprints(project: string): void {
  let reader = readers.get(project);
  if (!reader) {
    reader = coalesce(() => {
      blueprintsReading.value = { ...blueprintsReading.value, [project]: true };
      void call<{ blueprints: Listed[]; texts?: number }>('GET', `/projects/${encodeURIComponent(project)}/blueprints`)
        .then((answer) => {
          blueprintsOf.value = { ...blueprintsOf.value, [project]: ordered(answer.blueprints) };
          textsOf.value = { ...textsOf.value, [project]: answer.texts ?? 0 };
          const { [project]: _, ...rest } = blueprintsFailed.value;
          blueprintsFailed.value = rest;
        })
        .catch((err) => (blueprintsFailed.value = { ...blueprintsFailed.value, [project]: err instanceof Error ? err.message : String(err) }))
        .finally(() => (blueprintsReading.value = { ...blueprintsReading.value, [project]: false }));
    }, 150);
    readers.set(project, reader);
  }
  reader();
}

/** How many blueprints were read of `project` on this page: nothing where they were not read. */
export const blueprintsRead = (project: string): number | null => blueprintsOf.value[project]?.length ?? null;

/** What is said that may change what `project` runs, by what was read of it. */
const TOPICS = ['instance.started', 'instance.active', 'instance.finished', 'instance.updated', 'run.started', 'run.finished', 'blueprint.loaded', 'blueprint.current'];

/**
 * Reads `project`'s blueprints now and follows them, until what is
 * handed back is called: what shows them calls it as it is drawn, and
 * that again as it goes.
 */
export function followBlueprints(project: string): () => void {
  readBlueprints(project);
  // An instance of this project's, by what was read: what is said of any other is nothing of the project's.
  const ours = (instance: string | undefined) => !!instance && (blueprintsOf.peek()[project] ?? []).some((one) => one.instances.some((ran) => ran.id === instance));
  return stream.on(
    TOPICS,
    (event) => {
      const begun = event.topic === 'instance.started' && event.data?.project === project;
      if (begun || event.topic.startsWith('blueprint.') || ours(event.source?.instance)) readBlueprints(project);
    },
    () => readBlueprints(project),
  );
}
