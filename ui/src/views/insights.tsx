// A project's Insights (card 864): one screen, in plain words, saying what an
// insight table is and adding one in four steps. Opened from the Insights
// line of the project's side panel, which its setup or its New… puts there
// (`std/insights`). Nothing here is kept but by the daemon: a starting point
// chosen is set as a pipeline that fills a table (`PUT /fills/<project>`),
// the key is made for its topic and nothing else (`POST /credentials`) and
// shown once, and the line is put together from both (`insights.ts`). The
// table is made as its pipeline starts, and comes in here with its first row,
// as the project's rows are written: nothing is polled.

import { useEffect, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import { FILLS_TABLE, readFills } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { blank, exampleOf, fieldsOf, lineOf, scriptOf, startedFrom, STARTS, topicOf } from '../insights.ts';
import { showAbout } from '../aboutshown.ts';
import { attempt, collections, meta, openTab, projects, refreshCollections } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { onClipboard } from './codeblock.tsx';
import { tableTab } from './relation.tsx';
import { openTelemetrySettings } from './telemetry.tsx';
import builds from '../../../examples/insights/build-times.toml';
import deployments from '../../../examples/insights/deployments.toml';
import trains from '../../../examples/insights/merge-trains.toml';

/** Each starting point's contract, from the insights example: none for a blank one. */
const CONTRACTS: Record<string, string> = { 'build-times': builds, deployments, 'merge-trains': trains };

/** What has been done of adding one: the table set and its topic, and the key once it is made. */
interface Adding {
  table: string;
  title: string;
  topic: string;
  contract: string;
  key: string | null;
}

export function InsightsView({ project }: { project: string }) {
  const name = projects.value.find((one) => one.id === project)?.name ?? project;
  const [fills, setFills] = useState<Fill[] | null>(null);
  const [chosen, setChosen] = useState('build-times');
  const [called, setCalled] = useState('');
  const [adding, setAdding] = useState<Adding | null>(null);
  const [rows, setRows] = useState(0);
  const [copied, setCopied] = useState('');
  const read = () => void readFills(project).then(setFills, () => setFills([]));
  useEffect(read, [project]);
  // A row of the table being added, as it arrives; and the project's pipelines (rows of its `fills`) read again as one
  // is set or changed.
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => {
    if (event.data?.project !== project) return;
    if (event.data?.collection === FILLS_TABLE) read();
    if (event.topic === 'record.created' && adding !== null && event.data?.collection === adding.table) setRows((was) => was + 1);
  }, [project, adding?.table]);
  const start = STARTS.find((one) => one.id === chosen) ?? STARTS[0]!;
  const title = (called.trim() || (start.id === 'blank' ? '' : start.title)).trim();
  const tableShown = (table: string) => (collections.value[project] ?? []).some((one) => one.name === table);
  const events = (fills ?? []).filter((one) => one.contract?.source.kind === 'event');

  const set = async () => {
    const there = (collections.value[project] ?? []).map((one) => one.name);
    const contract = start.id === 'blank' ? blank(title) : startedFrom(CONTRACTS[start.id] ?? '', title, there);
    const done = await attempt(() => call('PUT', `/fills/${encodeURIComponent(project)}`, { contract }));
    if (done === undefined) return;
    const table = /^fills = "([^"]*)"/m.exec(contract)?.[1] ?? '';
    setRows(0);
    setAdding({ table, title, topic: topicOf(contract), contract, key: null });
    void refreshCollections(project);
    read();
  };
  const makeKey = async () => {
    if (!adding) return;
    const made = await attempt(() => call<{ token: string }>('POST', '/credentials', { name: `${adding.table}-script`, scopes: [`emit:${adding.topic}`] }));
    if (made) setAdding({ ...adding, key: made.token });
  };
  const today = new Date().toISOString().slice(0, 10);
  const line = adding?.key ? lineOf(meta.value?.cli ?? '', meta.value?.token_var ?? '', adding.key, adding.topic, exampleOf(fieldsOf(adding.contract), today), scriptOf(adding.topic)) : '';
  const copy = (text: string, what: string) => void onClipboard(text).then(() => setCopied(what), () => setCopied(''));

  return (
    <div class="insights-page">
      <div class="view-head">
        {/* No switch here (card 1100): the ready-made Builds, Test runs and Deploys are New on its Pipelines page, Telemetry in its Settings (card 1191). */}
        <h1 class="grow truncate">{name} insights</h1>
      </div>
      <div class="view-body insights-body">
        <section class="insights-lead">
          <p>
            An insight table keeps a row for each thing your own scripts say happened: a build ran, a release went out, a test
            suite finished. Nobody types into it. A script runs one line, and a pipeline turns what it says into a row.
          </p>
          <p class="faint insights-ready">
            Ready-made Builds, Test runs and Deploys, filled from what measure says, are offered by New on the project's{' '}
            <button type="button" class="ghost link insights-pipelines" onClick={() => openTab({ kind: 'pipelines', project })}>
              Pipelines
            </button>
            , and Telemetry from an application is set up in its{' '}
            <button type="button" class="ghost link insights-telemetry" onClick={() => openTelemetrySettings(project)}>
              Settings
            </button>
            .
          </p>
          <p class="faint">
            The whole of it is in the guide{' '}
            <button type="button" class="ghost link insights-guide" onClick={() => showAbout('docs/recording')}>
              Recording what happens around the factory
            </button>
            .
          </p>
        </section>

        {events.length > 0 && (
          <section class="insights-tables" aria-label="Its insight tables">
            <h2>Its insight tables</h2>
            <ul>
              {events.map((one) => (
                <li key={one.id}>
                  <button type="button" class="ghost link" onClick={() => one.contract && openTab(tableTab(project, one.contract.fills))}>
                    {one.name}
                  </button>
                  <span class="faint"> from {one.contract?.source.topic}</span>
                </li>
              ))}
            </ul>
          </section>
        )}

        <section class="insights-add" aria-label="Add one">
          <h2>Add one</h2>
          <ol class="insights-steps">
            <li data-step="start">
              <strong>Pick a starting point.</strong>
              <div class="insights-starts" role="radiogroup" aria-label="Starting point">
                {STARTS.map((one) => (
                  <label key={one.id} class={chosen === one.id ? 'insights-start chosen' : 'insights-start'}>
                    <input type="radio" name="insights-start" checked={chosen === one.id} disabled={adding !== null} onChange={() => (setChosen(one.id), setCalled(''))} />
                    <span>
                      <strong>{one.title}</strong>
                      <span class="faint">{one.says}</span>
                    </span>
                  </label>
                ))}
              </div>
              <label class="insights-name">
                <span class="faint">Called</span>
                <input type="text" value={called} placeholder={start.id === 'blank' ? 'Test runs' : start.title} disabled={adding !== null} onInput={(event) => setCalled(event.currentTarget.value)} />
              </label>
              {!adding && (
                <button type="button" class="primary insights-set" disabled={title === ''} onClick={() => void set()}>
                  Use it
                </button>
              )}
              {adding && <p class="faint insights-done">{adding.title} is set: its pipeline hears {adding.topic}.</p>}
              {/* Where its pipeline could not start, what it said, in its words. */}
              {adding && failedOf(fills, adding.table) && <p class="error insights-failed">{failedOf(fills, adding.table)}</p>}
            </li>
            <li data-step="key" aria-disabled={adding === null}>
              <strong>Make the key your script says it with.</strong>
              <span class="faint"> It can say {adding?.topic || 'that one thing'} and nothing else.</span>
              {adding && !adding.key && (
                <button type="button" class="insights-key" onClick={() => void makeKey()}>
                  Make the key
                </button>
              )}
              {adding?.key && (
                <p class="insights-shown">
                  <code class="insights-token">{adding.key}</code>
                  <button type="button" class="ghost insights-copy-key" onClick={() => copy(adding.key!, 'key')}>
                    {copied === 'key' ? 'Copied' : 'Copy'}
                  </button>
                  <span class="faint">Shown once: keep it where your script runs.</span>
                </p>
              )}
            </li>
            <li data-step="line" aria-disabled={!adding?.key}>
              <strong>Copy the line your script runs.</strong>
              {line && (
                <p class="insights-shown">
                  <code class="insights-line">{line}</code>
                  <button type="button" class="ghost insights-copy-line" onClick={() => copy(line, 'line')}>
                    {copied === 'line' ? 'Copied' : 'Copy'}
                  </button>
                </p>
              )}
            </li>
            <li data-step="see" aria-disabled={!adding?.key}>
              <strong>Run it, and see the table.</strong>
              {adding && (
                <p class="insights-seen">
                  {rows === 0 ? (
                    <span class="faint">Waiting for its first row… </span>
                  ) : (
                    <span>
                      {rows === 1 ? 'Its first row is in.' : `${rows} rows are in.`}{' '}
                    </span>
                  )}
                  {tableShown(adding.table) && (
                    <button type="button" class="ghost link insights-open" onClick={() => openTab(tableTab(project, adding.table))}>
                      Open {adding.title}
                    </button>
                  )}
                </p>
              )}
            </li>
          </ol>
          {adding?.key && (
            <button type="button" class="ghost insights-again" onClick={() => (setAdding(null), setCalled(''), setCopied(''))}>
              Add another
            </button>
          )}
        </section>
      </div>
    </div>
  );
}

/** What the pipeline that fills `table` said as it failed, where it did. */
function failedOf(fills: Fill[] | null, table: string): string {
  const one = (fills ?? []).find((fill) => fill.contract?.fills === table);
  return one && !one.runs && one.says ? one.says : '';
}

/** Adds a project's Insights line, from its New…: `std/insights` applied for it, and the guide opened. */
export async function addInsights(project: string): Promise<void> {
  const done = await attempt(() => api.apply({ project, blueprint: 'std/insights', wait: true }));
  if (done !== undefined) openTab({ kind: 'insights', project });
}
