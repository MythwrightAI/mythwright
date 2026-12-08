// A project's Telemetry (card 951 O5, `docs/design/otel.md` §6.4 and §6.5). Its Spans, Metrics and Logs pipelines are
// rows of the project's Pipelines page as any pipeline is (card 1100; the owner, 2026-12-07: "we should just see a table
// with actions"): switching it on is the table's New (`pipelinenew.tsx`), which opens this dialog, and its key and
// settings are a row's details (`pipelinedetails.tsx`, `TelemetryPart`). No page's head holds a button for it.
//
// Off, the dialog says what switching on makes. Switched on, the answer's key is shown once in a box with Copy, with
// where to send and the lines an exporter is given; it is held only by this dialog, so once the dialog is closed it is
// never shown again, and a row's details say only that the key is out and since when, with Withdraw, which switches
// it off after a confirmation that the key stops working at once. What the project's signals are held to is set
// there and here, each number with its least and a sentence. Read once and again as the stream says something
// changed (its key withdrawn, its setting set, its pipelines' rows, a window of its rows past their keep), never by
// asking on a timer.

import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { attempt, openTab } from '../store.ts';
import { addresses, exporterLines, LEVELS, levelOf, RATES, refused, SIGNALS } from '../telemetry.ts';
import type { Setting, Telemetry } from '../telemetry.ts';
import { keepSetting, readSetting, readTelemetry, switchTelemetry } from '../telemetrycalls.ts';
import { Field, Modal, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { onClipboard } from './codeblock.tsx';
import { tableTab } from './relation.tsx';
import { CapturedPart } from './telemetrycaptured.tsx';
import { RedactionPart } from './telemetryredaction.tsx';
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

/** The dialog the table's New opens: switching it on, and the key shown once. */
export function TelemetryDialog({ project, said, onSaid, onClose }: { project: string; said: Telemetry; onSaid: (now: Telemetry) => void; onClose: () => void }) {
  // The key, as the answer that made it said it: held here alone, and gone with the dialog.
  const [token, setToken] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState('');
  const origin = location.origin;
  const press = async (on: boolean) => {
    setBusy(true);
    const now = await pressed(project, on);
    setBusy(false);
    if (!now) return;
    setToken(on && now.token ? now.token : null);
    onSaid({ ...now, token: undefined });
  };
  const copy = (text: string, what: string) => void onClipboard(text).then(() => setCopied(what), () => setCopied(''));
  const lines = token ? exporterLines(origin, said.endpoint, token) : [];
  return (
    <Modal onClose={onClose} class="telemetry-dialog">
      <h2>Telemetry</h2>
      <p class="faint">
        Keep the spans, metrics and logs an application sends over OpenTelemetry as the tables Spans, Metrics and Logs of this project. A row
        not written for a week goes to the Trash, and from there after a day.
      </p>
      {!said.on && !token && (
        <section class="telemetry-part" aria-label="Off">
          <p>
            Switching it on sets the three pipelines that fill them and makes a key that may send this project's telemetry and nothing else. The
            key is shown once.
          </p>
          <button type="button" class="primary telemetry-on" disabled={busy} onClick={() => void press(true)}>
            Switch on
          </button>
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
                  <span class="faint">{SIGNALS[at]?.called}</span> <code>{address}</code>
                </li>
              ))}
            </ul>
          </Field>
          <Field label="Or give an exporter these">
            <p class="telemetry-row">
              <code class="telemetry-lines">{lines.join('\n')}</code>
              <button type="button" class="ghost telemetry-copy-lines" onClick={() => copy(lines.join('\n'), 'lines')}>
                {copied === 'lines' ? 'Copied' : 'Copy'}
              </button>
            </p>
          </Field>
          <p class="faint">Its key, its settings and Withdraw are in the details of its Spans, Metrics and Logs, from the gear of their rows.</p>
        </section>
      )}
      {said.on && !token && <KeyPart project={project} said={said} onSaid={onSaid} onGone={onClose} />}
      <div class="row end">
        <button type="button" class="ghost telemetry-close" onClick={onClose}>
          Done
        </button>
      </div>
    </Modal>
  );
}

/**
 * Telemetry in a row's details (the gear of its Spans, Metrics or Logs): that the key is out and since when, its
 * tables, Withdraw asked first, and what its signals are held to.
 */
