// A key shown once, kept where a service is given it (card 1183: the film's key had nowhere to go but a copy): in one
// of the project's environments, as a secret its builder hands to the service it starts under the variable an exporter
// reads (`OTEL_EXPORTER_OTLP_HEADERS`), with the address and protocol beside it as the environment's variables. Asked
// beside the key wherever it is shown once: the project's and a service's. It goes through the environment's own
// routes, so it takes what setting a secret and a variable there take, and says so where it is refused.

import { useEffect, useState } from 'preact/hooks';
import { attempt } from '../store.ts';
import type { KeptKey } from '../telemetry.ts';
import { keepKeyIn, readEnvironmentNames } from '../telemetrycalls.ts';
import { Field } from '../ui.tsx';

export function KeepKeyIn({ project, kept }: { project: string; kept: KeptKey }) {
  const [names, setNames] = useState<string[] | null>(null);
  const [chosen, setChosen] = useState('');
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<string | null>(null);
  useEffect(() => {
    void readEnvironmentNames(project).then(
      (read) => (setNames(read), setChosen((was) => was || read[0] || '')),
      () => setNames([]),
    );
  }, [project]);
  const keep = async () => {
    setBusy(true);
    const stored = await attempt(() => keepKeyIn(project, chosen, kept).then(() => true));
    setBusy(false);
    if (stored) setDone(chosen);
  };
  const vars = Object.keys(kept.vars);
  return (
    <Field label="Or keep it in an environment, for the service its builder starts">
      {names !== null && names.length === 0 && <p class="faint telemetry-keep-none">This project has no environments: add one under Environments to keep the key there.</p>}
      {names !== null && names.length > 0 && (
        <p class="telemetry-row telemetry-keep">
          <select aria-label="Environment to keep the key in" value={chosen} disabled={busy} onChange={(event) => (setChosen(event.currentTarget.value), setDone(null))}>
            {names.map((name) => (
              <option key={name} value={name}>
                {name}
              </option>
            ))}
          </select>
          <button type="button" class="ghost telemetry-keep-in" disabled={busy || chosen === '' || done === chosen} onClick={() => void keep()}>
            Keep it there
          </button>
        </p>
      )}
      <span class="faint">
        As its secret {kept.secret.name}, handed by its builder as {kept.secret.builder}, with {vars.slice(0, -1).join(', ')} and {vars[vars.length - 1]} as its variables.
      </span>
      {done && (
        <p class="telemetry-kept" role="status">
          Kept in {done}. Run it again for the service its builder starts to be handed it.
        </p>
      )}
    </Field>
  );
}
