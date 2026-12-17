// The row of its project's team an agent on the Members page's Agents tab was brought up by (card 1460): said under
// its line as "team row worker ×1", the row's name opening it in the project's Team table, where its count and the
// rest of it are changed. How many each row asks for is changed in place in the page's drawer, its Team section
// (`membersdrawer.tsx`), and no longer at the head of each project's agents.
//
// The rows are read once for each project and again as one is added, changed or taken away, as every place that
// draws a table's rows does (`within.tsx`).

import { useEffect } from 'preact/hooks';
import type { Slot } from '../api.ts';
import { collections, isTeam } from '../store.ts';
import { teamCount, teamRowOf, teamTitle } from '../teamcount.ts';
import { useEvents } from '../ui.tsx';
import { openRow } from './records.tsx';
import { rowsOf } from './within.tsx';

const CHANGES = ['record.created', 'record.updated', 'record.removed'];

/** The team row `slot` was brought up by, where it is of a project whose team the reader may read and has a role there. */
export function TeamRowLink({ slot }: { slot: Slot }) {
  const project = slot.project;
  const table = project ? (collections.value[project] ?? []).find(isTeam) : undefined;
  return project && table && slot.role ? <Linked project={project} table={table.name} role={slot.role} /> : null;
}

function Linked({ project, table, role }: { project: string; table: string; role: string }) {
  const held = rowsOf(project, table);
  useEffect(() => held.read(), [project, table]);
  useEvents(CHANGES, (event) => event.data?.project === project && event.data?.collection === table && held.read(), [project, table]);
  const row = teamRowOf(held.rows.value ?? [], role);
  if (!row) return null;
  const title = teamTitle(row);
  return (
    <span class="agent-team faint">
      {/^[aeiou]/i.test(role) ? 'an' : 'a'} {role} · team row{' '}
      <button type="button" class="link team-row-open" title={`Open the ${title} row in the Team table`} onClick={() => openRow(project, table, row)}>
        {title} ×{teamCount(row)}
      </button>
    </span>
  );
}
