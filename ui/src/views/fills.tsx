// A project's pipelines that fill a table, as its Pipelines page draws
// them (`fills.ts`): each a card with what it fills and whether it is on,
// its four steps (Source, Reads, Shapes, Writes), each with what it came to
// today and a step that failed in red with why, and Pause or Resume, Sync
// now where the source is pulled from, Edit (its contract, as TOML,
// checked as it is saved), Runs (its rounds) and Diff › (what a round
// wrote: rows added, changed with each field's was and now, and removed,
// each with Restore where it is in the Trash). Read once, and again as a
// round of one ends or a row of the project's `fills` changes, never on a
// timer (`useFills`).

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { ApiError, call } from '../api.ts';
import { coalesce } from '../events.ts';
import { FILLS_TABLE, NEW_CONTRACT, diffOf, diffRound, once, readFills, roundWords, stepsOf, syncs } from '../fills.ts';
import type { Diff, Fill, Round, Said } from '../fills.ts';
import { restore } from '../trash.ts';
import { attempt, drawer, toast } from '../store.ts';
import type { Drawer } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { ago, classes } from '../util.ts';
import { pressedIn } from './backline.tsx';
import { placeFrom, placing } from './sametab.tsx';

/** A project's pipelines that fill, read as the page is drawn and again as one of their rounds ends or their rows change. */
export function useFills(project: string): Fill[] | null {
  const [fills, setFills] = useState<Fill[] | null>(null);
  const read = useMemo(() => coalesce(() => void readFills(project).then(setFills, () => setFills([])), 120), [project]);
  useEffect(read, [read]);
  const ours = (instance: string | null | undefined) => !!instance && (fills ?? []).some((one) => one.instance === instance);
  useEvents('run.finished', (event) => ours(event.source?.instance) && read(), [read, fills], read);
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === FILLS_TABLE && read(), [read, project]);
  return fills;
}

function open(title: string, body: () => ComponentChildren): Drawer {
  const mine: Drawer = { title, body };
  drawer.value = mine;
  return mine;
}

