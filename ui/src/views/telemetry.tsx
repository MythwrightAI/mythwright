// A project's Telemetry (card 951 O5, `docs/design/otel.md` §6.4 and §6.5), set up in the project's Settings (card 1191;
// the owner, 2026-12-08: "telemetry shouldn't be set with new pipeline, it should be set from the settings icon"): the
// panel the gear of its Pipelines page opens beside it, at Telemetry, which the gear of the project's own page opens
// too (`openTelemetrySettings`). Its Spans, Metrics and Logs pipelines stay rows of the Pipelines page as any pipeline
// is (card 1100), their details linking here (`TelemetryLink`); the table's New does not offer it.
//
// Its head is one switch, labelled Telemetry, the client's own as flags and settings have (card 1196; the owner: "when
// toggling it don't make it a button, make it a switch toggle with label Telemetry"). Off, it says what switching on
// makes. Switched on, the answer's key is shown once in a box with Copy, with where to send and the lines an exporter is
// given; it is held only by this part, so once Done is pressed or the part is left it is never shown again, and the part
// says only that the key is out and since when. Switched off, it asks first, saying the key stops working at once, and
// stays on until that is answered. What the project's signals are held to, its service keys,
// redaction and captured exports are set here too. Read once and again as the stream says something changed (its key
// withdrawn, its setting set, its pipelines' rows, a window of its rows past their keep), never by asking on a timer.

