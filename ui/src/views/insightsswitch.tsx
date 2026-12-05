// A project's ready-made insights, switched on and off in one press from its Pipelines page (card 949): its Builds,
// Test runs and Deploys tables, each filled by a pipeline from what `measure` says of the project, with their charts.
// Switched off, they are paused and their rows stay. What is on is read once and again as the project's pipelines
// change (`record.*` of its `fills`), never by asking again on a timer.

import { useCallback, useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { attempt } from '../store.ts';
import { useEvents } from '../ui.tsx';

interface Insights {
  insights: { insight: string; name: string; table: string; on: boolean }[];
  key: boolean;
}

const at = (project: string) => `/projects/${encodeURIComponent(project)}/insights`;

export function InsightsSwitch({ project }: { project: string }) {
  const [said, setSaid] = useState<Insights | null>(null);
  const [busy, setBusy] = useState(false);
  const read = useCallback(() => void call<Insights>('GET', at(project)).then(setSaid, () => setSaid(null)), [project]);
  useEffect(read, [read]);
  useEvents(['record.created', 'record.updated'], (event) => event.data?.project === project && event.data?.collection === 'fills' && read(), [read, project], read);
  if (!said) return null;
  const on = said.insights.some((one) => one.on);
  const press = async () => {
    setBusy(true);
    const now = await attempt(() => call<Insights>('PUT', at(project), { on: !on }));
    setBusy(false);
    if (now) setSaid(now);
  };
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      class="ghost insights-switch"
      disabled={busy}
      data-insights={on ? 'on' : 'off'}
      title={on ? 'Builds, Test runs and Deploys are filled from what measure says. Switched off, their rows stay.' : 'Keep a table of each build, test run and deploy measure says, each with its charts'}
      onClick={() => void press()}
    >
      <span class="switch" aria-hidden="true" />
      Builds, tests and deploys
    </button>
  );
}
