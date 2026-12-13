// One pipeline in the drawer, opened from its row on the Pipelines page
// (`views/pipelines.tsx`) or its thing in the page's graph: what it is, the
// table it fills, whether it is on, its steps as a quiet list, and what can
// be done with it. One that fills a table has its four steps (Source,
// Reads, Shapes, Writes: what each came to today, a step that failed in
// red with why, a round's Diff ›), Pause or Resume, Sync now where its
// source is pulled from, Edit (its contract, `fills.tsx`) and Runs (a table
// of what each round wrote, each round's Diff and Run, `fillruns.tsx`). One that runs has what starts
// it and its latest runs, each opening its page, and Run.
//
// It is drawn from what the page last read (`pipelinesNow`), which the page
// reads again as a run begins or ends and as a row of the project's `fills`
// or `triggers` changes: the drawer follows it and reads nothing itself.
//
// Run applies the pipeline by its name as whoever presses it, through the
// apply route, with `force` so that it runs again: asked first in the
// drawer where it takes settings or the project runs under an environment
// (`Applying`, the form of a blueprint's settings), and its run's page
// opened once it began. Where the project's triggers are kept
// (`std/pipeline`), Run asks them instead (`pipeline.asked`, said as
// whoever presses): they run it as a row that runs it by hand says, under
// its key and environment, once they have asked what whoever pressed
// holds, and tell them in their inbox where they do not; the page says so
// too, and opens the run's page once one begins.

import { randomUuid } from '../uuid.ts';
import { signal } from '@preact/signals';
import { useEffect, useRef, useState } from 'preact/hooks';
import { hrefOf } from '../address.ts';
import { api, call } from '../api.ts';
import type { Fields } from '../api.ts';
import { paramsOf } from '../behaving.ts';
import { metaOf } from '../blueprintread.ts';
import { namesOf } from '../envsheld.ts';
import { worn } from '../clock.ts';
import { diffRound, keepInSync, keptInSync, keyGuessed, stepsOf, switchFill, syncedWords, syncNow, syncs, whenOf, whenWords } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { askedOf, asksFirst, asksTriggers, refusedOf, shortName } from '../pipelines.ts';
import type { Mark } from '../pipelines.ts';
import { connectedOnce, rowIdOf } from '../pipelinerows.ts';
import type { Connecting, Running, Tally } from '../pipelinerows.ts';
import { asked as environmentsAsked } from '../projectenvs.ts';
import { attempt, drawer, learnUsed, openTab, toast, used } from '../store.ts';
import type { Drawer } from '../store.ts';
import { Badge, useEvents } from '../ui.tsx';
import { ago, classes, when as whenAt } from '../util.ts';
import { Applying } from './applying.tsx';
import { pressedIn } from './backline.tsx';
import { showConnect } from './connect.tsx';
import { editContract, showDiff } from './fills.tsx';
import { RunsOf } from './fillruns.tsx';
import { tableTab } from './relation.tsx';
import { signs } from './signs.tsx';
import { whenForm } from './syncwhen.tsx';

/** What the Pipelines page last read of a project's pipelines: what the drawer draws one of. */
export const pipelinesNow = signal<{
  project: string;
  fills: Fill[];
  running: Running[];
  tallies: Record<string, Tally>;
  called: (table: string) => string;
  applies: boolean;
  connects?: Connecting[];
  /** Which of the ready-made a pipeline that fills is, by its name: Builds, tests and deploys, or Telemetry (card 1100). */
  ready?: (fill: string) => 'measuring' | 'telemetry' | null;
} | null>(null);

/** The drawers this opened: put away by it, and nobody else's. */
const ours = new WeakSet<Drawer>();

/** Opens the pipeline whose row is `id` in the drawer. */
export function openPipeline(project: string, id: string, title: string): void {
  // Its rounds' runs are opened from the drawer as from the page it was opened over: along its path, where it is shown in a table's place.
  const within = pressedIn('.view')?.getAttribute('data-tab');
  const mine: Drawer = { title, body: () => <PipelineAbout project={project} id={id} within={within} /> };
  ours.add(mine);
  drawer.value = mine;
}

/** Whether the drawer shows a pipeline this opened. */
export const pipelineOpen = (): boolean => drawer.value !== null && ours.has(drawer.value);

