// The Topics panel head's way to the workspace's graph: the command
// `graph.open` (`commandspecs.ts`), run by its id as a button that does
// what a command does runs it, so that it is the palette's too.

import { runCommand } from '../commandlist.ts';
import { onNow } from '../keyed.ts';
import { signs } from './signs.tsx';

export function GraphButton() {
  return (
    <button class="ghost icon brand-act graph-button" aria-label="Graph" title="The graph of the workspace: its pages, documents, cards and records, and what links them" onClick={() => runCommand('graph.open', onNow())}>
      {signs.graph()}
    </button>
  );
}