export function TelemetryPart({ project }: { project: string }) {
  const [said, setSaid] = useTelemetry(project);
  if (!said) return null;
  return (
    <section class="telemetry-said stack" aria-label="Telemetry">
      <h3>Telemetry</h3>
      {said.on ? (
        <KeyPart project={project} said={said} onSaid={setSaid} />
      ) : (
        <p class="faint telemetry-key">Telemetry is off: its key was withdrawn, and its rows stay. The table's New switches it on again.</p>
      )}
      {said.on && <ServiceKeysPart project={project} said={said} onSaid={setSaid} />}
      {said.on && <SettingPart project={project} />}
      {said.on && <RedactionPart project={project} />}
      {said.on && <CapturedPart project={project} />}
    </section>
  );
}

/** That the key is out and since when, the tables, and Withdraw, asked first. */
function KeyPart({ project, said, onSaid, onGone }: { project: string; said: Telemetry; onSaid: (now: Telemetry) => void; onGone?: () => void }) {
  const [busy, setBusy] = useState(false);
  const [sure, setSure] = useState(false);
  const off = async () => {
    setBusy(true);
    const now = await pressed(project, false);
    setBusy(false);
    setSure(false);
    if (now) onSaid({ ...now, token: undefined });
  };
  return (
    <section class="telemetry-part" aria-label="On">
      <p class="telemetry-key">
        {said.key.out ? (
          <>
            The key <code>{said.key.name}</code> is out{said.key.made ? `, made ${ago(said.key.made)}` : ''}. It is not shown again: to give an
            application a new one, withdraw it and switch on again from the table's New.
          </>
        ) : (
          <>No key is out: withdraw and switch on again from the table's New for one.</>
        )}
      </p>
      <p class="telemetry-tables">
        {said.tables.map((one) => (
          <button key={one.table} type="button" class="ghost link" onClick={() => (onGone?.(), openTab(tableTab(project, one.table)))}>
            {one.pipeline}
          </button>
        ))}
      </p>
      {!sure ? (
        <button type="button" class="telemetry-withdraw" disabled={busy} onClick={() => setSure(true)}>
          Withdraw
        </button>
      ) : (
        <div class="telemetry-sure" role="alertdialog" aria-label="Switch telemetry off">
          <p>
            Switch telemetry off? The key stops working at once, every service key with it, and anything sent with them after is refused. The three tables and their rows
            stay.
          </p>
          <button type="button" class="danger telemetry-off" disabled={busy} onClick={() => void off()}>
            Switch off
          </button>
          <button type="button" class="ghost" onClick={() => setSure(false)}>
            Cancel
          </button>
        </div>
      )}
    </section>
  );
}

/** What the project's signals are held to, each number with its least and what it means. */
function SettingPart({ project }: { project: string }) {
  const [kept, setKept] = useState<Setting | null>(null);
  const [said, setSaid] = useState<Record<string, string>>({});
  const read = useCallback(() => void readSetting(project).then(setKept, () => setKept(null)), [project]);
  useEffect(read, [read]);
  useEvents(['otlp.set'], (event) => event.data?.project === project && read(), [read, project], read);
  if (!kept) return null;
  const text = (field: string) => said[field] ?? String(kept[field as keyof Setting]);
  const wrong = RATES.map((rate) => refused(rate.field, text(rate.field))).find((one) => one !== null) ?? null;
  const level = said.level ?? levelOf(kept.level);
  const changed = RATES.some((rate) => text(rate.field) !== String(kept[rate.field])) || level !== levelOf(kept.level);
  const save = async () => {
    const asked: Partial<Setting> = { level };
    for (const rate of RATES) asked[rate.field] = Number(text(rate.field).trim());
    const now = await attempt(() => keepSetting(project, asked));
    if (now) (setKept(now), setSaid({}));
  };
  return (
    <section class="telemetry-part telemetry-setting" aria-label="What each signal may send">
      <h3>What each signal may send</h3>
      {RATES.map((rate) => (
        <Field key={rate.field} label={`${rate.label}, in ${rate.unit} (at least ${rate.least.toLocaleString('en')})`}>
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
      <Field label="The least severe log kept">
        <select name="level" value={level} onChange={(event) => setSaid({ ...said, level: event.currentTarget.value })}>
          {LEVELS.map((one) => (
            <option key={one} value={one}>
              {one}
            </option>
          ))}
        </select>
        <span class="faint">A log less severe than this is left out as it comes, and never kept.</span>
      </Field>
      {wrong && <p class="error telemetry-wrong">{wrong}</p>}
      <button type="button" class="telemetry-save" disabled={!changed || wrong !== null} onClick={() => void save()}>
        Save
      </button>
    </section>
  );
}
