// A project's team at the head of its agents on the Members page's
// Agents tab (card 1050): each row of its team (the table the daemon says
// is the `team` setting's, `agents`) as what it is called and how many
// agents it brings up, the count changed in place by whoever may change
// the team, and each row opened to its form, where the rest of it is
// changed or the row taken away. The agents a row brings up are listed
// under it on the page as they always were.
//
// The rows are read once and again as one is added, changed or taken
// away, as every place that draws a table's rows does (`within.tsx`).

import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Row } from '../table.ts';
import { covers } from '../holds.ts';
import { attempt, collections, isTeam, me } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { openRow } from './records.tsx';
import { rowsOf } from './within.tsx';

const CHANGES = ['record.created', 'record.updated', 'record.removed'];

/** The rows of `project`'s team, where it has one the reader may read. */
export function TeamRows({ project }: { project: string }) {
  const table = (collections.value[project] ?? []).find(isTeam);
  return table ? <Team project={project} name={table.name} /> : null;
}

function Team({ project, name }: { project: string; name: string }) {
  const held = rowsOf(project, name);
  useEffect(() => held.read(), [project, name]);
  useEvents(CHANGES, (event) => event.data?.project === project && event.data?.collection === name && held.read(), [project, name]);
  const rows = held.rows.value ?? [];
  // Changing the team takes what changing any of its rows does: the daemon refuses the rest, in its own words.
  const may = covers(me.value?.principal.scopes ?? [], 'agents:write');
  if (rows.length === 0) return null;
  return (
    <ul class="team-rows" aria-label="Its team">
      {rows.map((row) => (
        <TeamRow key={row.id} project={project} name={name} row={row} may={may} />
      ))}
    </ul>
  );
}

/** How many a row says it brings up: what it says, else one, as the fleet reads it. */
const countOf = (row: Row): number => {
  const said = Number(row.data.count);
  return Number.isFinite(said) && row.data.count !== null && row.data.count !== undefined && row.data.count !== '' ? said : 1;
};

function TeamRow({ project, name, row, may }: { project: string; name: string; row: Row; may: boolean }) {
  const title = String(row.data.title ?? row.id);
  const [count, setCount] = useState(String(countOf(row)));
  useEffect(() => setCount(String(countOf(row))), [row.data.count]);
  const keep = async () => {
    const wanted = Number(count);
    if (count.trim() === '' || !Number.isInteger(wanted) || wanted === countOf(row)) {
      setCount(String(countOf(row)));
      return;
    }
    const changed = await attempt(() => api.setRecord(row.id, { count: wanted }));
    if (!changed) setCount(String(countOf(row)));
  };
  return (
    <li class="team-row" data-row={row.id}>
      <button type="button" class="team-row-open link truncate" title={`Open the ${title} row`} onClick={() => openRow(project, name, row)}>
        {title}
      </button>
      <span class="team-times" aria-hidden="true">
        ×
      </span>
      {may ? (
        <input
          class="team-count"
          type="number"
          min={0}
          step={1}
          inputMode="numeric"
          aria-label={`How many ${title} agents`}
          value={count}
          onInput={(event) => setCount((event.target as HTMLInputElement).value)}
          onBlur={() => void keep()}
          onKeyDown={(event) => {
            if (event.key === 'Enter') (event.target as HTMLInputElement).blur();
            if (event.key === 'Escape') setCount(String(countOf(row)));
          }}
        />
      ) : (
        <span class="team-count">{countOf(row)}</span>
      )}
    </li>
  );
}
