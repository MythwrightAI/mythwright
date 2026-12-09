// A project's Pipelines page: what runs for the project as one table of
// its processes (`pipelineprocesses.ts`, card 858), laid out, filtered,
// sorted, gathered and saved under names by the one table view
// (`laid.tsx`) as any table is, its views kept in this browser
// (`listviews.ts`). Its first views are Pipelines, held to the label
// `pipeline`, and All processes. A pipeline (`pipelinerows.ts`) is said on
// the row of the process that runs it: its name, whether it runs or fills
// a table, its source, the table it fills, whether it is on, when it last
// ran, how often today, what was refused and failed today, and its
// contract's version. Laid out as a graph, its sources, pipelines and
// tables are drawn as things, each source linked to what it feeds and
// each pipeline to what it fills (`rowgraph.tsx`). A pipeline's row, or its
// thing in the graph, opens it in the drawer (`pipelinedrawer.tsx`): its
// steps, Pause or Resume, Edit, Runs and Run; any other process opens as
// Activity's Processes opens it. Its Actions are Sync now, Pause or Resume,
// and a gear that opens its details (`pipelinedetails.tsx`: its settings and
// contract). The table's New makes a pipeline, and switches the ready-made
// Builds, tests and deploys on where they are not, which are then rows like
// any other: no switch stands in the page's head (card 1100,
// `pipelinenew.tsx`). Telemetry is set up in the panel its gear opens, at
// Telemetry (card 1191, `telemetry.tsx`), and its Spans, Metrics and Logs
// are rows here too.
//
// It reads once and again as a run of the project ends or begins (`run.*`,
// read again too where the stream says it fell behind), as a process is
// said to change, and as a row of its triggers or its `fills` changes,
// never on a timer. Which pipeline it was asked to show (its line in the
// side panel, a table's Fed by) is marked in the table and chosen in the
// graph.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { actorNamed } from '../actornamed.ts';
import { api } from '../api.ts';
import type { Instance } from '../api.ts';
import { tableCalled } from '../called.ts';
import { worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { keptInSync, midnight, once, switchFill, syncNow } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { covers } from '../holds.ts';
import { namesOf } from '../envsheld.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { pipelinesOf } from '../pipelines.ts';
import { heldToPipelines, noPipelines, pipelinesAmong, PAGE_VIEWS, pageFields, pageRows } from '../pipelineprocesses.ts';
import { actionOf, calledList, PIPELINES_LIST, pipelineRows, rowIdOf, runningOf } from '../pipelinerows.ts';
import type { Connecting, Tally } from '../pipelinerows.ts';
import { TRIGGERS_TABLE, connectsOf, pipelineAsked, pipelineNames, talliesOf } from '../pipelinesheld.ts';
import { drawnFields, labelsAmong, processRows, underRow } from '../processrows.ts';
import { attempt, collections, me, projectName, projects, toast } from '../store.ts';
import { Empty, useEvents } from '../ui.tsx';
import { showConnect } from './connect.tsx';
import { useFills } from './fills.tsx';
import { PipelinesDetails } from './pipelinetools.tsx';
import { TableWith, useTableTools, ViewsTools } from './tabletools.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { useMeasuring } from './measuring.tsx';
import { openDetails } from './pipelinedetails.tsx';
import { newMenu } from './pipelinenew.tsx';
import type { Ready } from './pipelinenew.tsx';
import { TelemetrySettings, useTelemetry } from './telemetry.tsx';
import { PageActs } from './pagehead.tsx';
import { showDetails } from './instance.tsx';
import { openPipeline, pipelinesNow } from './pipelinedrawer.tsx';
import { openProcess } from './processes.tsx';
import { useKept } from './returned.tsx';
import { whatIs } from './running.tsx';
import { listPressed } from './pressed.tsx';
import { signs } from './signs.tsx';
import { headWord, ThingWas } from './thingwas.tsx';

/** The steps a connect, or a round of a file kept in sync, waits at for whoever asked (`sources::door`'s `WAITS`). */
const WAITING_AT = ['decided', 'allowed', 'guarded'];

/** How many of a project's processes are read. */
const PROCESSES = 300;

const holds = (scope: string) => covers(me.value?.principal.scopes ?? [], scope);

export function PipelinesView({ project, at }: { project: string; at?: string }) {
  const name = projects.value.find((one) => one.id === project)?.name ?? project;
  // The names of what has run here, read as runs begin: what is listed is what has run.
  const [ran, setRan] = useKept<string[]>('pipelines.ran', []);
  // What its triggers name, and its own blueprints: its pipelines whatever they are called.
  const [own, setOwn] = useKept<string[]>('pipelines.own', []);
  // What starts each of those, and whether every row of its triggers is paused, as its triggers' rows say.
  const [starts, setStarts] = useKept<Record<string, string>>('pipelines.starts', {});
  const [paused, setPaused] = useKept<Record<string, boolean | null>>('pipelines.paused', {});
  const [tallies, setTallies] = useKept<Record<string, Tally>>('pipelines.tallies', {});
  const [named, setNamed] = useState(false);
  // Files being connected: a row each until each is a pipeline that filled its table.
  const [connects, setConnects] = useKept<Connecting[]>('pipelines.connects', []);
  const readConnects = useMemo(() => coalesce(() => void connectsOf(project).then(setConnects, () => {}), 120), [project]);
  useEffect(readConnects, [readConnects]);
  useEvents(['project.connect.*'], (event) => event.data?.project === project && readConnects(), [readConnects, project]);
  // A connect, or a round of a file kept in sync, begins to wait for whoever asked: its row and drawer say so.
  useEvents(['step.started'], (event) => WAITING_AT.includes(event.source?.step ?? '') && readConnects(), [readConnects], readConnects);
  const fills = useFills(project);
  // The ready-made ones: what is on, and which of the project's pipelines they are; Telemetry is set up in the panel.
  const measuring = useMeasuring(project);
  const [telemetry, setTelemetry] = useTelemetry(project);
  const ready: Ready = { measuring, telemetry };
  const readyOf = (fill: string): 'measuring' | 'telemetry' | null =>
    measuring?.insights.some((one) => one.name === fill) ? 'measuring' : telemetry?.tables.some((one) => one.pipeline === fill) ? 'telemetry' : null;
  const names = pipelinesOf(ran, own).map((one) => one.name);
  const asking = names.join('\n');
  const readTallies = useMemo(() => coalesce(() => void talliesOf(project, asking ? asking.split('\n') : [], midnight(Date.now())).then(setTallies, () => {}), 120), [project, asking]);
  // Its processes: what runs each pipeline, and everything else that runs here.
  const [instances, setInstances] = useKept<Instance[] | null>('pipelines.processes', null);
  const readProcesses = useMemo(() => coalesce(() => void api.instances({ project, limit: PROCESSES }).then(setInstances, () => {}), 120), [project]);
  useEffect(readProcesses, [readProcesses]);
  useEvents(['instance.*', 'process.*'], (event) => (event.data?.project ?? project) === project && readProcesses(), [readProcesses, project], readProcesses);
  const readNames = useMemo(
    () =>
      coalesce(() => {
        // What has run there, and what its triggers name, which is listed before it has run.
        void pipelineNames(project)
          .then((read) => {
            setRan(read.ran);
            setOwn(read.own);
            setStarts(read.starts);
            setPaused(read.paused);
            setNamed(true);
          })
          .catch(() => setNamed(true));
      }, 120),
    [project],
  );
  useEffect(readNames, [readNames]);
  useEffect(readTallies, [readTallies]);
  const again = () => {
    readConnects();
    readNames();
    readTallies();
    readProcesses();
  };
  // A run of something of another project's is nothing of this page's; one of something not read yet may be.
  const ours = (instance: string | undefined) => {
    const what = instance ? whatIs(instance) : 'gone';
    return what === undefined || (what !== 'gone' && what.project === project);
  };
  useEvents(['run.started', 'run.finished'], (event) => ours(event.source?.instance) && again(), [readTallies, readNames, readConnects, readProcesses, project], again);
  // A row of its triggers added or changed may name a pipeline not listed yet, or pause one.
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === TRIGGERS_TABLE && readNames(), [readNames, project]);

  const tables = collections.value[project] ?? [];
  const called = (table: string) => {
    const found = tables.find((one) => one.name === table);
    return found ? tableCalled(found) : table;
  };
  const running = useMemo(() => runningOf(names, starts, paused), [asking, starts, paused]);
  const zone = worn.value.zone;
  const piped = useMemo(() => pipelineRows(fills ?? [], running, tallies, called, connects, zone), [fills, running, tallies, tables, connects, zone]);
  const all = instances ?? [];
  const listed = useMemo(() => {
    const processes = processRows(all, { project: projectName, conductor: (actor) => actorNamed(actor) ?? actor, hasEnvironments: (one) => namesOf(one).length > 0 });
    const run = Object.fromEntries((fills ?? []).map((fill) => [rowIdOf('fill', fill.name), fill.instance]));
    return pageRows(processes, piped, all, { fills: run });
  }, [instances, piped, fills]);
  const labels = labelsAmong(all);
  const fields = useMemo(() => pageFields(labels), [labels.join('\n')]);
  const drawn = useMemo(() => drawnFields(fields, listed.rows), [fields, listed]);
  const byId = useMemo(() => new Map(all.map((one) => [one.id, one])), [instances]);
  // The process a row is, where it is one: a pipeline's row is known by the pipeline.
  const processAt = (row: { id: string }) => byId.get(listed.processes[row.id] ?? '');
  const applies = holds('blueprints:run');
  // What the drawer draws a pipeline of: what was read last.
  useEffect(() => void (pipelinesNow.value = { project, fills: fills ?? [], running, tallies, called, applies, connects, ready: readyOf }), [project, fills, running, tallies, tables, applies, connects, measuring, telemetry]);
  // A row's Sync now, and its Pause or resume: as the drawer's, for the pipeline the row is; its gear, the pipeline's
  // details; its Details…, the process's.
  useEffect(() => {
    const at = `${project}/${PIPELINES_LIST}`;
    listPressed.set(at, async (field, row, which) => {
      const one = processAt(row);
      if (field.name === 'details') return one ? showDetails(one) : toast(`${String(row.data.title ?? '')} has not run yet: there is no process to say more of.`, true);
      const act = actionOf(which);
      if (act === 'details') return openDetails(project, listed.pipelines[row.id] ?? row.id, String(row.data.title ?? ''));
      return pressedRow(project, fills ?? [], act, String(row.data.title ?? ''), row.id);
    });
    return () => void listPressed.delete(at);
  }, [project, fills, byId, listed]);

  const [first = { name: 'Pipelines', kind: 'table' }, ...also] = PAGE_VIEWS;
  const table = useMemo(() => listTable(project, PIPELINES_LIST, fields, first, also), [project, fields]);
  const views = useViews(project, table, PIPELINES_LIST, 'table', KEPT_HERE);
  // The pipeline somebody asked to see (its line in the side panel, a table's Fed by): marked, and brought into view once
  // listed; where nothing was asked on this page, the one its tab was opened at (a tab the window put back).
  const asked = pipelineAsked.value?.project === project ? pipelineAsked.value : at ? { project, name: at, asked: 0 } : null;
  const wanted = asked === null ? [] : [rowIdOf('fill', asked.name), rowIdOf('runs', asked.name)];
  const current = listed.rows.find((row) => wanted.includes(row.id))?.id ?? null;
  const reading = fills === null || !named || instances === null;
  // Its Pipelines view with none: said so, its views still there to see everything else that runs here.
  // A view held to pipelines, as its filter stands now, is handed them alone: it counts pipelines, not 3 of 9 processes.
  const held = heldToPipelines({ filter: views.filter });
  const shown = held ? pipelinesAmong(listed.rows) : listed.rows;
  const none = !reading && noPipelines({ filter: views.filter }, listed.rows);
  const what = held ? 'pipeline' : 'process';
  const tools = useTableTools();

  // Its settings, in the panel its gear opens beside it (card 883): the view's, and what the page makes, as a table's are;
  // and the project's Telemetry, opened in the list's place (card 1191).
  const panel = () => (
    <ViewsTools
      tools={tools}
      views={views}
      rows={reading ? null : shown}
      what={what}
      list={(view, open) => <PipelinesDetails project={project} view={view} open={open} applies={applies} ready={ready} />}
      parts={{ telemetry: () => <TelemetrySettings project={project} said={telemetry} onSaid={setTelemetry} /> }}
    />
  );
  return (
    <TableWith tools={tools} panel={panel}>
    <div class="pipelines-page split">
      <div class="view-head">
        <h1 class="grow truncate pipelines-title">
          <span class="glyph pipelines-mark" aria-hidden="true">
            {signs.pipeline(16)}
          </span>
          {name} {headWord(project, 'pipelines', 'pipelines')}
          <ThingWas project={project} thing="pipelines" />
        </h1>
        {/* The link, the pin and the gear, which opens its settings beside it: a new pipeline, Smart connect, how it is laid out and Telemetry. */}
        <PageActs tab={{ kind: 'pipelines', project }} last own tool={tools.tool} />
        {/* New: a pipeline, Smart connect, and the ready-made ones where they are not on (card 1100). */}
        <ViewsHead views={views} rows={reading ? null : shown} what={what} onTool={(at) => tools.show(at, true)} onNew={applies ? (from) => newMenu(from, project, ready) : undefined} />
      </div>
      {none ? (
        <div class="view-body">
          <Empty title="No pipelines yet">
            <p class="muted">
              A pipeline runs something (a blueprint of the project's own, started as a row of its triggers says) or fills a table (from what a script or a pipeline says happened, as its contract says). Each run has a page of its own.
            </p>
          </Empty>
        </div>
      ) : (
        <div class="table-body">
          <Laid
            views={views}
            fields={drawn}
            rows={shown}
            named={listed.named}
            people={[]}
            what={what}
            byHand={false}
            current={current}
            under={underRow}
            called={calledList}
            // A file being connected opens where it is followed and approved; a pipeline, in its own drawer; any other process as Activity opens it.
            onOpen={(row) => {
              const pipeline = listed.pipelines[row.id];
              const one = processAt(row);
              if (pipeline?.startsWith('connect:')) return showConnect(pipeline.slice('connect:'.length));
              if (pipeline) return openPipeline(project, pipeline, String(row.data.title ?? pipeline));
              if (one) openProcess(one);
            }}
          />
        </div>
      )}
    </div>
    </TableWith>
  );
}

/** What a row's button does: Sync now for a file kept in sync, Pause or resume for one that fills; else why not, in a toast. */
async function pressedRow(project: string, fills: readonly Fill[], button: 'sync' | 'switch', title: string, id: string): Promise<void> {
  const fill = fills.find((one) => rowIdOf('fill', one.name) === id);
  if (button === 'sync') {
    if (!fill || !keptInSync(fill)) return toast(`${title} is not kept in sync with a file: there is nothing to sync now.`, true);
    if (await attempt(() => syncNow(project, fill.name))) toast(`A round of ${fill.name} began: what it wrote is under Runs once it ends.`);
    return;
  }
  if (!fill || once(fill)) return toast(`${title} is not paused or resumed here: ${fill ? 'it was connected once' : 'its triggers say when it runs'}.`, true);
  if (await attempt(() => switchFill(project, fill.name, !fill.on))) toast(`${fill.name} is ${fill.on ? 'paused' : 'on'}.`);
}