function PipelineAbout({ project, id, within }: { project: string; id: string; within: string | null | undefined }) {
  const now = pipelinesNow.value;
  if (!now || now.project !== project) return <p class="faint">Reading the pipeline</p>;
  const fill = now.fills.find((one) => rowIdOf('fill', one.name) === id);
  if (fill) return <FillAbout project={project} fill={fill} called={now.called} within={within} waiting={(now.connects ?? []).find((one) => one.round && one.pipeline === fill.name && (one.waits || one.stage === 'waiting')) ?? null} />;
  const running = now.running.find((one) => rowIdOf('runs', one.name) === id);
  if (running) return <RunsAbout project={project} one={running} tally={now.tallies[running.name]} applies={now.applies} />;
  return <p class="faint">This pipeline is no longer here.</p>;
}

/** One that fills a table: what it fills, whether it is on, what can be done with it, and its four steps. */
function FillAbout({ project, fill, called, within, waiting }: { project: string; fill: Fill; called: (table: string) => string; within: string | null | undefined; waiting: Connecting | null }) {
  const [busy, setBusy] = useState(false);
  const steps = stepsOf(fill, (at) => ago(at));
  const switched = async () => {
    setBusy(true);
    await attempt(() => switchFill(project, fill.name, !fill.on));
    setBusy(false);
  };
  const synced = keptInSync(fill);
  const sync = async () => {
    setBusy(true);
    const begun = await attempt(() => syncNow(project, fill.name));
    setBusy(false);
    if (begun) toast(`A round of ${fill.name} began: what it wrote is under Runs once it ends.`);
  };
  const round = diffRound(fill);
  const table = fill.contract?.fills ?? null;
  const once = connectedOnce(fill);
  return (
    <div class="pipeline-about stack" data-fill={fill.name}>
      <p class="pipeline-facts">
        {once ? (
          <span class="pipeline-state" data-state="once">
            Once
          </span>
        ) : (
          <span class={classes('pipeline-state', !fill.on && 'paused')} data-state={fill.on ? 'on' : 'paused'}>
            {fill.on ? 'On' : 'Paused'}
          </span>
        )}
        <span class="faint">Fills</span>
        {table ? (
          <button type="button" class="link pipeline-table" title={`Open ${called(table)}`} onClick={() => openTab(tableTab(project, table))}>
            {called(table)} ›
          </button>
        ) : (
          <span class="faint">a table its contract does not say</span>
        )}
      </p>
      <div class="pipeline-acts">
        {/* A file connected once is filled once: never paused, resumed or synced again; what connected it opens instead. */}
        {once && fill.instance && (
          <button type="button" class="ghost" onClick={() => openTab({ kind: 'instance', id: fill.instance! })}>
            What connected it
          </button>
        )}
        {!once && (
          <button type="button" class="ghost" disabled={busy} onClick={() => void switched()}>
            {signs[fill.on ? 'pause' : 'play']()}
            {fill.on ? 'Pause' : 'Resume'}
          </button>
        )}
        {!once && syncs(fill) && (
          <button type="button" class="ghost pipeline-sync" disabled={busy || !synced || !fill.on || waiting !== null} title={!fill.on ? 'Resume it to sync it' : `Read ${fill.contract?.source.path ?? 'its file'} again now`} onClick={() => void sync()}>
            {signs.play()}
            Sync now
          </button>
        )}
        {once && fill.contract?.source.kind === 'file' && (
          <button type="button" class="ghost pipeline-keep" onClick={() => keepForm(project, fill)}>
            Keep in sync…
          </button>
        )}
        {!once && (
          <button type="button" class="ghost" onClick={() => editContract(project, fill.name)}>
            {signs.pencil()}
            Edit
          </button>
        )}
        <button type="button" class="ghost" onClick={() => void (drawer.value = { title: `Runs of ${fill.name}`, body: () => <RunsOf project={project} name={fill.name} within={within} /> })}>
          Runs
        </button>
      </div>
      {waiting && (
        <button type="button" class="link pipeline-waits" onClick={() => showConnect(waiting.instance)}>
          A round waits for you ›
        </button>
      )}
      {synced && (
        <p class="pipeline-when" data-when={whenOf(fill.contract?.sync.when ?? '').kind}>
          <span class="faint">Syncs</span>
          <span class="pipeline-when-words">{whenWords(fill.contract?.sync.when ?? '', worn.value.zone)}</span>
          {fill.on && fill.next ? <span class="faint pipeline-next">next {whenAt(fill.next)}</span> : null}
          <button type="button" class="link pipeline-when-change" onClick={() => whenForm(project, fill)}>
            Change…
          </button>
        </p>
      )}
      {synced && <p class="faint pipeline-synced">{syncedWords(fill)}</p>}
      <ol class="pipeline-steps">
        {steps.map((step) => (
          <li key={step.n} class={classes('pipeline-step', step.failed && 'failed')} data-step={step.name}>
            <span class="pipeline-step-name">{step.name}</span>
            <span class="pipeline-step-words">
              {step.words}
              {step.more && <span class="faint"> · {step.more}</span>}
              {step.failed && <span class="pipeline-step-why">{step.failed}</span>}
            </span>
            {step.name === 'Writes' && round && (
              <button type="button" class="link pipeline-diff" onClick={() => showDiff(fill.name, round)}>
                Diff ›
              </button>
            )}
          </li>
        ))}
      </ol>
    </div>
  );
}

