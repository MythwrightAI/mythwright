// A project's Blueprints page: what runs in it, a row a blueprint, with
// its version, what it is written in, its settings and its latest run,
// as a list in Notion is a row a page with its properties. Pressing a
// row's name opens it in the drawer: what it says of itself, each of its
// settings as the project has it, its instances (each opening its page,
// each with Settings… to change what it is set to: applied again by its
// name with what the form says, one that something else started being
// changed where that is), its latest
// runs (each opening the run's page), and Compare…, which starts a
// comparison of it with other ways on the project's work. What is said is
// `blueprintlist.ts`; the list is the daemon's
// (`GET /api/projects/{id}/blueprints`).
//
// It is read once, and again (gathered) when an instance of the project
// begins, ends or comes to run something else, when a run of one of its
// instances begins or ends, and when a blueprint is loaded or made
// current; and where the stream says it fell behind. Nothing is read on a
// timer.

import { signal } from '@preact/signals';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { hrefOf } from '../address.ts';
import { api, call } from '../api.ts';
import type { Fields } from '../api.ts';
import { paramsOf, saidOf } from '../behaving.ts';
import { fromSaid, latestRun, newWorkSaid, ordered, runSaid, settingsLine, settingsOf, stateOf, writtenIn } from '../blueprintlist.ts';
import type { Listed, Ran } from '../blueprintlist.ts';
import { covers } from '../holds.ts';
import { againOf } from '../runsin.ts';
import { coalesce } from '../events.ts';
import type { Run } from '../gave.ts';
import { attempt, drawer, me, meta as about, openTab, projectName, projects, toast } from '../store.ts';
import type { Drawer } from '../store.ts';
import { Badge, Empty, Field, useEvents } from '../ui.tsx';
import { ago, duration } from '../util.ts';
import { Applying } from './applying.tsx';
import { compareWays } from './compared.tsx';
import { PageActs } from './pagehead.tsx';
import { headWord, ThingWas } from './thingwas.tsx';

/** What was last read of each project's blueprints, which the drawer draws from too, so that it follows what is read. */
const read = signal<Record<string, Listed[]>>({});

/** How many texts from before run in each project, which are no blueprints and are not listed. */
const texts = signal<Record<string, number>>({});

/** Why the last reading of a project's blueprints failed, in the daemon's words. */
const failed = signal<Record<string, string>>({});

const RUNNING = new Set(['starting', 'active']);

export function BlueprintsView({ project }: { project: string }) {
  const name = projects.value.find((one) => one.id === project)?.name ?? project;
  const listed = read.value[project];
  const asTexts = textsSaid(texts.value[project] ?? 0, name);
  const wrong = failed.value[project];
  const [reading, setReading] = useState(false);
  const again = useMemo(
    () =>
      coalesce(() => {
        setReading(true);
        void call<{ blueprints: Listed[]; texts?: number }>('GET', `/projects/${encodeURIComponent(project)}/blueprints`)
          .then((answer) => {
            read.value = { ...read.value, [project]: ordered(answer.blueprints) };
            texts.value = { ...texts.value, [project]: answer.texts ?? 0 };
            const { [project]: _, ...rest } = failed.value;
            failed.value = rest;
          })
          .catch((err) => (failed.value = { ...failed.value, [project]: err instanceof Error ? err.message : String(err) }))
          .finally(() => setReading(false));
      }, 150),
    [project],
  );
  useEffect(again, [again]);
  // An instance of this project's, by what was read: what is said of any other is nothing of this page's.
  const ours = (instance: string | undefined) => !!instance && (read.value[project] ?? []).some((one) => one.instances.some((ran) => ran.id === instance));
  useEvents(
    ['instance.started', 'instance.active', 'instance.finished', 'instance.updated', 'run.started', 'run.finished', 'blueprint.loaded', 'blueprint.current'],
    (event) => {
      const begun = event.topic === 'instance.started' && event.data?.project === project;
      if (begun || event.topic.startsWith('blueprint.') || ours(event.source?.instance)) again();
    },
    [project, again],
    again,
  );
  const open = (one: Listed) => {
    drawer.value = { title: one.name, body: () => <Details project={project} name={one.name} /> };
  };
  return (
    <div class="blueprints-page" data-project={project}>
      <div class="view-head">
        <h1 class="grow truncate">
          {name} {headWord(project, 'blueprints', 'blueprints')}
          <ThingWas project={project} thing="blueprints" />
        </h1>
        <PageActs tab={{ kind: 'blueprints', project }} last />
      </div>
      <div class="view-body stack blueprints-body">
        <p class="muted blueprints-says">What runs in {name}: each blueprint, what it is written in, its settings as {name} has them, and its latest run. Press a name for all of it.</p>
        {wrong && !listed ? (
          <Empty title="The blueprints could not be read">
            <p class="muted">{wrong.replaceAll('`', '')}</p>
            <button onClick={again} disabled={reading}>
              {reading ? 'Reading again' : 'Try again'}
            </button>
          </Empty>
        ) : !listed ? (
          <div class="empty">Reading what runs in {name}</div>
        ) : listed.length === 0 ? (
          <Empty title={asTexts ? `No blueprint runs in ${name}` : `Nothing runs in ${name} yet`}>
            <p class="muted">{asTexts ?? 'What a project runs begins with its board, its fleet or a pipeline. Open its page to give it one, and what it starts is listed here.'}</p>
            <button onClick={() => openTab(asTexts ? { kind: 'activity' } : { kind: 'project', id: project })}>{asTexts ? 'Open Activity' : `Open ${name}`}</button>
          </Empty>
        ) : (
          <div class="panel blueprints-panel">
            <table class="blueprints-table">
              <thead>
                <tr>
                  <th scope="col">Name</th>
                  <th scope="col">Version</th>
                  <th scope="col">Written in</th>
                  <th scope="col">Settings</th>
                  <th scope="col">Latest run</th>
                </tr>
              </thead>
              <tbody>
                {listed.map((one) => (
                  <Row key={one.name} one={one} open={() => open(one)} />
                ))}
              </tbody>
            </table>
          </div>
        )}
        {/* What runs there as a text is no blueprint, and is said rather than left to look like nothing. */}
        {listed && listed.length > 0 && asTexts && <p class="faint blueprints-texts">{asTexts}</p>}
      </div>
    </div>
  );
}

