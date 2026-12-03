// A project's Pipelines page (`pipelines.ts`): its pipelines of both kinds,
// each a card drawn the same way. One that fills a table (`views/fills.tsx`)
// has its four steps; one that runs (a blueprint of its own that has run
// there, or one its triggers name) says what starts it and has its latest
// runs as a strip of marks (each opening that run's page) and Run; under
// them, folded, everything else
// that has run for the project with its latest runs, so that the fleet's
// rounds and a deploy are seen as pipeline runs too, each opening its
// latest instance.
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
//
// It reads once and reads again when a run of the project ends or begins
// (`run.*`, read again too where the stream says it fell behind).

import { hrefOf } from '../address.ts';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { Fields } from '../api.ts';
import { paramsOf } from '../behaving.ts';
import { metaOf } from '../blueprintread.ts';
import { covers } from '../holds.ts';
import { namesOf } from '../envsheld.ts';
import { asked as environmentsAsked } from '../projectenvs.ts';
import { coalesce } from '../events.ts';
import { askedOf, asksFirst, asksTriggers, othersOf, pipelinesOf, refusedOf, shortName } from '../pipelines.ts';
import type { Mark } from '../pipelines.ts';
import { TRIGGERS_TABLE, marksOf, pipelineAsked, pipelineNames } from '../pipelinesheld.ts';
import type { Marks } from '../pipelinesheld.ts';
import { attempt, drawer, learnUsed, me, openTab, projects, toast, used } from '../store.ts';
import type { Drawer } from '../store.ts';
import { Badge, Empty, Twist, useEvents } from '../ui.tsx';
import { ago, classes } from '../util.ts';
import { Applying } from './applying.tsx';
import { FillCard, editContract, useFills } from './fills.tsx';
import { smartConnect } from './connect.tsx';
import { PageActs } from './pagehead.tsx';
import { useKept } from './returned.tsx';
import { whatIs } from './running.tsx';
import { headWord, ThingWas } from './thingwas.tsx';

/** How many of what else runs for a project are read, when that is unfolded. */
const OTHERS = 40;

const holds = (scope: string) => covers(me.value?.principal.scopes ?? [], scope);

export function PipelinesView({ project, at }: { project: string; at?: string }) {
  const name = projects.value.find((one) => one.id === project)?.name ?? project;
  // The names of what has run here, read as runs begin: what is listed is what has run.
  const [ran, setRan] = useKept<string[]>('pipelines.ran', []);
  // What its triggers name, and its own blueprints: its pipelines whatever they are called.
  const [own, setOwn] = useKept<string[]>('pipelines.own', []);
  // What starts each of those, as its triggers' rows say.
  const [starts, setStarts] = useKept<Record<string, string>>('pipelines.starts', {});
  const fills = useFills(project) ?? [];
  const pipelines = pipelinesOf(ran, own);
  const others = othersOf(ran, own);
  const [marks, setMarks] = useKept<Marks>('pipelines.marks', {});
  const [elsewise, setElsewise] = useKept<Marks>('pipelines.others', {});
  const [othersOpen, setOthersOpen] = useKept('pipelines.othersOpen', false);
  const names = pipelines.map((one) => one.name).join('\n');
  const read = useMemo(
    () =>
      coalesce(() => {
        void marksOf(project, names ? names.split('\n') : []).then(setMarks);
      }, 120),
    [project, names],
  );
  const readOthers = useMemo(() => coalesce(() => void marksOf(project, others.slice(0, OTHERS)).then(setElsewise), 120), [project, others.join('\n')]);
  const readNames = useMemo(
    () =>
      coalesce(() => {
        // What has run there, and what its triggers name, which is listed before it has run.
        void pipelineNames(project)
          .then(({ ran, own, starts }) => {
            setRan(ran);
            setOwn(own);
            setStarts(starts);
          })
          .catch(() => {});
      }, 120),
    [project],
  );
  useEffect(readNames, [readNames]);
  useEffect(read, [read]);
  useEffect(() => {
    if (othersOpen) readOthers();
  }, [othersOpen, readOthers]);
  const again = () => {
    readNames();
    read();
    if (othersOpen) readOthers();
  };
  // A run of something of another project's is nothing of this page's; one of something not read yet may be.
  const ours = (instance: string | undefined) => {
    const what = instance ? whatIs(instance) : 'gone';
    return what === undefined || (what !== 'gone' && what.project === project);
  };
  useEvents(['run.started', 'run.finished'], (event) => ours(event.source?.instance) && again(), [read, readNames, readOthers, othersOpen, project], again);
  // A row of its triggers added or changed may name a pipeline not listed yet.
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === TRIGGERS_TABLE && readNames(), [readNames, project]);
  const applies = holds('blueprints:run');
  // The pipeline somebody asked to see (its line in the side panel, a table's Fed by): marked, and brought into view once
  // listed; where nothing was asked on this page, the one its tab was opened at (a tab the window put back).
  const asked = pipelineAsked.value?.project === project ? pipelineAsked.value : at ? { project, name: at, asked: 0 } : null;
  const list = useRef<HTMLUListElement>(null);
  const listed = asked !== null && (pipelines.some((one) => one.name === asked.name) || fills.some((one) => one.name === asked.name));
  useEffect(() => {
    if (listed) list.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest' });
  }, [asked?.asked, listed]);

  return (
    <div class="pipelines-page">
      <div class="view-head">
        <h1 class="grow truncate">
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
      </div>
      <div class="view-body stack pipelines-body">
        <div class="panel pipelines-panel">
          {pipelines.length === 0 && fills.length === 0 ? (
            <Empty title="No pipelines yet">
              <p class="muted">
                A pipeline runs something (a blueprint of the project's own, started as a row of its triggers says) or fills a table (from what a script or a pipeline says happened, as its contract says). Each run has a page of its own.
              </p>
            </Empty>
          ) : (
            <ul class="pipelines-list" ref={list}>
              {fills.map((fill) => (
                <FillCard key={fill.id} project={project} fill={fill} current={asked?.name === fill.name} />
              ))}
              {pipelines.map((one) => (
                <li key={one.name} class={classes('pipeline-card', 'pipeline-row', asked?.name === one.name && 'current')} data-pipeline={one.name} aria-current={asked?.name === one.name || undefined}>
                  <div class="pipeline-card-head">
                    <span class="pipeline-name">{shortName(one.name)}</span>
                    <span class="faint pipeline-fills">runs</span>
                    <span class="pipeline-acts">{applies && <RunButton project={project} name={one.name} />}</span>
                  </div>
                  <ol class="pipeline-steps">
                    <li class="pipeline-step" data-step="Starts">
                      <span class="pipeline-step-n">1</span>
                      <span class="pipeline-step-name">Starts</span>
                      <span class="pipeline-step-words">{starts[one.name] ? starts[one.name] : 'When somebody runs it'}</span>
                    </li>
                    <li class="pipeline-step" data-step="Runs">
                      <span class="pipeline-step-n">2</span>
                      <span class="pipeline-step-name">Runs</span>
                      <Strip marks={marks[one.name]} />
                    </li>
                  </ol>
                </li>
              ))}
            </ul>
          )}
        </div>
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
    </div>
  );
}

/** A pipeline's latest runs, the newest first, each a mark that opens its page. */
function Strip({ marks }: { marks: Mark[] | undefined }) {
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
      const named = crypto.randomUUID();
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
    <button type="button" class="pipeline-run-button" disabled={busy} title={`Run ${name} as you`} onClick={() => void press()}>
      {busy ? 'Starting' : 'Run'}
    </button>
  );
}
