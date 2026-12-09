// What a project captures of what its telemetry receives (card 1120, O6; `docs/design/otel.md` §11), in its Telemetry in
// the project's Settings (`TelemetrySettings`, card 1191), below its redaction: whether it captures, for how many days and how
// much a day, what is kept and from when, a window downloaded a signal at a time, and a window read again into the
// tables. Switching it on says first that what is kept carries what an application sent. A download is the browser's
// own (a link it saves as a file, streamed), never held by the page. Read once and again as the stream says the
// setting was set, a pipeline laid rows (a request came), the night trimmed, or a reading again ended; never on a timer.

import { useCallback, useEffect, useState } from 'preact/hooks';
import { attempt } from '../store.ts';
import { captureRefused, dayStart, MOST_CAPTURE_DAYS, SIGNALS } from '../telemetry.ts';
import type { Captured } from '../telemetry.ts';
import { capturedAddress, keepCapture, readAgain, readCaptured } from '../telemetrycalls.ts';
import { Field, useEvents } from '../ui.tsx';
import { fileSize, when } from '../util.ts';

const MIB = 1024 * 1024;
const HEARD = ['otlp.set', 'project.fill.items', 'otlp.captured.trimmed', 'otlp.captured.read'];

export function CapturedPart({ project }: { project: string }) {
  const [held, setHeld] = useState<Captured | null>(null);
  const [said, setSaid] = useState<{ on?: boolean; days?: string; mib?: string }>({});
  const [span, setSpan] = useState({ from: '', to: '' });
  const [reading, setReading] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const read = useCallback(() => void readCaptured(project).then(setHeld, () => setHeld(null)), [project]);
  useEffect(read, [read]);
  useEvents(
    HEARD,
    (event) => {
      if (event.data?.project !== project) return;
      if (event.topic === 'otlp.captured.read') {
        const data = event.data as { requests?: number; events?: number; why?: string };
        const [requests, events] = [data.requests ?? 0, data.events ?? 0];
        const said = `${requests} ${requests === 1 ? 'request' : 'requests'}, said as ${events} ${events === 1 ? 'event' : 'events'}`;
        setReading(data.why ? `Read again in part (${said}): ${data.why}` : `Read again: ${said}.`);
      }
      read();
    },
    [read, project],
    read,
  );
  if (!held) return null;
  const on = said.on ?? held.on;
  const days = said.days ?? String(held.days);
  const mib = said.mib ?? String(Math.max(1, Math.round(held.bytes_per_day / MIB)));
  const wrong = captureRefused(days, mib);
  const changed = on !== held.on || days !== String(held.days) || Number(mib) * MIB !== held.bytes_per_day;
  const save = async () => {
    setBusy(true);
    const kept = await attempt(() => keepCapture(project, { on, days: Number(days.trim()), bytes_per_day: Number(mib.trim()) * MIB }));
    setBusy(false);
    if (kept) (setSaid({}), read());
  };
  const from = dayStart(span.from);
  const end = dayStart(span.to);
  const to = end === undefined ? undefined : end + 86_400_000;
  const again = async () => {
    setReading('Reading again…');
    const asked = await attempt(() => readAgain(project, from, to));
    if (asked === undefined) setReading(null);
  };
  return (
    <section class="telemetry-part telemetry-captured" aria-label="Captured exports">
      <h3>Captured exports</h3>
      <label class="telemetry-check">
        <input type="checkbox" name="capture" checked={on} onChange={(event) => setSaid({ ...said, on: event.currentTarget.checked })} />
        <span>Keep each request as it came</span>
      </label>
      <p class="faint telemetry-captured-warning">
        Kept redacted as above, compressed, to download or read again into the tables. Its attributes still carry what an application sent, so keep it for a few days
        only.
      </p>
      <Field label={`Days kept (1 to ${MOST_CAPTURE_DAYS})`}>
        <input type="text" inputMode="numeric" name="capture-days" value={days} onInput={(event) => setSaid({ ...said, days: event.currentTarget.value })} />
      </Field>
      <Field label="The most kept a day, in MiB">
        <input type="text" inputMode="numeric" name="capture-mib" value={mib} onInput={(event) => setSaid({ ...said, mib: event.currentTarget.value })} />
        <span class="faint">Past it, what comes that day is received as ever and not kept.</span>
      </Field>
      {wrong && <p class="error telemetry-wrong">{wrong}</p>}
      <button type="button" class="telemetry-capture-save" disabled={!changed || wrong !== null || busy} onClick={() => void save()}>
        Save
      </button>
      <p class="telemetry-captured-held">
        {held.files > 0 && held.from !== null
          ? `${fileSize(held.bytes)} kept since ${when(held.from)}, ${held.days} days at most. Today ${fileSize(held.today)} of ${Math.max(1, Math.round(held.bytes_per_day / MIB))} MiB${held.full ? ': full until tomorrow' : ''}.`
          : 'Nothing kept.'}
      </p>
      {held.files > 0 && (
        <div class="telemetry-captured-window stack">
          <div class="telemetry-row">
            <Field label="From (UTC)">
              <input type="date" name="captured-from" value={span.from} onInput={(event) => setSpan({ ...span, from: event.currentTarget.value })} />
            </Field>
            <Field label="To (UTC)">
              <input type="date" name="captured-to" value={span.to} onInput={(event) => setSpan({ ...span, to: event.currentTarget.value })} />
            </Field>
          </div>
          <div class="telemetry-row">
            {SIGNALS.map((one) => (
              <a
                key={one.path}
                class="telemetry-download"
                href={capturedAddress(project, one.called.toLowerCase(), from, to)}
                download={`${project}-${one.called.toLowerCase()}.jsonl`}
              >
                Download {one.called}
              </a>
            ))}
          </div>
          <button type="button" class="telemetry-read-again" disabled={reading === 'Reading again…'} onClick={() => void again()}>
            Read again
          </button>
          <p class="faint">A download is OpenTelemetry's JSON, a request a line. Read again makes the window's rows afresh by the tables' contracts now.</p>
          {reading && <p class="telemetry-reading">{reading}</p>}
        </div>
      )}
    </section>
  );
}
