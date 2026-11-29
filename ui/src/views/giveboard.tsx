// Giving a project that has none its board: the board that ships, applied
// to it by its name as whoever presses (`std/board`, through the apply
// route), with its columns and where its cards are kept as they usually
// are. What else a board may be set up with is its settings, changed on
// the project's Blueprints page once it runs.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { attempt, nowUses, projectName, toast } from '../store.ts';

/** What gives a project its board. */
export const BOARD = 'std/board';

/** Gives `project` its board; whether it was given. */
export async function giveBoard(project: string): Promise<boolean> {
  const given = await attempt(() => api.apply({ project, blueprint: BOARD, wait: true }));
  if (!given) return false;
  nowUses(project, BOARD);
  toast(`${projectName(project)} has its board.`);
  return true;
}

/** The button that gives a project its board, held while it is being given. */
export function GiveBoard({ project }: { project: string }) {
  const [giving, setGiving] = useState(false);
  return (
    <button
      class="primary"
      disabled={giving}
      onClick={() => {
        setGiving(true);
        void giveBoard(project).finally(() => setGiving(false));
      }}
    >
      {giving ? 'Giving it a board' : 'Give it a board'}
    </button>
  );
}
