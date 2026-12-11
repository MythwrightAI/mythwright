// A pipeline's details, opened in the drawer by the gear of its row's Actions on the Pipelines page (card 1100; the
// owner, 2026-12-07: "leave the open button in that column but also add an action for the details (maybe just a gear
// icon)"). The row's Open, in its Name column, opens the pipeline as it runs (`pipelinedrawer.tsx`: its steps, Runs and
// Run); its details are what it is set to: its settings, one a line, and its contract as it is kept, with Edit. One of
// the ready-made ones says so with what can be done with all of it together: Builds, Test runs and Deploys taken away
// (paused, their rows kept); Spans, Metrics and Logs link to Telemetry in the project's Settings, where they are set up
// (`TelemetryLink`, card 1191).
//
// It is drawn from what the Pipelines page last read (`pipelinesNow`), which it reads again as a row of the project's
// `fills` changes; the contract's text is read once as it opens, and again as its version moves.

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { worn } from '../clock.ts';
import { keptInSync, once, saidBy, whenWords } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { rowIdOf } from '../pipelinerows.ts';
import type { Running } from '../pipelinerows.ts';
import { attempt, drawer, openTab, toast } from '../store.ts';
import type { Drawer } from '../store.ts';
import { showConnect } from './connect.tsx';
import { editContract } from './fills.tsx';
import { MEASURING, switchMeasuring } from './measuring.tsx';
import { pipelinesNow } from './pipelinedrawer.tsx';
import { tableTab } from './relation.tsx';
import { signs } from './signs.tsx';
import { TelemetryLink } from './telemetry.tsx';

/** Opens the details of the pipeline whose row is `id` in the drawer. */
export function openDetails(project: string, id: string, title: string): void {
  if (id.startsWith('connect:')) return showConnect(id.slice('connect:'.length));
  const mine: Drawer = { title: `Details of ${title}`, body: () => <Details project={project} id={id} /> };
  drawer.value = mine;
}

function Details({ project, id }: { project: string; id: string }) {
  const now = pipelinesNow.value;
  if (!now || now.project !== project) return <p class="faint">Reading the pipeline</p>;
  const fill = now.fills.find((one) => rowIdOf('fill', one.name) === id);
  if (fill) return <FillDetails project={project} fill={fill} called={now.called} ready={now.ready?.(fill.name) ?? null} />;
  const running = now.running.find((one) => rowIdOf('runs', one.name) === id);
  if (running) return <RunsDetails one={running} />;
  return <p class="faint">This pipeline is no longer here.</p>;
}

/** A line of the settings: its name and what it is set to. */
function Line({ name, children }: { name: string; children: ComponentChildren }) {
  return (
    <div class="pipeline-detail" data-detail={name}>
      <dt>{name}</dt>
      <dd>{children}</dd>
    </div>
  );
}

/** What deleting a row does, as the contract says it: to the Trash, or kept. */
const DELETES: Record<string, string> = { trash: 'Rows it no longer has go to the Trash', keep: 'Rows it no longer has are kept' };
/** Who approves what it writes, as the contract says. */
const APPROVES: Record<string, string> = { shape: 'Its shape, once, as each version is set', every: 'Every round, by whoever asked for it' };

