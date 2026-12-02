// Whether a project has a design library, as the side panel reads it:
// its tokens among its files as the page has read them (`trees`, kept up
// by the files' events), so that a library made anywhere shows its line.

import { TOKENS } from './designlib.ts';
import { trees } from './store.ts';

/** Whether a project has a design library, and so a Design line. */
export const hasDesign = (project: string): boolean => (trees.value[project] ?? []).some((entry) => entry.path === TOKENS);
