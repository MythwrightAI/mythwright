// A project's service keys, in its Telemetry in the project's Settings (card 1191; card 1121, O7; `docs/design/otel.md` §6.7).
// The project's one key sends as any service; a service key sends the project's telemetry as one `service.name` and
// nothing else. Each is listed with who made it, when, and when it last sent something kept; New service key asks the
// service's name and shows the key once, in a box with Copy, with the lines its exporter is given; Withdraw asks first,
// saying the project's key and every other service's go on. Apart from `telemetry.tsx`, which draws it in one line.

import { useState } from 'preact/hooks';
import { attempt } from '../store.ts';
import { keptInEnvironment, serviceLines, serviceRefused } from '../telemetry.ts';
import type { ServiceKeyMade, Telemetry } from '../telemetry.ts';
import { makeServiceKey, readTelemetry, withdrawServiceKey } from '../telemetrycalls.ts';
import { Field } from '../ui.tsx';
import { ago } from '../util.ts';
import { BrokenLines } from './broken.tsx';
import { onClipboard } from './codeblock.tsx';
import { KeepKeyIn } from './telemetrykept.tsx';

/** The project's service keys: listed, made with the key shown once, and withdrawn alone, asked first. */
export function ServiceKeysPart({ project, said, onSaid }: { project: string; said: Telemetry; onSaid: (now: Telemetry) => void }) {
  const [asking, setAsking] = useState(false);
  const [service, setService] = useState('');
  // The key, as the answer that made it said it: held here alone, and gone once Done is pressed.
  const [made, setMade] = useState<ServiceKeyMade | null>(null);
  const [sure, setSure] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState('');
  const again = () => void readTelemetry(project).then(onSaid, () => undefined);
  const wrong = serviceRefused(service);
  const make = async () => {
    setBusy(true);
    const one = await attempt(() => makeServiceKey(project, service.trim()));
    setBusy(false);
    if (!one) return;
    setMade(one);
    setAsking(false);
    setService('');
    again();
  };
  const withdraw = async (name: string) => {
    setBusy(true);
    await attempt(() => withdrawServiceKey(project, name));
    setBusy(false);
    setSure(null);
    again();
  };
  const copy = (text: string, what: string) => void onClipboard(text).then(() => setCopied(what), () => setCopied(''));
  const lines = made ? serviceLines(location.origin, made.endpoint, made.token, made.service) : [];
  const services = said.services ?? [];
  return (
    <section class="telemetry-part telemetry-services" aria-label="Service keys">
      <h3>Service keys</h3>
      <p class="faint">
        The project’s key sends as any service. A service key sends this project’s telemetry as one <code>service.name</code> and nothing else:
        what it sends as another is refused.
      </p>
      {made && (
        <div class="telemetry-part telemetry-service-shown" aria-label={`The key for ${made.service}`}>
          <Field label={`Copy ${made.service}’s key now: it is shown once, and only its hash is kept`}>
            <p class="telemetry-row">
              <code class="telemetry-token telemetry-service-token">{made.token}</code>
              <button type="button" class="ghost telemetry-copy-service-key" onClick={() => copy(made.token, 'key')}>
                {copied === 'key' ? 'Copied' : 'Copy'}
              </button>
            </p>
          </Field>
          <Field label="Give its exporter these">
            <p class="telemetry-row">
              <code class="telemetry-lines telemetry-service-lines telemetry-broken">
                <BrokenLines lines={lines} loose={made.token} />
              </code>
              <button type="button" class="ghost telemetry-copy-service-lines" onClick={() => copy(lines.join('\n'), 'lines')}>
                {copied === 'lines' ? 'Copied' : 'Copy'}
              </button>
            </p>
          </Field>
          <KeepKeyIn project={project} kept={keptInEnvironment(location.origin, made.endpoint, made.token, made.service)} />
          <button type="button" class="ghost telemetry-service-done" onClick={() => (setMade(null), setCopied(''))}>
            Done
          </button>
        </div>
      )}
      {services.length > 0 && (
        <ul class="telemetry-service-list">
          {services.map((one) => (
            <li key={one.id} class="telemetry-service" data-service={one.service}>
              <p class="telemetry-row">
                <strong>{one.service}</strong>
                <code>{one.name}</code>
                <span class="faint">
                  made {ago(one.made)} by {one.by} · {one.used ? `last used ${ago(one.used)}` : 'never used'}
                </span>
                {sure !== one.service && (
                  <button type="button" class="ghost telemetry-service-withdraw" disabled={busy} onClick={() => setSure(one.service)}>
                    Withdraw
                  </button>
                )}
              </p>
              {sure === one.service && (
                <div class="telemetry-sure" role="alertdialog" aria-label={`Withdraw ${one.service}’s key`}>
                  <p>Withdraw {one.service}’s key? It stops working at once. The project’s key and every other service’s go on.</p>
                  <button type="button" class="danger telemetry-service-off" disabled={busy} onClick={() => void withdraw(one.service)}>
                    Withdraw
                  </button>
                  <button type="button" class="ghost" onClick={() => setSure(null)}>
                    Cancel
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
      {!asking ? (
        <button type="button" class="telemetry-service-new" onClick={() => setAsking(true)}>
          New service key…
        </button>
      ) : (
        <div class="telemetry-service-ask stack">
          <Field label="The service’s name, as its service.name says it">
            <input
              type="text"
              name="service"
              placeholder="checkout"
              value={service}
              autoFocus
              onInput={(event) => setService(event.currentTarget.value)}
              onKeyDown={(event) => event.key === 'Enter' && !wrong && service.trim() && void make()}
            />
          </Field>
          {wrong && <p class="error telemetry-wrong">{wrong}</p>}
          <p class="row">
            <button type="button" class="primary telemetry-service-make" disabled={busy || !service.trim() || wrong !== null} onClick={() => void make()}>
              Make
            </button>
            <button type="button" class="ghost" onClick={() => (setAsking(false), setService(''))}>
              Cancel
            </button>
          </p>
        </div>
      )}
    </section>
  );
}