function FillDetails({ project, fill, called, ready }: { project: string; fill: Fill; called: (table: string) => string; ready: 'measuring' | 'telemetry' | null }) {
  const [text, setText] = useState<string | null>(null);
  useEffect(() => {
    void call<{ text?: string }>('GET', `/fills/${encodeURIComponent(project)}/${encodeURIComponent(fill.name)}`).then(
      (one) => setText(one.text ?? ''),
      (err) => setText(`# ${err instanceof Error ? err.message : String(err)}`),
    );
  }, [project, fill.name, fill.version]);
  const contract = fill.contract;
  const source = contract?.source;
  const said = saidBy(fill.steps.source.from);
  const sync = contract?.sync;
  return (
    <div class="pipeline-about pipeline-details stack" data-fill={fill.name}>
      {ready === 'measuring' && <MeasuringPart project={project} />}
      {ready === 'telemetry' && <TelemetryLink project={project} />}
      <section class="stack" aria-label="Settings">
        <h3>Settings</h3>
        <dl class="pipeline-details-lines">
          <Line name="State">{once(fill) ? 'Connected once' : fill.on ? 'On' : 'Paused'}</Line>
          <Line name="Fills">
            {contract?.fills ? (
              <button type="button" class="link" onClick={() => openTab(tableTab(project, contract.fills))}>
                {called(contract.fills)} ›
              </button>
            ) : (
              <span class="faint">a table its contract does not say</span>
            )}
          </Line>
          <Line name="Source">
            {source?.kind === 'file' ? `The file ${source.path ?? ''}${source.format ? ` (${source.format})` : ''}` : `The event ${source?.topic ?? source?.path ?? '…'}`}
            {said && <span class="faint"> · last said by {said}</span>}
          </Line>
          <Line name="When">{keptInSync(fill) ? whenWords(sync?.when ?? '', worn.value.zone) : sync?.when === 'each' ? 'As each is said' : (sync?.when ?? '…')}</Line>
          {sync?.key && <Line name="Known by">{sync.key}</Line>}
          {sync?.approve && <Line name="Approved">{APPROVES[sync.approve] ?? sync.approve}</Line>}
          {sync?.deletes && <Line name="Deletes">{DELETES[sync.deletes] ?? sync.deletes}</Line>}
          <Line name="History">{sync?.history ? 'What each round wrote is kept' : 'Only how many rows each round wrote is kept'}</Line>
          {contract?.shape && <Line name="Shaped by">{contract.shape.blueprint}</Line>}
          <Line name="Fields">{(contract?.fields ?? []).map((one) => (one.from === one.to ? one.to : `${one.from} → ${one.to}`)).join(', ') || '…'}</Line>
          <Line name="Version">{fill.version}</Line>
        </dl>
      </section>
      <section class="stack" aria-label="Contract">
        <div class="row">
          <h3 class="grow">Contract</h3>
          {!once(fill) && (
            <button type="button" class="ghost pipeline-details-edit" onClick={() => editContract(project, fill.name)}>
              {signs.pencil()}
              Edit
            </button>
          )}
        </div>
        <pre class="pipeline-contract" aria-label="Its contract">{text ?? 'Reading its contract'}</pre>
      </section>
    </div>
  );
}

/** Builds, Test runs and Deploys, ready-made: taken away together, asked first, their rows kept. */
function MeasuringPart({ project }: { project: string }) {
  const [sure, setSure] = useState(false);
  const [busy, setBusy] = useState(false);
  const away = async () => {
    setBusy(true);
    const done = await attempt(() => switchMeasuring(project, false));
    setBusy(false);
    setSure(false);
    if (done) toast('Builds, Test runs and Deploys are paused, and the measuring key withdrawn. Their rows stay.');
  };
  return (
    <section class="pipeline-measuring stack" aria-label={MEASURING}>
      <h3>{MEASURING}</h3>
      <p class="faint">One of Builds, Test runs and Deploys, ready-made: each filled from what measure says of the project.</p>
      {!sure ? (
        <button type="button" class="pipeline-measuring-away" disabled={busy} onClick={() => setSure(true)}>
          Take them away…
        </button>
      ) : (
        <div class="pipeline-sure" role="alertdialog" aria-label="Take Builds, tests and deploys away">
          <p>Take Builds, Test runs and Deploys away? Their pipelines are paused and the measuring key withdrawn. The three tables and their rows stay.</p>
          <button type="button" class="danger pipeline-measuring-off" disabled={busy} onClick={() => void away()}>
            Take them away
          </button>
          <button type="button" class="ghost" onClick={() => setSure(false)}>
            Cancel
          </button>
        </div>
      )}
    </section>
  );
}

/** One that runs: its blueprint, what starts it and whether it is paused, as its triggers' rows say. */
function RunsDetails({ one }: { one: Running }) {
  return (
    <div class="pipeline-about pipeline-details stack" data-pipeline={one.name}>
      <section class="stack" aria-label="Settings">
        <h3>Settings</h3>
        <dl class="pipeline-details-lines">
          <Line name="State">{one.paused === null ? 'Run by hand' : one.paused ? 'Paused' : 'On'}</Line>
          <Line name="Runs">
            <code>{one.name}</code>
          </Line>
          <Line name="Starts">{one.starts.length > 0 ? one.starts.join('; ') : 'When somebody runs it'}</Line>
        </dl>
      </section>
    </div>
  );
}
