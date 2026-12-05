// Activity's Processes: every process of what the page is narrowed to as
// one table, laid out, filtered, sorted, gathered and saved under names by
// the one table view (`laid.tsx`) as a project's pipelines are, its views
// kept in this browser (`listviews.ts`). Its rows are in the tree's order
// (`conductors.ts`, `processrows.ts`), each set in under what it is under
// where the view is neither sorted nor gathered: the factory's conductor
// at the root, the projects' conductors and what was applied for no
// project under it, what each looks after under that, and what each
// started under that. Laid out as a graph, each is linked to what it is
// under. Its first views are Processes, All processes and Pipelines (held
// to the label `pipeline`). A row is called for what it does, and a
// pipeline's says what it does as the project's Pipelines page says it,
// from the same rows (`withPipelines`, `pipelinesread.ts`). A keeper
// (`std/fills`, `std/pipeline`) is out of the way but in All processes,
// unless it failed, which is always seen (`aside`, card 901).
//
// A row opens the process in the page's place, a conductor its page
// (`conductor.tsx`); its Details… button opens its details in the drawer,
// with its note whole, where its labels are changed (`processlabels.tsx`). What is read, and
// when, is Activity's (`activity.tsx`): once, and again as the stream
// says something of a process, never on a timer.

import { useEffect, useMemo } from 'preact/hooks';
import type { Instance } from '../api.ts';
import { actorNamed } from '../actornamed.ts';
import { conductorActor, isConductor } from '../conductors.ts';
import { namesOf } from '../envsheld.ts';
import { KEPT_HERE, listTable, offerOnce } from '../listviews.ts';
import { withPipelines } from '../pipelineprocesses.ts';
import { aside, drawnFields, FIRST_VIEWS, labelsAmong, PROCESSES_AT, PROCESSES_LIST, PROCESSES_VIEW, processFields, processRows, showsKeepers, underRow } from '../processrows.ts';
import { projectName } from '../store.ts';
import { Empty } from '../ui.tsx';
import { showDetails } from './instance.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { usePipelinesRead } from './pipelinesread.ts';
import { listPressed } from './pressed.tsx';
import { placeFrom } from './sametab.tsx';
import { readAbout } from './seen.tsx';

/** What the panel is of, in a word: the factory's, a workspace's or a project's. */
export type Over = 'factory' | 'workspace' | 'project';

const OVER: Record<Over, string> = {
  factory: 'every process of the factory, what it holds and what it started',
  workspace: 'every process of this workspace, what it holds and what it started',
  project: 'every process of this project, what it holds and what it started',
};

/** Opens a process: a conductor its page, anything else in the page's place. */
export function openProcess(one: Instance): void {
  if (isConductor(one)) {
    const actor = conductorActor(one.project);
    return readAbout(actor, actorNamed(actor) ?? actor);
  }
  placeFrom({ kind: 'instance', id: one.id });
}

export function ProcessesPanel({ instances, live, over, more }: { instances: Instance[] | null; live: boolean; over: Over; more?: string }) {
  const all = instances ?? [];
  const labels = labelsAmong(all);
  const fields = useMemo(() => processFields(labels), [labels.join('\n')]);
  const table = useMemo(() => {
    // Views kept here from before it began with Processes are offered it, once.
    const [first = { name: PROCESSES_VIEW, kind: 'table', by: null }, ...also] = FIRST_VIEWS;
    offerOnce(PROCESSES_AT, PROCESSES_LIST, first);
    return listTable(PROCESSES_AT, PROCESSES_LIST, fields, first, also);
  }, [fields]);
  const views = useViews(PROCESSES_AT, table, PROCESSES_LIST, 'table', KEPT_HERE);
  const pipelines = usePipelinesRead(instances);
  const keepers = showsKeepers(views.view.name);
  const listed = useMemo(() => {
    const shown = keepers ? all : aside(all);
    const rows = processRows(shown, { project: projectName, conductor: (actor) => actorNamed(actor) ?? actor, hasEnvironments: (project) => namesOf(project).length > 0 });
    return { ...rows, rows: withPipelines(rows.rows, shown, pipelines) };
  }, [instances, keepers, pipelines]);
  const byId = useMemo(() => new Map(all.map((one) => [one.id, one])), [instances]);
  const drawn = useMemo(() => drawnFields(fields, listed.rows, over === 'project' ? ['project'] : []), [fields, listed, over]);
  // A row's Details…: its details in the drawer, its note whole and its labels changed there.
  useEffect(() => {
    const at = `${PROCESSES_AT}/${PROCESSES_LIST}`;
    listPressed.set(at, async (_, row) => {
      const one = byId.get(row.id);
      if (one) showDetails(one);
    });
    return () => void listPressed.delete(at);
  }, [byId]);
  const none = instances !== null && all.length === 0;
  return (
    <div class="panel processes-panel">
      <div class="view-head processes-head">
        <h2 class="grow">
          Processes <span class="muted processes-said">{OVER[over]}</span>
        </h2>
        {!none && <ViewsHead views={views} rows={instances === null ? null : listed.rows} what="process" />}
      </div>
      {none ? (
        <Empty title={live ? 'Nothing is running' : 'Nothing has been applied yet'}>
          <span>
            Add a project with what it starts with, or ask an agent to set up a fleet.
            {more && ` ${more}`}
          </span>
        </Empty>
      ) : (
        <div class="table-body processes-body">
          <Laid
            views={views}
            // Of one project, every row's is the same, and what no row says anything in is no column until one does.
            fields={drawn}
            rows={listed.rows}
            named={listed.named}
            people={[]}
            what="process"
            byHand={false}
            under={underRow}
            called={() => 'Processes'}
            onOpen={(row) => {
              const one = byId.get(row.id);
              if (one) openProcess(one);
            }}
            onBeside={() => {}}
          />
        </div>
      )}
    </div>
  );
}
