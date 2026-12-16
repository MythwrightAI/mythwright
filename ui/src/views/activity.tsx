// What is running and what has run, a tab each: Processes, every process
// as one table rooted at the factory's conductor (`processes.tsx`), recent
// runs, for the factory as a whole its Log, what it has to say for itself
// and what its conductors did, History, everything's history in one
// place (`histories.tsx`), and Agent requests, every ask of an agent as the
// factory's table of them (`agentrequests.tsx`, card 1461).

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { FleetEvent, Instance, Run } from '../api.ts';
import { nameOf } from '../behaving.ts';
import { coalesce } from '../events.ts';
import { line } from '../log.ts';
import { only } from '../narrowing.ts';
import { shown } from '../narrowed.ts';
import { placing } from './sametab.tsx';
import { peekRow, useRowPeekKeys } from './rowpeek.tsx';
import { ProcessesPanel } from './processes.tsx';
import { Badge, Pills, Prose, useEvents } from '../ui.tsx';
import { unwritten } from '../gave.ts';
import { duration, when } from '../util.ts';
import { actorNamed } from '../actornamed.ts';
import { CONDUCTED, conductedLine, conductorActor } from '../conductors.ts';
import { peopleKnown } from '../peopleknown.ts';
import { me } from '../store.ts';
import { HistoryTab } from './histories.tsx';
import { AgentRequestsTab } from './agentrequests.tsx';
import { Narrow } from './narrow.tsx';
import { Running, WithRunning } from './running.tsx';
import { useKept } from './returned.tsx';
import { reveal, sideways } from './sideways.ts';
import { usePartAsked } from '../pageparts.ts';
import { SlideMark } from './slidemark.tsx';
import { Cardable } from './cardable.tsx';

/** The tabs of the Activity page. */
type ActivityTab = 'processes' | 'runs' | 'log' | 'history' | 'requests';
const TABS: [ActivityTab, string][] = [
  ['processes', 'Processes'],
  ['runs', 'Recent runs'],
  ['log', 'Log'],
  ['history', 'History'],
  ['requests', 'Agent requests'],
];

