// Each project's repository as the side panel has it, for its Git line's
// branches: read the first time the line is unfolded (`GET
// /api/projects/{id}/git`, as the Git page reads it, which is what has the
// daemon follow the repository whole) and again, one reading at a time,
// as the daemon says the repository may have changed, while the line is
// unfolded. What is said of each branch is `inside.ts`.

import { signal } from '@preact/signals';
import { stream } from './events.ts';
import { OneAtATime, readSeen } from './gitpage.ts';
import type { Seen } from './gitpage.ts';

/** What was last read of each project's repository, by the project's id. */
export const seenOf = signal<Record<string, Seen>>({});

const readers = new Map<string, OneAtATime>();

/** Reads `project`'s repository again, one reading at a time. */
export function readRepository(project: string): void {
  let reader = readers.get(project);
  if (!reader) {
    reader = new OneAtATime(async () => {
      try {
        seenOf.value = { ...seenOf.value, [project]: await readSeen(project) };
      } catch {
        // One that cannot be read is drawn as holding nothing, as a table that cannot be is.
        seenOf.value = { ...seenOf.value, [project]: { project, repository: false } };
      }
    });
    readers.set(project, reader);
  }
  reader.ask();
}

/** How many of its own branches were read of `project` on this page: nothing where it was not read. */
export const branchesRead = (project: string): number | null => {
  const seen = seenOf.value[project];
  return seen ? (seen.branches ?? []).filter((one) => one.remote === undefined).length : null;
};

/** Reads `project`'s repository now and follows it until what is handed back is called. */
export function followRepository(project: string): () => void {
  readRepository(project);
  return stream.on(
    ['project.git.changed'],
    (event) => event.data?.project === project && readRepository(project),
    () => readRepository(project),
  );
}