/** One pipeline that fills a table, with its steps and what can be done with it. */
export function FillCard({ project, fill, current }: { project: string; fill: Fill; current: boolean }) {
  const [busy, setBusy] = useState(false);
  const now = Date.now();
  const steps = stepsOf(fill, (at) => ago(at, now));
  const switched = async () => {
    setBusy(true);
    await attempt(() => call('PUT', `/fills/${encodeURIComponent(project)}/${encodeURIComponent(fill.name)}/on`, { on: !fill.on }));
    setBusy(false);
  };
  const round = diffRound(fill);
  return (
    <li class={classes('pipeline-card', current && 'current')} data-fill={fill.name} aria-current={current || undefined}>
      <div class="pipeline-card-head">
        <span class="pipeline-name">{fill.name}</span>
        <span class="faint pipeline-fills">fills {fill.contract?.fills ?? '?'}</span>
        {once(fill) ? (
          <span class="pipeline-state" data-state="once">
            Once
          </span>
        ) : (
          <span class={classes('pipeline-state', !fill.on && 'paused')} data-state={fill.on ? 'on' : 'paused'}>
            {fill.on ? 'On' : 'Paused'}
          </span>
        )}
        <span class="pipeline-acts">
          {!once(fill) && (
            <button type="button" class="ghost" disabled={busy} onClick={() => void switched()}>
              {fill.on ? 'Pause' : 'Resume'}
            </button>
          )}
          {syncs(fill) && (
            <button type="button" class="ghost" disabled>
              Sync now
            </button>
          )}
          {!once(fill) && (
            <button type="button" class="ghost" onClick={() => editContract(project, fill.name)}>
              Edit
            </button>
          )}
          <button
            type="button"
            class="ghost"
            onClick={() => {
              // Its rounds' runs are opened from the drawer as from the page it was opened over: along its path, where it is shown in a table's place.
              const within = pressedIn('.view')?.getAttribute('data-tab');
              open(`Runs of ${fill.name}`, () => <Rounds fill={fill} within={within} />);
            }}
          >
            Runs
          </button>
        </span>
      </div>
      <ol class="pipeline-steps">
        {steps.map((step) => (
          <li key={step.n} class={classes('pipeline-step', step.failed && 'failed')} data-step={step.name}>
            <span class="pipeline-step-n">{step.n}</span>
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
    </li>
  );
}

/** A pipeline's rounds, the latest first, each opening its diff or its run: in the place of `within` where that is shown in a table's place. */
function Rounds({ fill, within }: { fill: Fill; within: string | null | undefined }) {
  if (fill.rounds.length === 0) return <p class="faint">No rounds yet: nothing it hears has been said since it was set.</p>;
  return (
    <ul class="pipeline-rounds">
      {fill.rounds.map((round) => (
        <li key={round.run} class={classes('pipeline-round', round.status === 'failed' && 'failed')}>
          <span class="faint">{ago(round.at)}</span>
          <span class="pipeline-round-words">{roundWords(round)}</span>
          <button type="button" class="link" onClick={() => showDiff(fill.name, round)}>
            Diff ›
          </button>
          <button type="button" class="link" {...placing({ kind: 'run', id: round.run })} onClick={() => placeFrom({ kind: 'run', id: round.run }, within)}>
            Run ›
          </button>
        </li>
      ))}
    </ul>
  );
}

function showDiff(name: string, round: Round): void {
  open(`What ${name} wrote, ${ago(round.at)}`, () => <RoundDiff round={round} />);
}

/** What one round wrote, read from its run. */
function RoundDiff({ round }: { round: Round }) {
  const [diff, setDiff] = useState<Diff | null>(null);
  useEffect(() => {
    void call<{ outputs?: Said }>('GET', `/runs/${encodeURIComponent(round.run)}`).then((run) => setDiff(diffOf(run.outputs)), () => setDiff(diffOf(null)));
  }, [round.run]);
  if (!diff) return <p class="faint">Reading what it wrote</p>;
  return <DiffView diff={diff} failed={round.status === 'failed' ? (round.error ?? 'It did not end well.') : ''} />;
}

export function DiffView({ diff, failed }: { diff: Diff; failed: string }) {
  const [restored, setRestored] = useState<string[]>([]);
  const nothing = !failed && !diff.none && diff.added.length + diff.changed.length + diff.removed.length === 0;
  return (
    <div class="round-diff">
      {failed && <p class="pipeline-step-why">{failed}</p>}
      {diff.none && <p class="faint">Nothing written: {diff.none}.</p>}
      {nothing && <p class="faint">{diff.unkept ? 'This pipeline keeps no history, so only its counts are kept.' : 'Nothing changed.'}</p>}
      {diff.added.map((row) => (
        <section key={row.id} class="diff-row added" data-diff="added">
          <h4>Added {row.id}</h4>
          <dl>
            {row.fields.map((field) => (
              <div key={field.name}>
                <dt>{field.name}</dt>
                <dd>{field.value}</dd>
              </div>
            ))}
          </dl>
        </section>
      ))}
      {diff.changed.map((row) => (
        <section key={row.id} class="diff-row changed" data-diff="changed">
          <h4>Changed {row.id}</h4>
          <dl>
            {row.fields.map((field) => (
              <div key={field.name}>
                <dt>{field.name}</dt>
                <dd>
                  <span class="diff-was">{field.was}</span> → <span class="diff-now">{field.now}</span>
                </dd>
              </div>
            ))}
          </dl>
        </section>
      ))}
      {diff.removed.map((row) => (
        <section key={row.id} class="diff-row removed" data-diff="removed">
          <h4>Removed {row.id}</h4>
          {row.trash && !restored.includes(row.id) && (
            <button type="button" class="ghost" onClick={() => void attempt(() => restore(row.trash!)).then((done) => done !== undefined && setRestored([...restored, row.id]))}>
              Restore
            </button>
          )}
        </section>
      ))}
      {diff.refused.length > 0 && (
        <section class="diff-row refused" data-diff="refused">
          <h4>Left out</h4>
          <dl>
            {diff.refused.map((one, at) => (
              <div key={at}>
                <dt>{one.field}</dt>
                <dd>{one.why}</dd>
              </div>
            ))}
          </dl>
        </section>
      )}
    </div>
  );
}

/** Opens a pipeline's contract to edit, as TOML; or a new one where `name` is nothing. */
export function editContract(project: string, name: string | null): void {
  const mine = open(name ? `Edit ${name}` : 'New pipeline that fills a table', () => <ContractForm project={project} name={name} onDone={() => drawer.value === mine && (drawer.value = null)} />);
}

function ContractForm({ project, name, onDone }: { project: string; name: string | null; onDone: () => void }) {
  const [text, setText] = useState<string | null>(name ? null : NEW_CONTRACT);
  const [version, setVersion] = useState(0);
  const [wrong, setWrong] = useState('');
  const [saving, setSaving] = useState(false);
  useEffect(() => {
    if (!name) return;
    void call<{ text?: string; version?: number }>('GET', `/fills/${encodeURIComponent(project)}/${encodeURIComponent(name)}`).then(
      (one) => (setText(one.text ?? ''), setVersion(one.version ?? 0)),
      (err) => setWrong(err instanceof Error ? err.message : String(err)),
    );
  }, [project, name]);
  const save = async () => {
    setSaving(true);
    setWrong('');
    try {
      await call('PUT', `/fills/${encodeURIComponent(project)}`, { contract: text ?? '' });
      toast(name ? `${name} is set: its next version.` : 'The pipeline is set.');
      onDone();
    } catch (err) {
      setWrong(err instanceof ApiError || err instanceof Error ? err.message : String(err));
    }
    setSaving(false);
  };
  if (text === null) return <p class="faint">{wrong || 'Reading its contract'}</p>;
  return (
    <div class="contract-form stack">
      <p class="faint">
        {name ? `Version ${version}. ` : ''}Where its rows come from, when, and what each field is made of. It is checked as it is saved; `mw help pipeline` says every part.
      </p>
      <textarea class="contract-text" aria-label="Contract" spellcheck={false} rows={22} value={text} onInput={(event) => setText(event.currentTarget.value)} />
      {wrong && (
        <p class="pipeline-step-why" role="alert">
          {wrong}
        </p>
      )}
      <div class="row">
        <button type="button" class="primary" disabled={saving} onClick={() => void save()}>
          {saving ? 'Saving' : 'Save'}
        </button>
        <button type="button" class="ghost" onClick={onDone}>
          Cancel
        </button>
      </div>
    </div>
  );
}
