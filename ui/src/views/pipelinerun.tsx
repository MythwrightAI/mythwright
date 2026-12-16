// One run of any blueprint as a pipeline run, a page of its own with an
// address (`#/run/<id>`): what ran and how it stands, the rows it wrote,
// its process's steps laid out as a row of boxes lit by the run (card 904,
// `processpage.tsx`), its summary, and under it its steps as one table
// (`steprows.ts`) with one row of views, as any table's (card 975): first
// Graph, which draws them as a graph beside their list (card 930,
// `rungraph.tsx`), then All steps, laid out as a table: how each stands,
// the action it did, when it began, how long it took and what it made
// (`made.ts`). Others are made with + and laid out by the Layout menu, a
// graph among them. A row opens, where there is more to
// it than its line, into what it received (`received.ts`), why it failed,
// the whole of what it gave, what it wrote to its log (`stepout.tsx`) and, for a call, the called blueprint's
// own steps, in a table of their own.
//
// It reads once and follows what the daemon says of the run (`run.*` and
// `step.*`, read again where the stream says it fell behind: those are
// passed on and not kept) and the lines its steps write (`log.line`).
// What it read is kept by its tab (`useKept`), so that a tab shown again
// is as it was.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { hrefOf, linkTo } from '../address.ts';
import { api, ApiError } from '../api.ts';
import type { Graph, Instance, Run, Step } from '../api.ts';
import { coalesce } from '../events.ts';
import { keptFrom, letGo, unwritten } from '../gave.ts';
import { namesOf } from '../envsheld.ts';
import { KEPT_HERE, listTable, offerOnce } from '../listviews.ts';
import { rowsWritten } from '../made.ts';
import type { MadeRow } from '../made.ts';
import { underSaid } from '../projectenvs.ts';
import { tell } from '../running.ts';
import { appliedBy, graphOf, runIs, runsOf } from '../runread.ts';
import { childAt, childOf, childRun, failedAt, stagesOf } from '../staged.ts';
import { CALLED_LIST, FIRST_VIEW, GRAPH_VIEW, nextStuck, noStepsSaid, opensInto, STEP_FIELDS, stepFields, stepLines, stepRows, STEPS_AT, STEPS_LIST, underStep } from '../steprows.ts';
import type { StepLine } from '../steprows.ts';
import type { Row } from '../table.ts';
import { Badge, Empty, useEvents } from '../ui.tsx';
import { classes, duration, when } from '../util.ts';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { copy } from './pagehead.tsx';
import { openRow, showRow } from './records.tsx';
import { useKept } from './returned.tsx';
import { Running, WithRunning } from './running.tsx';
import { StepInside, receivedToShow } from './stepout.tsx';
import { RunBoxes } from './processpage.tsx';
import { RunGraph } from './rungraph.tsx';
import { litSaid } from '../laidout.ts';
import { trackOf } from '../steprows.ts';
import type { Edge } from '../rungraph.ts';
import { receivedOf } from '../received.ts';
import { drawer, openTab } from '../store.ts';
import { signs } from './signs.tsx';
// What a run waits for a person to let it go on with, drawn under its head: Approve and Decline, by the run.
import { RunApproval as RunAsks } from './gopart.tsx';

/** How deep a call is opened into its child's steps, and its child's, in place: past it the child is a link. */
const DEEPEST = 5;

/** The run's first step, by its key: the one handed what set the run off. */
const firstOf = (run: Run): string | null => run.steps?.reduce<Step | null>((first, one) => (!first || one.started < first.started ? one : first), null)?.step ?? null;

/** What each step needs, where the graph of what it runs says so; nothing for a behaviour, which says none. */
const needsOf = (graph: Graph | null): Edge[] => (graph?.edges ?? []).filter((one) => one.kind === 'needs').map(({ from, to }) => ({ from, to }));