function Row({ one, open }: { one: Listed; open: () => void }) {
  const state = stateOf(one);
  const latest = latestRun(one);
  return (
    <tr class="blueprint-row" data-blueprint={one.name}>
      <td class="blueprint-name" data-label="Name">
        <div class="blueprint-named">
          <button type="button" class="link" onClick={open} title={`${one.name}: what it says of itself, its instances and its runs`}>
            {one.name}
          </button>
          <span class={state.running ? 'blueprint-state running' : 'blueprint-state faint'}>{state.says}</span>
        </div>
      </td>
      <td data-label="Version">
        <code>{one.version ?? '—'}</code>
        {one.from === 'project' && <span class="blueprint-own faint"> This project's own</span>}
        {newWorkSaid(one) && <div class="blueprint-new faint">{newWorkSaid(one)}</div>}
      </td>
      <td data-label="Written in" title={fromSaid(one)}>
        {writtenIn(one)}
      </td>
      <td class="blueprint-settings" data-label="Settings">
        {settingsLine(one)}
      </td>
      <td data-label="Latest run">{latest ? <RunLink run={latest} /> : <span class="faint">Never run</span>}</td>
    </tr>
  );
}

function RunLink({ run }: { run: Run }) {
  return (
    <a class="blueprint-run" href={hrefOf({ kind: 'run', id: run.id })} title={`Open this run: ${run.flow}`}>
      <Badge status={run.status}>{runSaid(run)}</Badge>
      <span class="faint">{ago(run.started)}</span>
    </a>
  );
}

/** One blueprint in the drawer, as last read: it follows what the page reads. */
function Details({ project, name }: { project: string; name: string }) {
  const one = (read.value[project] ?? []).find((listed) => listed.name === name);
  if (!one) return <Empty title={`${name} runs here no longer`}>It is not among what the project runs now.</Empty>;
  const settings = settingsOf(one);
  const runs = covers(me.value?.principal.scopes ?? [], 'blueprints:run');
  const cli = about.value?.cli ?? '';
  return (
    <div class="stack blueprint-details" data-blueprint={one.name}>
      <p class="muted">
        Version <code>{one.version ?? '—'}</code>, written in {writtenIn(one)}. {fromSaid(one)}. {stateOf(one).says}.
        {newWorkSaid(one) && ` ${newWorkSaid(one)}`}
      </p>
      {runs && (
        <div class="row blueprint-acts">
          <button type="button" onClick={() => compareWays(one.name, project)} title={`Give each piece of ${projectName(project)}'s work one of several ways of ${one.name}, and count what comes of each`}>
            Compare…
          </button>
        </div>
      )}
      <section class="stack">
        <h3>Settings</h3>
        {settings.length === 0 ? (
          <p class="faint">It takes no settings.</p>
        ) : (
          <table class="blueprint-settings-table">
            <thead>
              <tr>
                <th scope="col">Setting</th>
                <th scope="col">Value</th>
                <th scope="col">What it is for</th>
              </tr>
            </thead>
            <tbody>
              {settings.map((setting) => (
                <tr key={setting.name} data-setting={setting.name}>
                  <td>
                    <code>{setting.name}</code> <span class="faint">{setting.kind}</span>
                  </td>
                  <td class={setting.usual ? 'faint' : undefined}>{setting.usual ? `${setting.value} (usual)` : setting.value}</td>
                  <td>{setting.sentence}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {settings.length > 0 && (
          <p class="faint blueprint-settings-how">
            Each instance below is set on its own: Settings… beside one changes what it is set to from now. Who is on the team, what is done in each column, the pipelines' triggers and the flags are
            rows of {projectName(project)}'s tables, changed there or in its settings files (<code>{cli} settings export {project}</code>).
          </p>
        )}
      </section>
      {one.meta && saidOf(one.meta).length > 0 && (
        <section class="stack">
          <h3>What it says of itself</h3>
          {saidOf({ ...one.meta, takes: [] }).map((part) => (
            <Field key={part.label} label={part.label}>
              <div class="stack" style="gap:2px">
                {part.lines.map((line) => (
                  <span key={line}>{line}</span>
                ))}
              </div>
            </Field>
          ))}
        </section>
      )}
      <section class="stack">
        <h3>Instances</h3>
        <ul class="blueprint-instances">
          {one.instances.map((ran) => (
            <li key={ran.id}>
              <a href={hrefOf({ kind: 'instance', id: ran.id })}>{ran.key}</a> <Badge status={RUNNING.has(ran.status) ? 'running' : ran.status}>{ran.status}</Badge>{' '}
              <span class="faint">{ago(ran.updated)}</span>
              {runs && one.meta && (one.meta.takes ?? []).length > 0 && (
                <button type="button" class="ghost blueprint-change" aria-label={`Settings of ${ran.key}`} onClick={() => void changeSettings(one, ran)}>
                  Settings…
                </button>
              )}
            </li>
          ))}
        </ul>
      </section>
      <section class="stack">
        <h3>Latest runs</h3>
        {one.runs.length === 0 ? (
          <p class="faint">None yet.</p>
        ) : (
          <ul class="blueprint-runs">
            {one.runs.map((run) => (
              <li key={run.id}>
                <RunLink run={run} />
                {run.finished ? <span class="faint"> took {duration(run.finished - run.started)}</span> : null}
                {run.error ? <span class="blueprint-run-error"> {run.error}</span> : null}
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}

/**
 * Opens the form of what one instance of a blueprint is set to, in the
 * drawer: each setting it takes, starting at what the instance has, and
 * applied again by the blueprint's name with what the form says, under
 * its key, project, environment and labels. One that something else
 * started is changed where that is.
 */
async function changeSettings(one: Listed, ran: Ran): Promise<void> {
  const read = await attempt(() => api.instance(ran.id));
  if (!read) return;
  const instance = read.instance;
  if (instance.parent !== null) {
    toast(`${ran.key} was started by what runs above it, which says what it is set to: change that one's settings.`, true);
    return;
  }
  const back = drawer.value;
  const kept = `blueprint:${ran.id}`;
  const mine: Drawer = {
    title: `Settings of ${one.name} (${ran.key})`,
    body: () => (
      <Applying
        key={kept}
        kept={kept}
        params={paramsOf(one.meta?.takes ?? [])}
        known={instance.params}
        onClose={() => drawer.value === mine && (drawer.value = back)}
        onApply={async (values: Fields) => {
          const applied = await attempt(() => api.apply({ ...againOf(instance, values, {}), blueprint: one.name }));
          if (!applied) return false;
          toast(applied.changed ? `${ran.key} goes by its new settings from now.` : `${ran.key} was set so already; nothing changed.`);
          if (drawer.value === mine) drawer.value = back;
          return true;
        }}
      />
    ),
  };
  drawer.value = mine;
}

/** What is said of the texts from before that run in a project, which are no blueprints: nothing where none does. */
function textsSaid(count: number, name: string): string | null {
  if (count === 0) return null;
  const them = count === 1 ? 'One text from before runs' : `${count} texts from before run`;
  return `${them} in ${name} as a text, which is no blueprint and is not listed here: Activity shows what each is doing.`;
}
