// A file shown as itself, followed as it is saved again (`resaved.ts`):
// what is known of it now, from what the daemon last said of it and from
// its project's listing, both of which the page follows already. A view
// reading this is drawn again when either changes.

import { projectFileUrl } from '../api.ts';
import { followed, versioned } from '../resaved.ts';
import type { Followed } from '../resaved.ts';
import { fileHeard, trees } from '../store.ts';

/**
 * What is known now of each of `files` of `project`, and the key of them
 * together, which changes when one of them does. Asked as a view is drawn,
 * the view is drawn again when it changes.
 */
export function resaved(project: string, files: readonly string[]): Followed {
  return followed(project, files, fileHeard.value, trees.value[project]);
}

/** The same, for whatever is asked as it is read and not as a view is drawn: nothing is followed by asking. */
export function resavedNow(project: string, files: readonly string[]): Followed {
  return followed(project, files, fileHeard.peek(), trees.peek()[project]);
}

/** The address of `path` as it is now (as `key` says it is), which a browser has kept nothing of where it changed. */
export function fileNow(project: string, path: string, key: string): string {
  return versioned(projectFileUrl(project, path), key);
}