/** What a step is, over what it received and gave in the drawer (card 930): how it stands, its action, how long it took, its desired state and whether it was reached. */
function StepAbout({ step, now }: { step: Step; now: number }) {
  const track = trackOf(step, now);
  return (
    <dl class="step-about">
      <dt>Status</dt>
      <dd data-said="status">{litSaid(step.status)}</dd>
      {step.decided?.do && (
        <>
          <dt>Action</dt>
          <dd>
            <code>{step.decided.do}</code>
          </dd>
        </>
      )}
      <dt>Took</dt>
      <dd>{step.finished ? duration(step.finished - step.started) : `${duration(now - step.started)}, under way`}</dd>
      {step.track?.desired && (
        <>
          <dt>Desired</dt>
          <dd data-said="desired">{step.track.desired}</dd>
        </>
      )}
      {track && (
        <>
          <dt>Reached</dt>
          <dd data-said="track">{track}</dd>
        </>
      )}
    </dl>
  );
}

/** What the page read of its run: the run, what it is a run of, and the graph of the very text it ran. */
interface Read {
  run: Run;
  instance: Instance;
  graph: Graph | null;
  /** Who applied what it is a run of, as its versions say. */
  by: string | null;
}

async function readRun(id: string): Promise<Read> {
  const run = await api.run(id);
  const detail = await api.instance(run.instance);
  tell(detail.instance.id, { blueprint: detail.instance.blueprint, key: detail.instance.key, project: detail.instance.project, name: detail.instance.process_name || undefined });
  runIs(id, detail.instance.blueprint);
  const graph = graphOf(run, detail);
  // The version it was running as this run began: who applied that.
  const by = await appliedBy(run.instance, run.started);
  return { run, instance: detail.instance, graph, by };
}

/** Opens a row a step wrote over the page, in the drawer, as a row of its table is opened; in its table's tab, asked to be apart or where it cannot be read. */
function openMade(row: MadeRow, apart = false): void {
  if (apart) return showRow(row.project, row.collection, row.id);
  void api.record(row.id).then(
    (read) => (read.id === row.id ? openRow(row.project, row.collection, read) : showRow(row.project, row.collection, row.id)),
    () => showRow(row.project, row.collection, row.id),
  );
}

/** A row a step wrote, named, and opened on a press. */
function MadeLink({ row, words }: { row: MadeRow; words: string }) {
  return (
    <button
      type="button"
      class="ghost link made-row"
      data-row={row.id}
      title={`Open ${row.id}, a row of ${row.collection}`}
      onClick={(event) => {
        event.stopPropagation();
        openMade(row, event.ctrlKey || event.metaKey);
      }}
      onAuxClick={(event) => event.button === 1 && openMade(row, true)}
    >
      {words}
      <span aria-hidden="true"> ›</span>
    </button>
  );
}

