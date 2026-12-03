// A project's Pipelines page: its pipelines of both kinds as one table
// (`pipelinerows.ts`), laid out, filtered, sorted, gathered and saved under
// names by the one table view (`laid.tsx`) as any table is, its views kept
// in this browser (`listviews.ts`). A row a pipeline: its name, whether it
// runs or fills a table, its source, the table it fills, whether it is on,
// when it last ran, how often today, what was refused and failed today,
// and its contract's version. Laid out as a graph, its sources, pipelines
// and tables are drawn as things, each source linked to what it feeds and
// each pipeline to what it fills (`rowgraph.tsx`). A row, or its thing in
// the graph, opens the pipeline in the drawer (`pipelinedrawer.tsx`):
// its steps, Pause or Resume, Edit, Runs and Run. Under the table, folded,
// everything else that has run for the project with its latest runs, so
// that the fleet's rounds and a deploy are seen as pipeline runs too.
//
// It reads once and again as a run of the project ends or begins (`run.*`,
// read again too where the stream says it fell behind) and as a row of its
// triggers or its `fills` changes, never on a timer. Which pipeline it was
// asked to show (its line in the side panel, a table's Fed by) is marked
// in the table and chosen in the graph.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { tableCalled } from '../called.ts';
import { worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { keptInSync, midnight, once, switchFill, syncNow } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { covers } from '../holds.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { othersOf, pipelinesOf } from '../pipelines.ts';
import { calledList, PIPELINE_FIELDS, PIPELINES_LIST, pipelineRows, rowIdOf, runningOf } from '../pipelinerows.ts';
import type { Connecting, Tally } from '../pipelinerows.ts';
import { TRIGGERS_TABLE, connectsOf, marksOf, pipelineAsked, pipelineNames, talliesOf } from '../pipelinesheld.ts';
import type { Marks } from '../pipelinesheld.ts';
import { attempt, collections, me, projects, toast } from '../store.ts';
import { Empty, Twist, useEvents } from '../ui.tsx';
import { showConnect, smartConnect } from './connect.tsx';
import { editContract, useFills } from './fills.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { PageActs } from './pagehead.tsx';
import { openPipeline, pipelinesNow, Strip } from './pipelinedrawer.tsx';
import { useKept } from './returned.tsx';
import { whatIs } from './running.tsx';
import { listPressed } from './pressed.tsx';
import { signs } from './signs.tsx';
import { headWord, ThingWas } from './thingwas.tsx';

/** The steps a connect, or a round of a file kept in sync, waits at for whoever asked (`sources::door`'s `WAITS`). */
const WAITING_AT = ['decided', 'allowed', 'guarded'];

/** How many of what else runs for a project are read, when that is unfolded. */
const OTHERS = 40;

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
  const names = pipelinesOf(ran, own).map((one) => one.name);
  const others = othersOf(ran, own);
  const [elsewise, setElsewise] = useKept<Marks>('pipelines.others', {});
  const [othersOpen, setOthersOpen] = useKept('pipelines.othersOpen', false);
  const asking = names.join('\n');
  const readTallies = useMemo(() => coalesce(() => void talliesOf(project, asking ? asking.split('\n') : [], midnight(Date.now())).then(setTallies, () => {}), 120), [project, asking]);
  const readOthers = useMemo(() => coalesce(() => void marksOf(project, others.slice(0, OTHERS)).then(setElsewise), 120), [project, others.join('\n')]);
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
  useEffect(() => {
    if (othersOpen) readOthers();
  }, [othersOpen, readOthers]);
  const again = () => {
    readConnects();
    readNames();
    readTallies();
    if (othersOpen) readOthers();
  };
  // A run of something of another project's is nothing of this page's; one of something not read yet may be.
  const ours = (instance: string | undefined) => {
    const what = instance ? whatIs(instance) : 'gone';
    return what === undefined || (what !== 'gone' && what.project === project);
  };
  useEvents(['run.started', 'run.finished'], (event) => ours(event.source?.instance) && again(), [readTallies, readNames, readConnects, readOthers, othersOpen, project], again);
  // A row of its triggers added or changed may name a pipeline not listed yet, or pause one.
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === TRIGGERS_TABLE && readNames(), [readNames, project]);

  const tables = collections.value[project] ?? [];
  const called = (table: string) => {
    const found = tables.find((one) => one.name === table);
    return found ? tableCalled(found) : table;
  };
  const running = useMemo(() => runningOf(names, starts, paused), [asking, starts, paused]);
  const zone = worn.value.zone;
  const listed = useMemo(() => pipelineRows(fills ?? [], running, tallies, called, connects, zone), [fills, running, tallies, tables, connects, zone]);
  const applies = holds('blueprints:run');
  // What the drawer draws a pipeline of: what was read last.
  useEffect(() => void (pipelinesNow.value = { project, fills: fills ?? [], running, tallies, called, applies, connects }), [project, fills, running, tallies, tables, applies, connects]);
  // A row's Sync now, and its Pause or resume: as the drawer's, for the pipeline the row is.
  useEffect(() => {
    const at = `${project}/${PIPELINES_LIST}`;
    listPressed.set(at, (field, row) => pressedRow(project, fills ?? [], field.name, String(row.data.title ?? ''), row.id));
    return () => void listPressed.delete(at);
  }, [project, fills]);

  const table = useMemo(() => listTable(project, PIPELINES_LIST, PIPELINE_FIELDS, { name: 'All pipelines', kind: 'table' }), [project]);
  const views = useViews(project, table, PIPELINES_LIST, 'table', KEPT_HERE);
  // The pipeline somebody asked to see (its line in the side panel, a table's Fed by): marked, and brought into view once
  // listed; where nothing was asked on this page, the one its tab was opened at (a tab the window put back).
  const asked = pipelineAsked.value?.project === project ? pipelineAsked.value : at ? { project, name: at, asked: 0 } : null;
  const current = asked === null ? null : (listed.rows.find((row) => row.id === rowIdOf('fill', asked.name) || row.id === rowIdOf('runs', asked.name))?.id ?? null);
  const reading = fills === null || !named;
  const none = !reading && listed.rows.length === 0;

  return (
    <div class="pipelines-page split">
      <div class="view-head">
        <h1 class="grow truncate pipelines-title">
          <span class="glyph pipelines-mark" aria-hidden="true">
            {signs.pipeline(16)}
          </span>
          {name} {headWord(project, 'pipelines', 'pipelines')}
          <ThingWas project={project} thing="pipelines" />
        </h1>
        {applies && (
          <button type="button" class="ghost" onClick={() => editContract(project, null)}>
            New pipeline that fills a table
          </button>
        )}
        {applies && (
          <button type="button" class="ghost" onClick={() => smartConnect(project)}>
            Smart connect…
          </button>
        )}
        <PageActs tab={{ kind: 'pipelines', project }} last />
        {!none && <ViewsHead views={views} rows={reading ? null : listed.rows} what="pipeline" />}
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
            fields={PIPELINE_FIELDS}
            rows={listed.rows}
            named={listed.named}
            people={[]}
            what="pipeline"
            byHand={false}
            current={current}
            called={calledList}
            // A file being connected opens where it is followed and approved; a pipeline, in its own drawer.
            onOpen={(row) => (row.id.startsWith('connect:') ? showConnect(row.id.slice('connect:'.length)) : openPipeline(project, row.id, String(row.data.title ?? row.id)))}
          />
        </div>
      )}
      {others.length > 0 && (
        <div class="panel pipelines-others">
          <button type="button" class="pipelines-fold" aria-expanded={othersOpen} onClick={() => setOthersOpen(!othersOpen)}>
            <Twist open={othersOpen} /> Everything else that runs here <span class="faint">({others.length})</span>
          </button>
          {othersOpen && (
            <ul class="pipelines-list">
              {others.slice(0, OTHERS).map((other) => (
                <li key={other} class="pipeline-row" data-blueprint={other}>
                  <div class="pipeline-what">
                    <span class="pipeline-name">{other}</span>
                  </div>
                  <Strip marks={elsewise[other]} />
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}

/** What a row's button does: Sync now for a file kept in sync, Pause or resume for one that fills; else why not, in a toast. */
async function pressedRow(project: string, fills: readonly Fill[], button: string, title: string, id: string): Promise<void> {
  const fill = fills.find((one) => rowIdOf('fill', one.name) === id);
  if (button === 'sync') {
    if (!fill || !keptInSync(fill)) return toast(`${title} is not kept in sync with a file: there is nothing to sync now.`, true);
    if (await attempt(() => syncNow(project, fill.name))) toast(`A round of ${fill.name} began: what it wrote is under Runs once it ends.`);
    return;
  }
  if (!fill || once(fill)) return toast(`${title} is not paused or resumed here: ${fill ? 'it was connected once' : 'its triggers say when it runs'}.`, true);
  if (await attempt(() => switchFill(project, fill.name, !fill.on))) toast(`${fill.name} is ${fill.on ? 'paused' : 'on'}.`);
}
