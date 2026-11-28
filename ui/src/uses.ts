// What a project uses, as the daemon says it (`/api/blueprints/used`): the
// blueprints applied there that are still alive and the ones that are files
// of its own. A project that runs nothing has no Behaviours line in the
// side panel (`behaviourlist.ts`, `listsRuns`).

/** What a project uses, as the daemon says it. */
export interface Uses {
  /** The blueprints with an instance alive in the project, at any depth. */
  applied: string[];
  /** The project's own, each with the file it is and the files of its own it links. */
  own: { name: string; file: string; links?: string[] }[];
  /** Where a new one of its own is written, as a path of the project's: nothing where it keeps none, or the daemon is from before and does not say. */
  written?: string | null;
}

/** Whether an event may have changed what some project uses: an instance came or went. */
export function changesUse(topic: string): boolean {
  return ['instance.started', 'instance.active', 'instance.finished', 'instance.stopped', 'instance.failed'].includes(topic);
}
