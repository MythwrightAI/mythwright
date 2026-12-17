// The Members page's drawer (card 1460), opened by the gear at its head and by Settings beside Add or invite an agent:
// its Settings tab, whose one section is Team. Each project's team (the table the daemon says is the `team` setting's)
// as a breakdown of its kinds of agent, a line a row: what the row calls them, the model they run on, how many run now
// and how many the row asks for, the count changed in place by whoever may change agents, and the row's name opening it
// in the project's Team table. A row that asks for none is folded under its project's line. The counts were once a row
// of boxes at the head of each project on the Agents tab; the owner, 2026-12-14: "remove this counter. maybe you can
// put in the page's settings drawer".
//
// The rows are read once and again as one is added, changed or taken away, as every place that draws a table's rows
// does (`within.tsx`); how many run is what the page knows of the agents, followed as they come and go.

import { signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Row } from '../table.ts';
import { covers } from '../holds.ts';
import { agents, attempt, collections, drawer, isTeam, me, projects } from '../store.ts';
import { Twist, useEvents } from '../ui.tsx';
import { runningOf, teamCount, teamRole, teamTitle } from '../teamcount.ts';
import { openRow } from './records.tsx';
import { rowsOf } from './within.tsx';
import { DrawerTabs, openPageDrawer, pageOfDrawer } from './pagetop.tsx';
import type { Pane } from './pagetop.tsx';

/** The thing the Members page's drawer is of, and what its gear is called. */
export const MEMBERS_DRAWER = 'members';
export const MEMBERS_GEAR = 'Settings';

type MembersPane = 'settings';
const PANES: Pane<MembersPane>[] = [{ id: 'settings', name: 'Settings' }];
const shownPane = signal<MembersPane>('settings');

/** Whether the Members page's drawer is the one open. */
export const membersDrawerOpen = (): boolean => pageOfDrawer(drawer.value) === MEMBERS_DRAWER;

/** Opens the Members page's drawer at its Settings, its Team section brought into sight; or puts it away where it is open and `toggle` is said. */
export function openMembersDrawer(toggle = false): void {
  if (membersDrawerOpen()) {
    if (toggle) drawer.value = null;
    else document.querySelector('.members-drawer [data-section="team"]')?.scrollIntoView({ block: 'start' });
    return;
  }
  shownPane.value = 'settings';
  openPageDrawer(MEMBERS_DRAWER, { title: 'Members', body: () => <MembersDrawer /> });
}

const CHANGES = ['record.created', 'record.updated', 'record.removed'];

function MembersDrawer() {
  const shown = shownPane.value;
  return (
    <div class="record-tabs topic-drawer members-drawer" data-pane={shown}>
      <DrawerTabs panes={PANES} shown={shown} label={MEMBERS_GEAR} kind="members" of={MEMBERS_DRAWER} onChoose={(pane) => (shownPane.value = pane)} />
      <div role="tabpanel" id={`members-${shown}-${MEMBERS_DRAWER}`} aria-labelledby={`members-pane-${shown}-${MEMBERS_DRAWER}`}>
        <section class="members-team" data-section="team" aria-labelledby="members-team-head">
          <h3 id="members-team-head">Team</h3>
          <p class="faint members-team-said">How many agents of each kind each project's team asks for. A count changed here adds agents or stops them; the row's name opens it in the project's Team table.</p>
          <TeamsListed />
        </section>
      </div>
    </div>
  );
}

/** Each project that has a team the reader may read, in the order the projects are listed. */
function TeamsListed() {
  const teams = projects.value.flatMap((project) => {
    const table = (collections.value[project.id] ?? []).find(isTeam);
    return table ? [{ project: project.id, called: project.name, table: table.name }] : [];
  });
  if (teams.length === 0) return <p class="faint">No project has a team yet: a project's fleet brings one.</p>;
  return (
    <>
      {teams.map((team) => (
        <ProjectTeam key={team.project} {...team} />
      ))}
    </>
  );
}

function ProjectTeam({ project, called, table }: { project: string; called: string; table: string }) {
  const held = rowsOf(project, table);
  useEffect(() => held.read(), [project, table]);
  useEvents(CHANGES, (event) => event.data?.project === project && event.data?.collection === table && held.read(), [project, table]);
  const [zeroOpen, setZeroOpen] = useState(false);
  const rows = held.rows.value ?? [];
  const may = covers(me.value?.principal.scopes ?? [], 'agents:write');
  const asking = rows.filter((row) => teamCount(row) > 0);
  const none = rows.filter((row) => teamCount(row) <= 0);
  const running = (row: Row) => runningOf(agents.value, project, row);
  return (
    <div class="team-of" data-project={project}>
      <div class="team-of-head">
        <strong class="truncate">{called}</strong>
        <span class="faint team-of-count">{asking.reduce((sum, row) => sum + teamCount(row), 0)} asked</span>
      </div>
      {rows.length === 0 && held.rows.value !== null && <p class="faint team-of-none">Its team has no rows.</p>}
      <ul class="team-kinds" aria-label={`The team of ${called}`}>
        {asking.map((row) => (
          <TeamKind key={row.id} project={project} table={table} row={row} running={running(row)} may={may} />
        ))}
      </ul>
      {none.length > 0 && (
        <div class="team-zero">
          <button type="button" class="ghost team-zero-fold" aria-expanded={zeroOpen} onClick={() => setZeroOpen(!zeroOpen)}>
            <Twist open={zeroOpen} />
            {none.length === 1 ? '1 kind at 0' : `${none.length} kinds at 0`}
          </button>
          {zeroOpen && (
            <ul class="team-kinds" aria-label={`The kinds of ${called} at 0`}>
              {none.map((row) => (
                <TeamKind key={row.id} project={project} table={table} row={row} running={running(row)} may={may} />
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}

/** One kind of agent of a team: its row's name, opening it, the model, how many run of how many asked, and the count. */
function TeamKind({ project, table, row, running, may }: { project: string; table: string; row: Row; running: number; may: boolean }) {
  const title = teamTitle(row);
  const asked = teamCount(row);
  const [count, setCount] = useState(String(asked));
  useEffect(() => setCount(String(asked)), [asked]);
  const keep = async () => {
    const wanted = Number(count);
    if (count.trim() === '' || !Number.isInteger(wanted) || wanted < 0 || wanted === asked) {
      setCount(String(asked));
      return;
    }
    if (!(await attempt(() => api.setRecord(row.id, { count: wanted })))) setCount(String(asked));
  };
  const model = String(row.data.model ?? '').trim();
  return (
    <li class="team-kind" data-row={row.id} data-role={teamRole(row)}>
      <button type="button" class="link truncate team-kind-open" title={`Open the ${title} row in the Team table`} onClick={() => openRow(project, table, row)}>
        {title}
      </button>
      <span class="faint truncate team-kind-model" title={model ? `Runs on ${model}` : 'The model its program uses unless told'}>
        {model || 'usual model'}
      </span>
      <span class="team-kind-running" title={`${running} running of ${asked} asked`}>
        {running}/{asked}
      </span>
      <span class="team-kind-bar" aria-hidden="true">
        <span style={{ width: `${asked > 0 ? Math.min(100, (running / asked) * 100) : 0}%` }} />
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
            if (event.key === 'Escape') setCount(String(asked));
          }}
        />
      ) : (
        <span class="team-count">{asked}</span>
      )}
    </li>
  );
}