export function PipelineRun({ id }: { id: string }) {
  const [kept, setRead] = useKept<Read | null>('pipelinerun.read', null);
  const read = kept?.run.id === id ? kept : null;
  const [missing, setMissing] = useState('');
  const reload = useMemo(
    () =>
      coalesce(
        () =>
          void readRun(id)
            .then((one) => {
              setMissing('');
              setRead(one);
            })
            .catch((err) => setMissing(err instanceof ApiError && err.status === 404 ? `There is no run ${id}, or it is not yours to read.` : err instanceof Error ? err.message : String(err))),
        80,
      ),
    [id],
  );
  useEffect(reload, [reload]);
  useEvents(['run.*', 'step.*'], (event) => event.source?.run === id && reload(), [id], reload);

  if (missing && !read) return <Empty title="This run cannot be shown">{missing}</Empty>;
  if (!read) return <div class="empty">Reading the run</div>;
  const { run, instance, graph, by } = read;
  const now = Date.now();
  const under = underSaid(instance.environment, namesOf(instance.project).length > 0);
  const handed = (name: string) => (typeof instance.params?.[name] === 'string' ? (instance.params[name] as string) : null);
  const [branch, commit] = [handed('branch'), handed('commit')];
  const began = run.event && typeof run.event === 'object' && 'topic' in run.event ? String((run.event as { topic: unknown }).topic) : null;
  const link = linkTo({ kind: 'run', id });
  // A step opened in the drawer: what it is, what it received and gave, what it printed, and the run it called.
  const openStep = (key: string) => {
    const line = stepLines(run, graph, now).find((one) => one.step?.step === key);
    if (!line?.step) return;
    const step = line.step;
    const logged = !keptFrom(run) && !letGo(run) && step.logged === true;
    drawer.value = {
      title: `${line.key} · ${instance.blueprint}`,
      body: () => (
        <>
          <StepAbout step={step} now={Date.now()} />
          <StepInside
            run={run.id}
            step={step}
            made={line.made}
            logged={logged}
            received={receivedOf(step, run, firstOf(run) === step.step)}
            more={line.calls ? <ChildSteps parent={run.instance} child={childOf(step)} since={step.started} depth={1} now={Date.now()} /> : undefined}
          />
        </>
      ),
    };
  };
  // The rows its steps wrote, named under its facts: what a round of a pipeline that fills a table came to.
  const wrote = rowsWritten(stepLines(run, graph, now).map((line) => line.made));
  return (
    <div class="pipeline-run">
      <div class="view-head">
        <h1 class="grow truncate">{instance.blueprint}</h1>
        {link && (
          <button type="button" class="ghost icon" aria-label="Copy link" title="Copy an address that opens this run" onClick={() => void copy(link, 'Copied. It opens this run for whoever is signed in to this factory here.')}>
            {signs.link()}
          </button>
        )}
      </div>
      <div class="view-body stack pipeline-body">
        <div class="pipeline-facts" data-status={run.status}>
          <Badge status={run.status} />
          <span>
            {run.flow === 'main' ? 'its steps' : `on ${run.flow.replace('on.', '')}`}, began {when(run.started)}
            {run.finished ? `, took ${duration(run.finished - run.started)}` : ', under way'}
          </span>
          <span class="faint">
            {began ? `set off by ${began}` : instance.parent ? 'started by ' : by ? `applied by ${by}` : 'applied'}
            {!began && instance.parent && <Running id={instance.parent} />}
          </span>
          {under && <span class="faint">{under}</span>}
          {branch && (
            <span class="faint">
              branch <code>{branch}</code>
            </span>
          )}
          {commit && (
            <span class="faint">
              commit <code>{commit.slice(0, 12)}</code>
            </span>
          )}
          <span class="faint">
            <Running id={instance.id} />
          </span>
        </div>
        {wrote.length > 0 && (
          <p class="run-wrote">
            <span class="faint">{wrote.length === 1 ? 'It wrote' : `It wrote ${wrote.length} rows:`}</span>
            {wrote.map((row) => (
              <MadeLink key={row.id} row={row} words={`row ${row.id}`} />
            ))}
          </p>
        )}
        {run.error && (
          <pre class="code-box error-text pipeline-error">
            <WithRunning text={run.error} />
          </pre>
        )}
        {unwritten(run, when) && <p class="error-text run-unwritten">{unwritten(run, when)}</p>}
        <RunAsks run={run.id} />
        {keptFrom(run) && <p class="faint">{keptFrom(run)}</p>}
        {letGo(run) && <p class="faint">{letGo(run)}</p>}
        {/* Its path in one line, its summary, over its steps with their one row of views (card 975). */}
        <RunBoxes instance={instance.id} run={run} onStep={openStep} />
        <StepsTable run={run} graph={graph} instance={instance} now={now} depth={0} onStep={openStep} />
      </div>
    </div>
  );
}

/** What a row of the table is drawn from, by its id. */
type Lines = ReadonlyMap<string, StepLine>;

/**
 * A run's steps as one table, laid out, filtered, sorted and saved under names as any list is (`listviews.ts`): its
 * views head over it where it is the page's own, none where it is a call's, opened in its row. The step whose failure
 * is the run's is marked, and brought into view as the run is read: a run that failed is opened to read why.
 */