/** Asks which field a table connected once is to be known by, and keeps it in sync from then on. */
function keepForm(project: string, fill: Fill): void {
  const mine: Drawer = { title: `Keep ${fill.name} in sync`, body: () => <KeepForm project={project} fill={fill} onDone={() => drawer.value === mine && (drawer.value = null)} /> };
  drawer.value = mine;
}

function KeepForm({ project, fill, onDone }: { project: string; fill: Fill; onDone: () => void }) {
  const fields = fill.contract?.fields ?? [];
  const [key, setKey] = useState(keyGuessed(fields));
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const keep = async () => {
    setBusy(true);
    setWrong('');
    try {
      await keepInSync(project, fill.name, key);
      toast(`${fill.name} is kept in sync: Sync now reads ${fill.contract?.source.path ?? 'its file'} again.`);
      onDone();
    } catch (err) {
      setWrong((err instanceof Error ? err.message : String(err)).replaceAll('`', ''));
    }
    setBusy(false);
  };
  return (
    <div class="keep-form stack">
      <p class="faint">
        From now on Sync now reads {fill.contract?.source.path ?? 'its file'} again and makes the table's rows what it says, each row found by the field chosen here, which no two rows may share. The table is then the file's: a change made to a row here is overwritten by the next sync, and a row the file has not got goes to the Trash.
      </p>
      <label>
        Each row is known by
        <select value={key} aria-label="Each row is known by" onChange={(event) => setKey(event.currentTarget.value)}>
          {fields.map((one) => (
            <option key={one.to} value={one.to}>
              {one.to}
            </option>
          ))}
        </select>
      </label>
      {wrong && (
        <p class="pipeline-step-why" role="alert">
          {wrong}
        </p>
      )}
      <div class="row">
        <button type="button" class="primary" disabled={busy || key === ''} onClick={() => void keep()}>
          {busy ? 'Keeping it' : 'Keep in sync'}
        </button>
        <button type="button" class="ghost" onClick={onDone}>
          Cancel
        </button>
      </div>
    </div>
  );
}

/** One that runs: what starts it, its latest runs, and Run. */
function RunsAbout({ project, one, tally, applies }: { project: string; one: Running; tally: Tally | undefined; applies: boolean }) {
  return (
    <div class="pipeline-about stack" data-pipeline={one.name}>
      <p class="pipeline-facts">
        {one.paused !== null && (
          <span class={classes('pipeline-state', one.paused && 'paused')} data-state={one.paused ? 'paused' : 'on'}>
            {one.paused ? 'Paused' : 'On'}
          </span>
        )}
        <span class="faint">Runs</span>
        <code class="pipeline-blueprint">{one.name}</code>
      </p>
      {applies && (
        <div class="pipeline-acts">
          <RunButton project={project} name={one.name} />
        </div>
      )}
      <ol class="pipeline-steps">
        <li class="pipeline-step" data-step="Starts">
          <span class="pipeline-step-name">Starts</span>
          <span class="pipeline-step-words">{one.starts.length > 0 ? one.starts.join('; ') : 'When somebody runs it'}</span>
        </li>
        <li class="pipeline-step" data-step="Runs">
          <span class="pipeline-step-name">Runs</span>
          <span class="pipeline-step-words">
            <Strip marks={tally?.latest} />
            {tally && tally.today > 0 && (
              <span class="faint">
                {' '}
                · {tally.today} today{tally.failed > 0 ? `, ${tally.failed} failed` : ''}
              </span>
            )}
          </span>
        </li>
      </ol>
    </div>
  );
}

