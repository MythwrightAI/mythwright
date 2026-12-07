// A process's page as tabs of tables (card 904): its Runs first, a row
// each, opening the run; its Steps laid out, as its blueprint lays them out
// or as they were learned from its runs, each with how often it ended,
// failed and was not run; what it hears (Triggers); what it was given and
// what it takes (Settings); and each definition it was given (Versions).
// And the row of its steps over a run, each lit by how the run's step
// stands (`laidout.ts`).
//
// Each reads once and again as the daemon says a run of the process began
// or ended, and on no timer.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { Instance, Run } from '../api.ts';
import { saidOf } from '../behaving.ts';
import type { Meta } from '../behaving.ts';
import { coalesce } from '../events.ts';
import { boxesOf, litSaid } from '../laidout.ts';
import type { LaidOut } from '../laidout.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { usePeople } from '../peopleknown.ts';
import { LAID_FIELDS, LAID_LIST, LAID_VIEW, LISTS_AT, PROCESS_TABS, RUN_FIELDS, RUNS_LIST, RUNS_VIEW, TAB_SAID, laidRows, runRows } from '../processpage.ts';
import type { ProcessTab } from '../processpage.ts';
import { processSteps, processVersions } from '../runread.ts';
import type { Version } from '../runread.ts';
import { Empty, Field, useEvents } from '../ui.tsx';
import { classes, duration, show, when } from '../util.ts';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { useKept } from './returned.tsx';
import { WithRunning } from './running.tsx';
import { placeFrom } from './sametab.tsx';
import { useFills } from './fills.tsx';
import type { Fill } from '../fills.ts';
import { sideways } from './sideways.ts';
import { SlideMark } from './slidemark.tsx';
import { Cardable } from './cardable.tsx';

/** A process's steps laid out, read once and again as a run of it ends. */
export function useLaidOut(instance: string): LaidOut | null {
  const [laid, setLaid] = useKept<{ of: string; laid: LaidOut } | null>(`process.laid:${instance}`, null);
  const read = useMemo(() => coalesce(() => void processSteps(instance).then((one) => setLaid({ of: instance, laid: one }), () => {}), 120), [instance]);
  useEffect(read, [read]);
  useEvents('run.finished', (event) => event.source?.instance === instance && read(), [instance], read);
  return laid?.of === instance ? laid.laid : null;
}

/** The row of a process's steps over one of its runs, each box lit by how the run's step stands: pressed, it opens that step. */
export function RunBoxes({ instance, run, onStep }: { instance: string; run: Run; onStep?: (step: string) => void }) {
  const laid = useLaidOut(instance);
  // Until its steps laid out are read, its row held empty, as tall as a row of boxes is (one box, unseen): the run's own
  // steps alone drawn first and then the layout would read as a flash of the wrong shape, and nothing drawn would have
  // the row come a moment later and push what is under it down (card 912: a page holds its place while it loads).
  if (!laid)
    return (
      <ol class="run-boxes run-boxes-held" aria-hidden="true" data-run={run.id}>
        <li class="run-box">
          <button type="button" class="ghost run-box-press" tabIndex={-1} disabled>
            <span class="run-box-mark" />
            <span class="run-box-words">&nbsp;</span>
          </button>
        </li>
      </ol>
    );
  const boxes = boxesOf(laid, run);
  if (boxes.length === 0) return null;
  return (
    <ol class="run-boxes" aria-label="Its steps, as this run came to them" data-run={run.id}>
      {boxes.map((box, at) => (
        <li key={`${box.key}-${at}`} class={classes('run-box', `lit-${box.lit.replace(' ', '-')}`, box.extra && 'run-box-extra')} data-box={box.key} data-lit={box.lit}>
          {at > 0 && (
            <span class="run-box-arrow" aria-hidden="true">
              →
            </span>
          )}
          <button type="button" class="ghost run-box-press" disabled={!box.step} title={`${box.says || box.key}: ${litSaid(box.lit)}`} onClick={() => box.step && onStep?.(box.step)}>
            <span class="run-box-mark" aria-hidden="true" />
            <span class="run-box-words">{box.says || box.key}</span>
          </button>
        </li>
      ))}
    </ol>
  );
}

/** The page's tabs, under its lead: its runs first. */
export function ProcessTabs({ instance, meta, runs, settings }: { instance: Instance; meta: Meta | null; runs: Run[]; settings: ComponentChildren }) {
  const [showing, setShowing] = useKept<ProcessTab>(`process.tab:${instance.id}`, 'runs');
  const row = useRef<HTMLDivElement>(null);
  const fills = useFills(instance.project ?? '');
  return (
    <div class="process-tabs" data-process={instance.id}>
      <div class="view-tabs tabs-ruled super-tabs">
        <div class="view-tabs-list" role="tablist" aria-label="The process" ref={row} onWheel={sideways}>
          {PROCESS_TABS.map((one) => (
            <button key={one} type="button" role="tab" class="view-tab process-tab" data-process-tab={one} aria-selected={one === showing} onClick={() => setShowing(one)}>
              {TAB_SAID[one]}
            </button>
          ))}
          <SlideMark />
        </div>
      </div>
      <div class="process-tab-body" role="tabpanel" aria-label={TAB_SAID[showing]}>
        {showing === 'runs' && <RunsTab runs={gatheredRuns(instance, runs, fills)} />}
        {showing === 'steps' && <StepsTab instance={instance.id} />}
        {showing === 'triggers' && <TriggersTab meta={meta} />}
        {showing === 'settings' && (
          <div class="stack">
            <Field label="Given">
              <pre class="code-box">
                <WithRunning text={Object.keys(instance.params ?? {}).length > 0 ? show(instance.params) : 'nothing'} />
              </pre>
            </Field>
            {settings}
          </div>
        )}
        {showing === 'versions' && <VersionsTab instance={instance.id} />}
      </div>
    </div>
  );
}

