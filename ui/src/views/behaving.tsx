// The page of an instance. A blueprint has no text, so there is no graph
// to draw and no summary to say: the page says what the blueprint says of
// itself (`behaving.ts`), lists its runs, each of which opens as a page of
// its own, and says what its newest run decided, a step a decision, with
// the action each was decided as. One that runs a blueprint from before
// says so, its text shown nowhere, and lists its runs the same way.

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Instance } from '../api.ts';
import { decidedAs, saidOf } from '../behaving.ts';
import type { Meta } from '../behaving.ts';
import type { Run, Step } from '../gave.ts';
import { placeFrom, placing } from './sametab.tsx';
import { Badge, Field } from '../ui.tsx';
import { duration, when } from '../util.ts';

export function BlueprintInstance({ instance, meta, runs, children }: { instance: Instance; meta: Meta | null; runs: Run[]; children: ComponentChildren }) {
  const newest = runs.reduce<Run | null>((last, run) => (!last || run.started > last.started ? run : last), null);
  const [steps, setSteps] = useState<Step[] | null>(null);
  // Read again as the newest run changes or ends, which is when what it decided does.
  useEffect(() => {
    if (!newest) return setSteps(null);
    let stale = false;
    void api
      .run(newest.id)
      .then((read) => !stale && setSteps(read.steps ?? []))
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [newest?.id, newest?.status]);
  return (
    <div class="blueprint-page" data-blueprint={meta?.name ?? instance.blueprint}>
      <div class="view-head">
        <h1 class="grow truncate">{instance.blueprint}</h1>
        {children}
      </div>
      <div class="view-body stack">
        {meta ? (
          <p class="muted blueprint-says">
            A blueprint, at version <code>{meta.version}</code>. It has no text: what it does is what it says of itself, below, and what each of its runs decided.
          </p>
        ) : (
          <p class="muted blueprint-says">It runs a text from before, which is no longer shown. What each of its runs did is below.</p>
        )}
        {meta && (
          <div class="panel blueprint-meta">
            {saidOf(meta).map((part) => (
              <Field key={part.label} label={part.label}>
                <div class="stack" style="gap:2px">
                  {part.lines.map((line) => (
                    <span key={line}>{line}</span>
                  ))}
                </div>
              </Field>
            ))}
          </div>
        )}
        {newest && steps && (
          <div class="panel blueprint-decided">
            <div class="panel-head">
              <h2>What its newest run decided</h2>
            </div>
            <table>
              <thead>
                <tr>
                  <th>Decision</th>
                  <th>Action</th>
                  <th>Status</th>
                  <th class="num">Took</th>
                </tr>
              </thead>
              <tbody>
                {steps.map((step) => (
                  <tr key={step.step}>
                    <td>
                      <code>{step.step}</code>
                    </td>
                    <td>
                      <code>{decidedAs(step)}</code>
                    </td>
                    <td>
                      <Badge status={step.status} />
                    </td>
                    <td class="num">{step.finished ? duration(step.finished - step.started) : ''}</td>
                  </tr>
                ))}
                {steps.length === 0 && (
                  <tr>
                    <td colSpan={4} class="faint">
                      Nothing decided yet.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        )}
        <div class="panel blueprint-runs">
          <div class="panel-head">
            <h2>Runs</h2>
          </div>
          <table>
            <thead>
              <tr>
                <th>Started</th>
                <th>Flow</th>
                <th>Status</th>
                <th class="num">Took</th>
                <th>Result</th>
              </tr>
            </thead>
            <tbody>
              {runs.map((run) => (
                <tr key={run.id} class="clickable" data-run={run.id} title="Open this run as a page of its own" {...placing({ kind: 'run', id: run.id })} onClick={() => placeFrom({ kind: 'run', id: run.id })}>
                  <td class="muted">{when(run.started)}</td>
                  <td>{run.flow === 'main' ? 'main' : run.flow.replace('on.', 'on ')}</td>
                  <td>
                    <Badge status={run.status} />
                  </td>
                  <td class="num">{run.finished ? duration(run.finished - run.started) : ''}</td>
                  <td class="error-text truncate" style="max-width:340px">
                    {run.error}
                  </td>
                </tr>
              ))}
              {runs.length === 0 && (
                <tr>
                  <td colSpan={5} class="faint">
                    No runs yet.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