export function Activity() {
  // Everything, or only what was applied for the projects what was chosen
  // comes to: those of the workspace the side panel is of, or one of them.
  // Until it is known which workspace that is, nothing is read.
  const of = shown.value;
  const projects = only(of);
  const one = projects?.length === 1;
  const [instances, setInstances] = useState<Instance[] | null>(null);
  const [runs, setRuns] = useState<Run[]>([]);
  const [scope, setScope] = useState<'live' | 'all'>('live');
  // Its parts as tabs: Processes, Recent runs, and the factory's own Log, the same whichever projects are shown; kept with the tab.
  const [tab, setTab] = useKept<ActivityTab>('activity.tab', 'processes');
  const tabs = TABS;
  // A tab kept that is no tab of the page now shows its first.
  const showing: ActivityTab = TABS.some(([one]) => one === tab) ? tab : 'processes';
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => reveal(row.current), [showing]);
  // A tab asked for from the side panel (`pageparts.ts`).
  usePartAsked('activity', (part) => TABS.some(([one]) => one === part) && setTab(part as ActivityTab));

  // What was asked for last is what is drawn: an answer for what was shown before, in after it, is not.
  const asked = useRef(0);
  const reload = useMemo(
    () =>
      coalesce(() => {
        if (of.kind === 'waiting') return;
        const mine = ++asked.current;
        const latest = <T,>(set: (read: T) => void) => (read: T) => void (asked.current === mine && set(read));
        // A workspace with no project has nothing applied for it, and is asked nothing: no project named is everything.
        if (projects?.length === 0) return void (setInstances([]), setRuns([]));
        const project = projects ?? undefined;
        void api.instances({ live: scope === 'live', project, limit: 300 }).then(latest(setInstances)).catch(() => {});
        void api.runs({ project, limit: 40 }).then(latest(setRuns)).catch(() => {});
      }, 150),
    [scope, of],
  );
  useEffect(reload, [reload]);
  // A conductor taking a process up, or over, changes what it is under: read again as it is said.
  useEvents(['instance.*', 'process.*', 'run.started', 'run.finished'], reload, [reload], reload);

  // The factory's own log: read once, and again when it says something.
  const [log, setLog] = useState<FleetEvent[]>([]);
  // And what its conductors did and somebody did to a process's labels (`conductors.ts`), as each is said.
  const readLog = useMemo(() => coalesce(() => void api.recentEvents({ topics: ['system.*', ...CONDUCTED].join(','), limit: 30 }).then((answer) => setLog(answer.events)).catch(() => {}), 150), []);
  useEffect(readLog, [readLog]);
  useEvents(['system.*', ...CONDUCTED], readLog, [readLog]);

  const byId = useMemo(() => new Map((instances ?? []).map((one) => [one.id, one])), [instances]);
  // Down and Up take a run peeked at in the drawer to the run after or before it (card 1103).
  const runsBox = useRef<HTMLDivElement>(null);
  useRowPeekKeys('run', () => runsBox.current, (id) => peekRow({ kind: 'run', id }, 'Run'));

  return (
    // While Processes shows, the page is as tall as the window and its card reaches the window's foot (card 1104).
    <div class={showing === 'processes' ? 'activity-page activity-filled' : 'activity-page'}>
      <div class="view-head">
        <h1>Activity</h1>
        {/* What narrows the page, on the title's line at its right; the tabs on a row of their own under it (card 1101). */}
        <span class="grow" />
        <Narrow />
        {/* Running or all: of the processes, and shown with them. */}
        {showing === 'processes' && (
          <Pills
            value={scope}
            options={[
              ['live', 'Running'],
              ['all', 'All'],
            ]}
            onChange={setScope}
          />
        )}
        <div class="view-tabs tabs-ruled super-tabs activity-tabs">
          <div class="view-tabs-list" role="tablist" aria-label="Activity" ref={row} onWheel={sideways}>
            {tabs.map(([one, called]) => (
              <button key={one} type="button" role="tab" class="view-tab activity-tab" data-activity-tab={one} aria-selected={one === showing} onClick={() => setTab(one)}>
                {called}
              </button>
            ))}
            <SlideMark />
          </div>
        </div>
      </div>
      <div class="view-body stack" style="gap:20px">
        {showing === 'processes' && (
          <ProcessesPanel
            instances={instances}
            live={scope === 'live'}
            over={!projects ? 'factory' : one && of.kind === 'projects' && of.project ? 'project' : 'workspace'}
            // Said, so that an empty list is not taken for an empty factory.
            more={projects ? "What was applied for no project of this workspace, and the factory's own log, are under All workspaces." : undefined}
          />
        )}

        {showing === 'runs' && (
        <div class="panel" ref={runsBox}>
          <div class="panel-head">
            <h2>Recent runs</h2>
          </div>
          <Cardable at={640}>
            <table>
              <thead>
                <tr>
                  <th>Started</th>
                  <th>Blueprint</th>
                  <th>Flow</th>
                  <th>Status</th>
                  <th class="num">Took</th>
                  <th>Result</th>
                </tr>
              </thead>
              <tbody>
                {runs.map((run) => (
                  <tr
                    key={run.id}
                    class="clickable"
                    data-run={run.id}
                    title="Open this run in the drawer; with Ctrl, in a tab of its own"
                    {...placing({ kind: 'run', id: run.id })}
                    // Peeked at in the drawer, as a process's Open is (card 1103); Ctrl, or the middle button, a tab of its own.
                    onClick={(event) => peekRow({ kind: 'run', id: run.id }, byId.has(run.instance) ? nameOf(byId.get(run.instance)!.blueprint) : 'Run', event.ctrlKey || event.metaKey)}
                    onAuxClick={(event) => event.button === 1 && peekRow({ kind: 'run', id: run.id }, 'Run', true)}
                  >
                    <td class="muted">{when(run.started)}</td>
                    <td>{byId.has(run.instance) ? nameOf(byId.get(run.instance)!.blueprint) : <Running id={run.instance} plain />}</td>
                    <td>{run.flow === 'main' ? 'main' : run.flow.replace('on.', 'on ')}</td>
                    <td>
                      <Badge status={run.status} />
                    </td>
                    <td class="num">{run.finished ? duration(run.finished - run.started) : ''}</td>
                    <td class="error-text truncate" style="max-width:340px">
                      {unwritten(run, when) ?? run.error}
                    </td>
                  </tr>
                ))}
                {runs.length === 0 && (
                  <tr>
                    <td colSpan={6} class="faint">
                      No runs yet.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </Cardable>
        </div>
        )}

        {/* Of the factory and of no project: the same whichever projects the page is narrowed to, and said so where it is narrowed. */}
        {showing === 'log' && (
          <div class="panel factory-log">
            <div class="panel-head">
              <h2>Log</h2>
              <span class="muted">
                what the factory has to say for itself: when it started and stopped and why, and what its conductors did{of.kind === 'everything' ? '' : '. It is the whole factory’s, whichever workspace is shown'}
              </span>
            </div>
            <table>
              <tbody>
                {log.map((event) => {
                  const conducted = conductedLine(event, (place) => actorNamed(conductorActor(place)) ?? place, whoIs);
                  const said = conducted ?? line(event);
                  return (
                    <tr key={event.seq} data-topic={event.topic}>
                      <td class="muted">{when(event.ts)}</td>
                      <td>
                        <strong>{said.what}</strong>
                      </td>
                      <td>{conducted ? <WithRunning text={said.more} /> : <Prose text={said.more} />}</td>
                    </tr>
                  );
                })}
                {log.length === 0 && (
                  <tr>
                    <td class="faint">Nothing has been said yet.</td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        )}

        {/* Everything's history, of what the page is narrowed to, as everything else here is. */}
        {showing === 'history' && <HistoryTab />}

        {/* Every ask of an agent: the factory's own table, each row read by whoever may read where it was asked and its agent. */}
        {showing === 'requests' && <AgentRequestsTab />}
      </div>
    </div>
  );
}

/** Who did something to a process, by their name where it is known: you, a person, an agent or a conductor. */
function whoIs(actor: string): string {
  if (actor === me.value?.actor) return 'You';
  return actorNamed(actor) ?? peopleKnown.value.find((one) => one.actor === actor)?.name ?? actor.slice(actor.indexOf(':') + 1);
}