/** A pipeline's latest runs, the newest first, each a mark that opens its page. */
export function Strip({ marks }: { marks: Mark[] | undefined }) {
  if (!marks) return <span class="pipeline-strip faint">reading its runs</span>;
  if (marks.length === 0) return <span class="pipeline-strip faint">never run</span>;
  return (
    <span class="pipeline-strip">
      {marks.map((mark) => (
        <a key={mark.run} class={classes('run-mark', mark.status)} href={hrefOf({ kind: 'run', id: mark.run })} title={`${mark.status}, ${ago(mark.started)}`} aria-label={`A run, ${mark.status}, ${ago(mark.started)}`}>
          <Badge status={mark.status}>{mark.status === 'ok' ? '✓' : mark.status === 'failed' ? '✕' : mark.status === 'running' ? '…' : '–'}</Badge>
        </a>
      ))}
      <span class="faint pipeline-last">{ago(marks[0]!.started)}</span>
    </span>
  );
}

/**
 * Applies a pipeline as whoever presses, asking first where it is handed
 * something or runs under an environment, and opens its run; or, where the
 * project's triggers are kept, asks them for it and opens its run once one
 * begins, saying why where they refuse.
 */
function RunButton({ project, name }: { project: string; name: string }) {
  const [busy, setBusy] = useState(false);
  // What this press named its asking of the triggers, while the run they
  // begin for it is waited for: named before it is asked, so that what the
  // triggers say of it at once is heard as its own.
  const waiting = useRef<string | null>(null);
  const [asking, setAsking] = useState<string | null>(null);
  const triggered = asksTriggers(used.value[project]);
  const done = () => ((waiting.current = null), setAsking(null));
  const look = async () => {
    const asked = waiting.current;
    if (asked === null) return;
    const begun = await call<{ run: string | null }>('GET', `/pipelines/begun?project=${encodeURIComponent(project)}&asked=${encodeURIComponent(asked)}`).catch(() => null);
    if (begun?.run && waiting.current === asked) {
      done();
      openTab({ kind: 'run', id: begun.run });
    }
  };
  useEvents(
    // A run begun by a conductor that started again is kept as asked for once the step that asked for it is taken up.
    ['run.started', 'step.started', 'pipeline.refused'],
    (event) => {
      if (waiting.current === null) return;
      if (event.topic !== 'pipeline.refused') return void look();
      if (refusedOf(event.data, waiting.current)) {
        done();
        toast(String(event.data?.says ?? `${name} was not run.`).replaceAll('`', ''), true);
      }
    },
    [name, project],
    () => void look(),
  );
  // Begun before the asking was answered, it is there already.
  useEffect(() => void look(), [asking]);
  const run = async (values: Fields = {}, under?: string): Promise<boolean> => {
    setBusy(true);
    if (triggered) {
      const named = randomUuid();
      waiting.current = named;
      const asked = await attempt(() => call('POST', '/emit/pipeline.asked', askedOf(project, name, values, named)));
      setBusy(false);
      if (asked === undefined) return (done(), false);
      setAsking(named);
      toast(`Asked for a run of ${shortName(name)}; its page opens once it begins.`);
      return true;
    }
    const applied = await attempt(() => api.apply({ project, blueprint: name, params: values, environment: under, force: true }));
    setBusy(false);
    if (!applied) return false;
    for (const line of applied.said ?? []) toast(line, true);
    if (applied.run) openTab({ kind: 'run', id: applied.run });
    else toast(`${name} began no run.`, true);
    void learnUsed();
    return true;
  };
  const press = async () => {
    // What the triggers run a pipeline under is the row's to say: they are asked for none.
    const environments = triggered ? [] : namesOf(project);
    // What it takes is what it says of itself now; a text from before says nothing here.
    const params = paramsOf((await metaOf(name))?.takes ?? []);
    if (!asksFirst(params.length, environments)) return void run();
    const kept = `pipeline:${project}:${name}`;
    const mine: Drawer = {
      title: `Run ${name}`,
      body: () => (
        <Applying
          key={kept}
          kept={kept}
          params={params}
          known={{}}
          environments={() => environmentsAsked(environments, null)}
          onClose={() => drawer.value === mine && (drawer.value = null)}
          onApply={(values, _where, under) => run(values, under)}
        />
      ),
    };
    drawer.value = mine;
  };
  return (
    <button type="button" class="ghost pipeline-run-button" disabled={busy} title={`Run ${name} as you`} onClick={() => void press()}>
      {signs.play()}
      {busy ? 'Starting' : 'Run'}
    </button>
  );
}
