// A project's Telemetry (card 951 O5, `docs/design/otel.md` §6.4 and §6.5), beside where its insights are switched
// on (the head of its Pipelines page and of its Insights page): a button that says whether it is on and opens its
// settings in a dialog, as a Notion integration's are.
//
// Off, it says what switching on makes. Switched on, the answer's key is shown once in a box with Copy, with where to
// send and the lines an exporter is given; it is held only by this dialog, so once the dialog is closed it is never
// shown again, and the section says only that the key is out and since when, with Withdraw, which switches it off
// after a confirmation that the key stops working at once. What the project's signals are held to is set below, each
// number with its least and a sentence. Read once and again as the stream says something changed (its key withdrawn,
// its setting set, its pipelines' rows, a window of its rows past their keep), never by asking on a timer.

import { useCallback, useEffect, useState } from 'preact/hooks';
import { attempt, openTab } from '../store.ts';
import { addresses, exporterLines, LEVELS, levelOf, RATES, refused, SIGNALS } from '../telemetry.ts';
import type { Setting, Telemetry } from '../telemetry.ts';
import { keepSetting, readSetting, readTelemetry, switchTelemetry } from '../telemetrycalls.ts';
import { Field, Modal, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { onClipboard } from './codeblock.tsx';
import { tableTab } from './relation.tsx';

/** What makes the project's telemetry read again: its key withdrawn, its setting set, its pipelines' rows changed. */
const HEARD = ['identity.key.revoked', 'otlp.set', 'project.fill.expired', 'record.created', 'record.updated'];

/** The button in a project's page head: on or off, opening the dialog. */
export function TelemetryButton({ project }: { project: string }) {
  const [said, setSaid] = useState<Telemetry | null>(null);
  const [open, setOpen] = useState(false);
  const read = useCallback(() => void readTelemetry(project).then(setSaid, () => setSaid(null)), [project]);
  useEffect(read, [read]);
  useEvents(HEARD, (event) => (event.data?.project === project || event.topic === 'identity.key.revoked') && read(), [read, project], read);
  if (!said) return null;
  return (
    <>
      <button
        type="button"
        class="ghost telemetry-open"
        data-telemetry={said.on ? 'on' : 'off'}
        title={said.on ? 'Telemetry is on: its spans, metrics and logs are kept as tables' : 'Keep the OpenTelemetry an application sends as tables'}
        onClick={() => setOpen(true)}
      >
        <span class={said.on ? 'telemetry-dot on' : 'telemetry-dot'} aria-hidden="true" />
        Telemetry
      </button>
      {open && <TelemetryDialog project={project} said={said} onSaid={setSaid} onClose={() => setOpen(false)} />}
    </>
  );
}

function TelemetryDialog({ project, said, onSaid, onClose }: { project: string; said: Telemetry; onSaid: (now: Telemetry) => void; onClose: () => void }) {
  // The key, as the answer that made it said it: held here alone, and gone with the dialog.
  const [token, setToken] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [sure, setSure] = useState(false);
  const [copied, setCopied] = useState('');
  const origin = location.origin;
  const press = async (on: boolean) => {
    setBusy(true);
    const now = await attempt(() => switchTelemetry(project, on));
    setBusy(false);
    setSure(false);
    if (!now) return;
    if (now.token) setToken(now.token);
    if (!on) setToken(null);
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
        </section>
      )}
      {said.on && (
        <section class="telemetry-part" aria-label="On">
          <p class="telemetry-key">
            {said.key.out ? (
              <>
                The key <code>{said.key.name}</code> is out{said.key.made ? `, made ${ago(said.key.made)}` : ''}. It is not shown again: to give an
                application a new one, withdraw it and switch on again.
              </>
            ) : (
              <>No key is out: switch off and on again for one.</>
            )}
          </p>
          <p class="telemetry-tables">
            {said.tables.map((one) => (
              <button key={one.table} type="button" class="ghost link" onClick={() => (onClose(), openTab(tableTab(project, one.table)))}>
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
                Switch telemetry off? The key stops working at once, and anything sent with it after is refused. The three tables and their rows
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
        </section>
      )}
      <SettingPart project={project} />
      <div class="row end">
        <button type="button" class="ghost telemetry-close" onClick={onClose}>
          Done
        </button>
      </div>
    </Modal>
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