function StepsTable({ run, graph, instance, now, depth, onStep }: { run: Run; graph: Graph | null; instance: Instance; now: number; depth: number; onStep?: (step: string) => void }) {
  const lines = useMemo(() => stepLines(run, graph, now), [run, graph]);
  const byId: Lines = useMemo(() => new Map(lines.map((line) => [line.id, line])), [lines]);
  // A step said on track becomes stuck at a moment no event says: the page draws itself again then, and on no other
  // timer (card 904; a row of *Being told, not looking* in docs/architecture.md).
  const [tick, setTick] = useState(0);
  useEffect(() => {
    const at = nextStuck(run.steps ?? [], Date.now());
    if (at === null) return;
    const timer = setTimeout(() => setTick((was) => was + 1), at - Date.now() + 1);
    return () => clearTimeout(timer);
  }, [run, tick]);
  const rows = useMemo(() => stepRows(lines, graph, run.flow, Math.max(now, Date.now())), [lines, tick]);
  const fields = useMemo(() => stepFields(rows), [rows]);
  // A run's own steps begin at Graph, offered once too where this browser kept views of them from before it was one; a
  // call's, opened in its row, are a table of their own, with no row of views.
  const top = depth === 0;
  const list = top ? STEPS_LIST : CALLED_LIST;
  const table = useMemo(() => {
    if (top) offerOnce(STEPS_AT, STEPS_LIST, { ...GRAPH_VIEW, by: null });
    return top ? listTable(STEPS_AT, STEPS_LIST, STEP_FIELDS, GRAPH_VIEW, [{ ...FIRST_VIEW, by: null }]) : listTable(STEPS_AT, CALLED_LIST, STEP_FIELDS, FIRST_VIEW);
  }, [top]);
  const views = useViews(STEPS_AT, table, list, 'table', KEPT_HERE);
  // The steps heard writing to their logs since the run was read: a step under way is opened into its log once it writes.
  const [heard, setHeard] = useState<ReadonlySet<string>>(new Set());
  useEvents('log.line', (event) => event.source?.run === run.id && typeof event.source.step === 'string' && !heard.has(event.source.step) && setHeard(new Set([...heard, event.source.step])), [run.id, heard]);
  const logged = (step: Step | null) => !!step && (step.logged === true || heard.has(step.step));
  const failed = depth === 0 ? failedAt(run, stagesOf(run, graph, now)) : null;
  const kept = keptFrom(run) !== null || letGo(run) !== null;
  // The step whose failure is the run's, marked, brought into view and open as the run is first read: a run that failed is opened to read why.
  const failedRow = failed ? `${run.id}/${failed}` : null;
  // What each step received, and for the run's first step what set the run off (card 904).
  const received = (step: Step) => receivedOf(step, run, firstOf(run) === step.step);
  const inside = (line: StepLine) =>
    line.step && (
      <StepInside
        run={run.id}
        step={line.step}
        made={line.made}
        logged={!kept && logged(line.step)}
        received={received(line.step)}
        more={line.calls ? <ChildSteps parent={run.instance} child={childOf(line.step)} since={line.step.started} depth={depth + 1} now={now} /> : undefined}
      />
    );
  if (lines.length === 0) return <p class="faint pipeline-none">{noStepsSaid(run)}</p>;
  const lineOf = (row: Row) => byId.get(row.id);
  return (
    <div class={classes('run-steps', depth > 0 && 'inner')} data-run={run.id}>
      {depth === 0 && (
        <div class="view-head run-steps-head">
          <h2 class="grow">Steps</h2>
          <ViewsHead views={views} rows={rows} what="step" drawnHere={['graph']} />
        </div>
      )}
      <div class="table-body run-steps-body">
        <Laid
          views={views}
          // Laid out as a graph, the steps the view shows are drawn as card 930 draws a run's: all of them, where it
          // leaves none out.
          own={
            onStep && {
              graph: (shown) => <RunGraph run={run} instance={instance.id} needs={needsOf(graph)} now={now} onOpen={onStep} only={shown.length === rows.length ? null : new Set(shown.map((row) => lineOf(row)?.key ?? row.id))} />,
            }
          }
          fields={fields}
          rows={rows}
          people={[]}
          what="step"
          byHand={false}
          under={underStep}
          current={failedRow}
          openFirst={failedRow && byId.get(failedRow) && opensInto(byId.get(failedRow)!, !kept && logged(byId.get(failedRow)!.step)) ? [failedRow] : []}
          within={(row) => {
            const line = lineOf(row);
            return line ? inside(line) : null;
          }}
          opens={(row) => {
            const line = lineOf(row);
            return !!line && (opensInto(line, !kept && logged(line.step)) || (!!line.step && receivedToShow(received(line.step))));
          }}
          turnSaid="What it gave whole, what it wrote to its log, and a call's own steps"
          openedAs={run.id}
          drawnBy={{
            // A step is said by what it says it is for, where its text says, with its key beside it: nothing is renamed (`runsaid.ts`).
            title: (row) => {
              const line = lineOf(row);
              if (!line?.says) return <>{row.data.title as string}</>;
              return (
                <>
                  <span class="step-says">{line.says}</span> <code class="step-key">{line.key}</code>
                </>
              );
            },
            made: (row) => {
              const made = lineOf(row)?.made;
              if (!made?.words) return null;
              return made.row ? <MadeLink row={made.row} words={made.words} /> : <span class={classes('made-words', made.failed && 'error-text')}>{made.words}</span>;
            },
            took: (row) => {
              const took = row.data.took;
              if (typeof took !== 'number') return null;
              return (
                <span class="cell-length">
                  {duration(took)}
                  {row.data.status === 'running' && <span class="faint"> so far</span>}
                </span>
              );
            },
          }}
          onOpen={(row) => {
            const line = lineOf(row);
            if (!line?.step) return;
            drawer.value = { title: `${line.key} · ${instance.blueprint}`, body: () => inside(line) };
          }}
        />
      </div>
    </div>
  );
}