import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { attempt, openTab, projectName } from '../store.ts';
import { tabKey } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { askTools } from '../tabletools.ts';
import { addresses, exporterLines, keptInEnvironment, levelOf, logsLeftOut, RATES, refused, SIGNALS } from '../telemetry.ts';
import type { Setting, Telemetry } from '../telemetry.ts';
import { keepSetting, readSettingWhole, readTelemetry, switchTelemetry } from '../telemetrycalls.ts';
import { Field, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { Broken, BrokenLines } from './broken.tsx';
import { onClipboard } from './codeblock.tsx';
import { telemetryHint } from './tabletelemetry.tsx';
import { NewTelemetryTable, openTelemetered } from './telemetrynew.tsx';
import { CapturedPart } from './telemetrycaptured.tsx';
import { RedactionPart } from './telemetryredaction.tsx';
import { KeepKeyIn } from './telemetrykept.tsx';
import { ServiceKeysPart } from './telemetrykeys.tsx';

/** What makes the project's telemetry read again: its key withdrawn, its setting set, its pipelines' rows changed. */
const HEARD = ['identity.key.revoked', 'otlp.set', 'project.fill.expired', 'record.created', 'record.updated'];

/** A project's telemetry, read as the page is drawn and again as the stream says it changed; `null` until read. */
export function useTelemetry(project: string): [Telemetry | null, (now: Telemetry) => void] {
  const [said, setSaid] = useState<Telemetry | null>(null);
  // Read again at each of its rows switched, the answers may come in another order: the last asked is what stands.
  const asked = useRef(0);
  const read = useCallback(() => {
    const mine = (asked.current += 1);
    void readTelemetry(project).then(
      (now) => mine === asked.current && setSaid(now),
      () => mine === asked.current && setSaid(null),
    );
  }, [project]);
  useEffect(read, [read]);
  useEvents(HEARD, (event) => (event.data?.project === project || event.topic === 'identity.key.revoked') && read(), [read, project], read);
  return [said, setSaid];
}

/** Switches it on or off as whoever presses, saying why where they may not; what it is then, with the key once where one was made. */
async function pressed(project: string, on: boolean): Promise<Telemetry | undefined> {
  return attempt(() => switchTelemetry(project, on));
}

/** Opens the Telemetry of a project's Settings: its Pipelines page, with the panel its gear opens at Telemetry. */
export function openTelemetrySettings(project: string): void {
  const tab: Tab = { kind: 'pipelines', project };
  askTools(tabKey(tab), 'telemetry');
  openTab(tab);
}

/**
 * Telemetry in the project's Settings (card 1191: the panel the gear of its Pipelines page opens, at Telemetry): its
 * switch (card 1196), off asked first; what it keeps; off, what switching on makes; switched on, the key shown once; on,
 * that the key is out, its service keys, what each signal may send, redaction and captured exports.
 */
export function TelemetrySettings({ project, said, onSaid }: { project: string; said: Telemetry | null; onSaid: (now: Telemetry) => void }) {
  // The key, as the answer that made it said it: held here alone, and gone with Done or with the part.
  const [token, setToken] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState('');
  // Switched off, and not yet said to be sure: the switch stays on until it is.
  const [sure, setSure] = useState(false);
  const origin = location.origin;
  if (!said) return <p class="faint telemetry-settings">Reading the project's telemetry</p>;
  const press = async (on: boolean) => {
    setBusy(true);
    const now = await pressed(project, on);
    setBusy(false);
    setSure(false);
    if (!now) return;
    setToken(on && now.token ? now.token : null);
    onSaid({ ...now, token: undefined });
  };
  const on = said.on || token !== null;
  const copy = (text: string, what: string) => void onClipboard(text).then(() => setCopied(what), () => setCopied(''));
  const lines = token ? exporterLines(origin, said.endpoint, token) : [];
  return (
    <section class="telemetry-settings telemetry-said stack" aria-label="Telemetry">
      <label class="telemetry-switch">
        <span class="grow">Telemetry</span>
        <input
          type="checkbox"
          role="switch"
          class="switch"
          aria-label="Telemetry"
          checked={on}
          disabled={busy || sure}
          onChange={(event) => {
            // Off is asked first: the switch stays as it is until that is answered.
            event.currentTarget.checked = on;
            if (on) setSure(true);
            else void press(true);
          }}
        />
      </label>
      {sure && (
        <div class="telemetry-sure" role="alertdialog" aria-label="Switch telemetry off">
          <p>
            Switch telemetry off? The key stops working at once, every service key with it, and anything sent with them after is refused. The three tables and their rows
            stay.
          </p>
          <button type="button" class="danger telemetry-off" disabled={busy} onClick={() => void press(false)}>
            Switch off
          </button>
          <button type="button" class="ghost" onClick={() => setSure(false)}>
            Cancel
          </button>
        </div>
      )}
      <p class="faint">
        Who may send this project's telemetry over OpenTelemetry, and how much: its key and service keys, where to send, what each signal may send, what
        is always masked first and what is captured. What each table keeps is set in that table's gear, at Telemetry.
      </p>
      {!said.on && !token && (
        <section class="telemetry-part" aria-label="Off">
          <p>
            Switching it on makes the tables Spans, Metrics and Logs, each filled by a pipeline of its own, and a key that may send this project's
            telemetry and nothing else. The key is shown once.{said.tables.some((one) => one.set) ? ' Their rows from before stay.' : ''}
          </p>
          <p class="faint telemetry-levels">{logsLeftOut('warn')} Any table may fill from it once it is on.</p>
        </section>
      )}
      {token && (
        <section class="telemetry-part telemetry-shown" aria-label="Its key">
          <Field label="Copy the key now: it is shown once, and only its hash is kept">
            <p class="telemetry-row">
              <code class="telemetry-token">{token}</code>
              <button type="button" class="ghost telemetry-copy-key" onClick={() => copy(token, 'key')}>
                {copied === 'key' ? 'Copied' : 'Copy'}
              </button>
            </p>
          </Field>
          <Field label="Send your OpenTelemetry here, over HTTP, with the key as a bearer token">
            <ul class="telemetry-addresses">
              {addresses(origin, said.endpoint).map((address, at) => (
                <li key={address}>
                  <span class="faint">{SIGNALS[at]?.called}</span>{' '}
                  <code class="telemetry-broken">
                    <Broken text={address} />
                  </code>
                </li>
              ))}
            </ul>
          </Field>
          <Field label="Or give an exporter these">
            <p class="telemetry-row">
              <code class="telemetry-lines telemetry-broken">
                <BrokenLines lines={lines} loose={token ?? undefined} />
              </code>
              <button type="button" class="ghost telemetry-copy-lines" onClick={() => copy(lines.join('\n'), 'lines')}>
                {copied === 'lines' ? 'Copied' : 'Copy'}
              </button>
            </p>
          </Field>
          <KeepKeyIn project={project} kept={keptInEnvironment(origin, said.endpoint, token)} />
          <p class="faint">Once Done is pressed the key is not shown again: only that it is out, and since when.</p>
          <button type="button" class="telemetry-done" onClick={() => setToken(null)}>
            Done
          </button>
        </section>
      )}
      {said.on && !token && <KeyPart said={said} />}
      {said.on && <TablesPart project={project} said={said} />}
      {said.on && <ServiceKeysPart project={project} said={said} onSaid={onSaid} />}
      {said.on && <SettingPart project={project} />}
      {said.on && <RedactionPart project={project} />}
      {said.on && <CapturedPart project={project} />}
    </section>
  );
}

/** What a row's details of Spans, Metrics or Logs say of their setup: a link to Telemetry in the project's Settings. */
export function TelemetryLink({ project }: { project: string }) {
  return (
    <section class="pipeline-telemetry stack" aria-label="Telemetry">
      <h3>Telemetry</h3>
      <p class="faint">
        One of Spans, Metrics and Logs, ready-made: filled from what an application sends over OpenTelemetry. Its key, service keys, what each
        signal may send, redaction and captured exports are set up in the project's Settings.
      </p>
      <button type="button" class="ghost link telemetry-settings-open" onClick={() => openTelemetrySettings(project)}>
        Telemetry in Settings ›
      </button>
    </section>
  );
}

/** That the key is out and since when; it is withdrawn by switching Telemetry off. */
function KeyPart({ said }: { said: Telemetry }) {
  return (
    <section class="telemetry-part" aria-label="On">
      <p class="telemetry-key">
        {said.key.out ? (
          <>
            The key <code>{said.key.name}</code> is out{said.key.made ? `, made ${ago(said.key.made)}` : ''}. It is not shown again: to give an
            application a new one, switch Telemetry off and on again here.
          </>
        ) : (
          <>No key is out: switch Telemetry off and on again here for one.</>
        )}
      </p>
    </section>
  );
}

/**
 * The tables that fill from the project's telemetry (card 1206, T7): each with its signal, what it keeps and for how
 * long, opening the table with its gear at Telemetry, where that is set; and New table from telemetry (T3).
 */
function TablesPart({ project, said }: { project: string; said: Telemetry }) {
  const [making, setMaking] = useState(false);
  const set = said.tables.filter((one) => one.set);
  return (
    <section class="telemetry-part telemetry-tables-part" aria-label="Tables that fill from it">
      <h3>Tables that fill from it</h3>
      <p class="faint">Each keeps what it is set to keep, in its own gear, at Telemetry: which services, a filter, its columns and for how long.</p>
      <ul class="telemetry-tables">
        {set.map((one) => (
          <li key={one.pipeline}>
            <span class="grow">
              <strong>{one.pipeline}</strong> <span class="faint">{telemetryHint(one)}</span>
              {!one.on && <span class="faint"> · paused</span>}
            </span>
            <button type="button" class="ghost link telemetry-table-open" aria-label={`Open ${one.pipeline}`} onClick={() => openTelemetered(project, one.table)}>
              Open
            </button>
          </li>
        ))}
      </ul>
      <button type="button" class="telemetry-table-new" onClick={() => setMaking(true)}>
        New table from telemetry
      </button>
      {making && <NewTelemetryTable project={project} called={projectName(project)} said={said} onClose={() => setMaking(false)} />}
    </section>
  );
}

/**
 * What the project's signals are held to, each number with its least and what it means, and how many tables may fill
 * from each; the least severe log kept as it comes, the lowest any of its logs tables asks (card 1206, T5); and the
 * project's own level, a floor no table goes under, shown only where it says one, with the way to let it go.
 */
function SettingPart({ project }: { project: string }) {
  const [kept, setKept] = useState<Setting | null>(null);
  const [floor, setFloor] = useState('WARN');
  const [said, setSaid] = useState<Record<string, string>>({});
  const read = useCallback(
    () =>
      void readSettingWhole(project).then(
        (whole) => {
          setKept(whole.setting);
          setFloor(whole.floor ?? 'WARN');
        },
        () => setKept(null),
      ),
    [project],
  );
  useEffect(read, [read]);
  useEvents(['otlp.set', 'record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && (event.topic === 'otlp.set' || event.data?.collection === 'fills') && read(), [read, project], read);
  if (!kept) return null;
  const text = (field: string) => said[field] ?? String(kept[field as keyof Setting]);
  const wrong = RATES.map((rate) => refused(rate.field, text(rate.field))).find((one) => one !== null) ?? null;
  const changed = RATES.some((rate) => text(rate.field) !== String(kept[rate.field]));
  const save = async () => {
    // Only what is changed here: the project's own level is let go of on its own, never set by saving the rates.
    const asked: Partial<Setting> = {};
    for (const rate of RATES) asked[rate.field] = Number(text(rate.field).trim());
    const now = await attempt(() => keepSetting(project, asked));
    if (now) (setKept(now), setSaid({}));
  };
  const letGo = async () => {
    const now = await attempt(() => keepSetting(project, { level: null }));
    if (now) setKept(now);
  };
  return (
    <section class="telemetry-part telemetry-setting" aria-label="What each signal may send">
      <h3>What each signal may send</h3>
      <p class="telemetry-levels">{logsLeftOut(floor) ?? `Logs are kept from ${levelOf(floor)} up.`} The least severe any logs table asks is what comes in.</p>
      {kept.level && (
        <p class="telemetry-level-own">
          This project keeps no log less severe than {levelOf(kept.level)}, whatever a table asks.{' '}
          <button type="button" class="ghost link telemetry-level-go" onClick={() => void letGo()}>
            Let each table say
          </button>
        </p>
      )}
      {RATES.map((rate) => (
        <Field key={rate.field} label={`${rate.label}, in ${rate.unit} (${rate.most ? `${rate.least} to ${rate.most}` : `at least ${rate.least.toLocaleString('en')}`})`}>
          <input
            type="text"
            inputMode="numeric"
            name={rate.field}
            value={text(rate.field)}
            onInput={(event) => setSaid({ ...said, [rate.field]: event.currentTarget.value })}
          />
          <span class="faint">{rate.says}</span>
        </Field>
      ))}
      {wrong && <p class="error telemetry-wrong">{wrong}</p>}
      <button type="button" class="telemetry-save" disabled={!changed || wrong !== null} onClick={() => void save()}>
        Save
      </button>
    </section>
  );
}
