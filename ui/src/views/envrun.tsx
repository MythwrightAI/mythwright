// An environment's Source and builder, in its drawer (`envdrawer.tsx`):
// where the code comes from (a branch of the project's repository, chosen
// from the app's own list with what it last ran chosen first, and Fetch,
// which asks the remotes what they have now), the builder that builds and
// runs it (a blueprint of the project's that takes a branch, chosen from
// those there are, or made with New…: `envbuilder.tsx`), what Run would do
// in words, Run, and the run Run started as it goes, drawn as a run's steps
// are drawn everywhere (`RunDetail`), each by what it says of itself where
// the run is of the text its instance has, with what it gave out once it
// is over. What is worked out is `envrun.ts` and `envbuilders.ts`.
//
// Nothing here polls: the branches are read as the drawer opens and when
// somebody fetches, the builders as the drawer opens and as a blueprint is
// loaded, the environment as anything is said of it (`envsheld.ts`), and
// the run as it says things (`RunDetail`, which reads again where the
// stream says it fell behind).

import { useEffect, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { Run } from '../api.ts';
import { type Branches, chosen, gave, mayRun, runClosed, short } from '../envrun.ts';
import { readEnvironments } from '../envsheld.ts';
import { type Environment, mayOf } from '../projectenvs.ts';
import type { Drawn } from '../runsaid.ts';
import { me, toast } from '../store.ts';
import { ago } from '../util.ts';
import { at } from './envdrawer.tsx';
import { useKept } from './returned.tsx';
import { RunDetail } from './run.tsx';
import { BranchPick } from './branchpick.tsx';
import { BuilderPick, NewBuilder, useBuilders } from './envbuilder.tsx';
import { chosenOf, runSaid } from '../envbuilders.ts';

/** Where a project's branches are asked for. */
const branchesOf = (project: string) => `/projects/${encodeURIComponent(project)}/branches`;

export function Loaded({ project, environment }: { project: string; environment: Environment }) {
  const scopes = me.value?.principal.scopes ?? [];
  const may = mayOf(scopes);
  const can = mayRun(scopes);
  const base = at(project, environment.name);
  const again = () => void readEnvironments(project);
  const [branches, setBranches] = useKept<Branches | null>(`env-branches:${project}`, null);
  const [picked, setPicked] = useKept(`env-branch:${project}/${environment.name}`, '');
  const [builders, readBuilders] = useBuilders(project);
  const [making, setMaking] = useState(false);
  const [busy, setBusy] = useState<'run' | 'fetch' | null>(null);
  const [step, setStep] = useKept<string | null>(`env-step:${project}/${environment.name}`, null);
  const [drawn, setDrawn] = useState<Drawn | null>(null);
  const ran = environment.ran ?? null;

  // The branches, read once as the drawer opens: they change by git, which says nothing, and are read again when somebody fetches.
  useEffect(() => {
    void call<Branches>('GET', branchesOf(project))
      .then(setBranches)
      .catch((err) => setBranches({ repository: false, branches: [], said: err instanceof Error ? err.message : String(err) }));
  }, [project]);

  // The text the run is of, so that its steps are said by what each says of itself.
  useEffect(() => {
    setDrawn(null);
    if (!ran?.instance) return;
    void api
      .instance(ran.instance)
      .then((detail) => setDrawn({ graph: detail.graph, revision: detail.instance.revision }))
      .catch(() => {});
  }, [ran?.instance]);

  const listed = branches?.branches ?? [];
  const branch = chosen(listed, picked, ran);
  const builder = chosenOf(environment.deploy, builders?.builders ?? null);
  const closed = runClosed({ deploy: environment.deploy, missing: builder.kind === 'missing', branches, branch, may: can.run });

  const sendBuilder = async (name: string | null) => {
    if (name === (environment.deploy ?? null)) return;
    try {
      await call('PUT', `${base}/deploy`, { blueprint: name });
      again();
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    }
  };
  const fetch = async () => {
    setBusy('fetch');
    try {
      const fetched = await call<Branches & { said: string }>('POST', `${branchesOf(project)}/fetch`, {});
      setBranches({ repository: true, remotes: fetched.remotes, branches: fetched.branches });
      toast(fetched.said);
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(null);
    }
  };
  const run = async () => {
    setBusy('run');
    try {
      await call('POST', `${base}/run`, { branch });
      setStep(null);
      toast(`${environment.name} is being loaded from ${branch}.`);
      again();
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(null);
    }
  };

  return (
    <section class="envs-part envs-loaded" data-loaded>
      <h3>Source and builder</h3>
      <div class="envs-field envs-source" data-source>
        <span>Source</span>
        <div class="envs-branch">
          {listed.length > 0 ? (
            // The app's own list, kept inside the window, a line a branch over its commit and subject (`branchpick.tsx`).
            <BranchPick branches={listed} value={branch} onPick={setPicked} />
          ) : (
            <span class="faint">{branches?.said ?? (branches ? 'The repository has no branch yet.' : 'Reading the branches…')}</span>
          )}
          {can.fetch && (branches?.remotes?.length ?? 0) > 0 && (
            <button type="button" disabled={busy !== null} onClick={() => void fetch()}>
              {busy === 'fetch' ? 'Fetching…' : 'Fetch'}
            </button>
          )}
        </div>
        <span class="faint">A branch of the resource group's repository: its own, or a remote's once fetched.</span>
      </div>
      <div class="envs-field envs-builder" data-builder={builder.kind}>
        <span>Builder</span>
        <div class="envs-builder-row">
          <BuilderPick builders={builders} chosen={builder} may={may.change} onPick={(name) => void sendBuilder(name)} />
          {may.change && can.run && builders && (
            <button type="button" aria-expanded={making} onClick={() => setMaking(!making)}>
              New…
            </button>
          )}
        </div>
        <span class="faint">How it is built and run: a blueprint of the resource group's that takes the branch.</span>
      </div>
      {making && builders && (
        <NewBuilder
          project={project}
          environment={environment.name}
          builders={builders}
          onClose={() => setMaking(false)}
          onMade={() => {
            setMaking(false);
            readBuilders();
            again();
          }}
        />
      )}
      <div class="envs-run-row">
        <button type="button" disabled={closed !== null || busy !== null} aria-describedby="envs-run-said" onClick={() => void run()}>
          {busy === 'run' ? 'Running…' : 'Run'}
        </button>
        <p class="faint" id="envs-run-said" data-run-said>
          {builder.kind === 'there' && closed ? closed : runSaid(builder, branch)}
        </p>
      </div>
      {ran ? (
        <div class="envs-ran" data-run={ran.run ?? ''}>
          <p class="muted">
            Last run of {ran.blueprint}: <strong>{ran.branch}</strong>
            {ran.commit && (
              <>
                {' '}
                at <code>{short(ran.commit)}</code>
              </>
            )}
            , {ago(ran.at)}, by {ran.by_name}
          </p>
          {ran.run ? <RunDetail id={ran.run} step={step} onStep={setStep} drawn={drawn} foot={(read) => <GaveOut run={read} />} /> : <p class="faint">It began no run.</p>}
        </div>
      ) : (
        <p class="faint">It has not been run yet.</p>
      )}
    </section>
  );
}

/** What a run gave out once it is over: each by name, an address of the web a link that opens in a tab of its own. */
function GaveOut({ run }: { run: Run }) {
  const things = run.status === 'running' ? [] : gave(run.outputs);
  if (things.length === 0) return null;
  return (
    <dl class="envs-gave">
      {things.map((thing) => (
        <div key={thing.name} class="envs-gave-one" data-gave={thing.name}>
          <dt>{thing.name}</dt>
          <dd>
            {thing.href ? (
              <a href={thing.href} target="_blank" rel="noopener noreferrer">
                {thing.text}
              </a>
            ) : (
              <code>{thing.text}</code>
            )}
          </dd>
        </div>
      ))}
    </dl>
  );
}