/** Its runs, the newest first, a row each: pressed, the run opens as a page of its own. */
function RunsTab({ runs }: { runs: Run[] }) {
  const people = usePeople();
  const named = (actor: string) => people.find((one) => one.actor === actor)?.name ?? null;
  const rows = runRows(runs, Date.now(), named);
  const table = useMemo(() => listTable(LISTS_AT, RUNS_LIST, RUN_FIELDS, RUNS_VIEW), []);
  const views = useViews(LISTS_AT, table, RUNS_LIST, 'table', KEPT_HERE);
  if (runs.length === 0) return <Empty title="No runs yet">It has not run. A run begins as it is applied, or as something it hears happens.</Empty>;
  return (
    <div class="process-runs">
      <div class="view-head">
        <h2 class="grow">Runs</h2>
        <ViewsHead views={views} rows={rows} what="run" />
      </div>
      <div class="table-body">
        <Laid
          views={views}
          fields={RUN_FIELDS}
          rows={rows}
          people={[]}
          what="run"
          byHand={false}
          drawnBy={{
            took: (one) => (typeof one.data.took === 'number' ? <span class="cell-length">{duration(one.data.took)}</span> : null),
            began: (one) => (typeof one.data.began === 'number' ? <span>{when(one.data.began)}</span> : null),
          }}
          onOpen={(one) => placeFrom({ kind: 'run', id: one.id })}
        />
      </div>
    </div>
  );
}

/** Its steps laid out, a row each, with what each came to in its last runs. */
function StepsTab({ instance }: { instance: string }) {
  const laid = useLaidOut(instance);
  const rows = laid ? laidRows(laid.flows) : [];
  const table = useMemo(() => listTable(LISTS_AT, LAID_LIST, LAID_FIELDS, LAID_VIEW), []);
  const views = useViews(LISTS_AT, table, LAID_LIST, 'table', KEPT_HERE);
  if (!laid) return <div class="empty">Reading its steps</div>;
  if (rows.length === 0) return <Empty title="No steps yet">Its blueprint lays out no steps, and it has not run.</Empty>;
  const learned = laid.flows.some((one) => !one.laid_out && !one.housekeeping);
  return (
    <div class="process-steps">
      <div class="view-head">
        <h2 class="grow">Steps</h2>
        <ViewsHead views={views} rows={rows} what="step" />
      </div>
      <p class="faint">
        Counted over its last {laid.runs === 1 ? 'run' : `${laid.runs} runs`}.{learned ? ' Its blueprint lays out no steps: these are those its runs decided, in the order they began.' : ''}
      </p>
      <div class="table-body">
        <Laid views={views} fields={LAID_FIELDS} rows={rows} people={[]} what="step" byHand={false} onOpen={() => {}} />
      </div>
    </div>
  );
}

/** What it hears, as its blueprint says it. */
function TriggersTab({ meta }: { meta: Meta | null }) {
  const heard = meta ? (saidOf(meta).find((part) => part.label === 'Begun for')?.lines ?? []) : [];
  if (heard.length === 0) return <Empty title="It hears nothing">It runs its own steps as it is applied, and nothing begins another run of it.</Empty>;
  return (
    <ul class="process-triggers">
      {heard.map((line) => (
        <li key={line}>{line}</li>
      ))}
    </ul>
  );
}

/** Each definition it was given, the latest first: who applied it, when, and whether it held. */
function VersionsTab({ instance }: { instance: string }) {
  const [versions, setVersions] = useState<Version[] | null>(null);
  useEffect(() => {
    let stale = false;
    void processVersions(instance).then(
      (read) => !stale && setVersions(read),
      () => !stale && setVersions([]),
    );
    return () => {
      stale = true;
    };
  }, [instance]);
  if (!versions) return <div class="empty">Reading its versions</div>;
  return (
    <Cardable at={640}>
      <table class="process-versions">
        <thead>
          <tr>
            <th>Version</th>
            <th>Applied</th>
            <th>By</th>
            <th>Came to</th>
          </tr>
        </thead>
        <tbody>
          {versions.map((one) => (
            <tr key={one.version} data-version={one.version}>
              <td>{one.version}</td>
              <td class="muted">{when(one.applied)}</td>
              <td>{one.by_name || one.by || 'from before this was kept'}</td>
              <td>{one.outcome}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </Cardable>
  );
}

/**
 * The runs its Runs tab lists: its own, and, for the process of a pipeline that fills a table, every round of that
 * pipeline as its pipelines list them (`fills.ts`, its latest twenty), the newest first. A pipeline's rounds are runs of
 * more than one process until they are runs of one: its process begun again as its contract changed, and a file kept in
 * sync, whose rounds are each a process of their own (card 822). This is the one place the page reads a pipeline.
 */
function gatheredRuns(instance: Instance, runs: Run[], fills: Fill[] | null): Run[] {
  const fill = (fills ?? []).find((one) => one.instance === instance.id || one.rounds.some((round) => round.instance === instance.id));
  if (!fill) return runs;
  const heard = fill.origin === 'connect' ? null : (fill.contract?.source.topic ?? null);
  const rounds: Run[] = fill.rounds.map((round) => ({
    id: round.run,
    instance: round.instance ?? instance.id,
    flow: heard ? 'on.heard' : 'main',
    revision: '',
    status: (round.status as Run['status']) ?? 'ok',
    event: heard ? { topic: heard } : null,
    outputs: null,
    error: round.error ?? null,
    started: round.at,
    finished: null,
  }));
  const all = [...rounds, ...runs.filter((run) => !rounds.some((round) => round.id === run.id))];
  return all.sort((one, other) => other.started - one.started);
}