/** What a call started, opened in its row: the child's own steps' run that began as the call did, its steps a table as any run's are. */
function ChildSteps({ parent, child, since, depth, now }: { parent: string; child: string | null; since: number; depth: number; now: number }) {
  // Kept by the tab, by the run it was started from and when: shown again at once when the tab is, and read again behind.
  const [found, setFound] = useKept<{ run: Run; graph: Graph | null; instance: Instance } | null>(`pipelinerun.child:${parent}/${since}`, null);
  const [which, setWhich] = useKept<string | null>(`pipelinerun.which:${parent}/${since}`, child);
  const read = useMemo(
    () =>
      coalesce(async () => {
        try {
          // Where the step has not said yet which child it started, the first made under its parent once it began.
          const id = child ?? childAt((await api.instance(parent)).children, since);
          setWhich(id);
          if (!id) return;
          const one = childRun(await runsOf(id), since);
          if (!one) return;
          const [run, detail] = await Promise.all([api.run(one.id), api.instance(id)]);
          setFound({ run, graph: graphOf(run, detail), instance: detail.instance });
        } catch {
          /* the child went away, or is not this reader's: the line over its steps says which it was */
        }
      }, 80),
    [parent, child, since],
  );
  useEffect(read, [read]);
  useEvents(['run.*', 'step.*'], (event) => (event.source?.instance === which || (found && event.source?.run === found.run.id)) && read(), [which, found?.run.id], read);
  if (!which) return <p class="faint child-none">It has not started anything yet.</p>;
  return (
    <div class="child-run" data-child={which}>
      <p class="child-head faint">
        {found ? (
          <a class="run-page-link" href={hrefOf({ kind: 'run', id: found.run.id })}>
            {found.instance.blueprint}
          </a>
        ) : null}{' '}
        <Running id={which} />
      </p>
      {found && depth <= DEEPEST ? <StepsTable run={found.run} graph={found.graph} instance={found.instance} now={now} depth={depth} /> : !found ? <p class="faint">Its steps have not begun.</p> : null}
    </div>
  );
}

/**
 * Opens the page of what something running last ran: its own steps' latest
 * run, else its latest of any; its own page where it never ran. This is
 * what opening a run means where only what runs is named (a told line's
 * "What it is about", the fleet's drawer).
 */
export async function showLatestRun(instance: string): Promise<void> {
  const runs = await runsOf(instance).catch(() => []);
  const latest = childRun(runs, null) ?? runs[0] ?? null;
  openTab(latest ? { kind: 'run', id: latest.id } : { kind: 'instance', id: instance });
}
