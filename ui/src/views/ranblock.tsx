// A block of code's Run, and its last run, under it in the page that is
// written (`write/ran.ts` makes the place for it). Where running blocks is
// off, or nothing runs the block's language, it is nothing; where its
// language's tool is not on the machine, it says so when asked (No Run).
//
// Run runs the block as it is written now, saved or not. What the daemon
// asks once first (no wall here, the GPU, a page somebody else wrote in) is
// asked here, in its own words, with Run it and Not now; answered yes, the
// block runs and is not asked of again. The last run is the page's, as its
// project keeps runs (for all who read it, or for who ran it), and says
// who ran it and when; one of an earlier text of the block says so.

import type { Signal } from '@preact/signals';
import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { codeOn, endedSaid, keepRun, pageRuns, readRuns, runBlock, runnerOf } from '../coderun.ts';
import type { RunAnswer } from '../coderun.ts';
import { ago } from '../util.ts';

interface Placed {
  page: string;
  block: number;
  language: string;
  code: () => string;
  changed: Signal<number>;
}

/** Draws block `at` of `page` into `host`; what takes it away. */
export function drawRun(host: HTMLElement, at: Placed): () => void {
  render(<RanBlock {...at} />, host);
  return () => render(null, host);
}

function RanBlock({ page, block, language, code, changed }: Placed) {
  const status = codeOn.value;
  const runner = runnerOf(status, language);
  const [running, setRunning] = useState(false);
  const [asking, setAsking] = useState<{ asks: string; said: string; allow: string[] } | null>(null);
  const [why, setWhy] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    if (runner) void readRuns(page);
  }, [page, Boolean(runner)]);
  // Read again as the block is typed in, to say whether its run was of the text it has now.
  void changed.value;
  if (!status || !runner) return null;
  if (!runner.ready) {
    return (
      <div class="code-run" data-block={block} data-lang={language} data-ready="no">
        <button type="button" class="code-run-why link" aria-expanded={why} onClick={() => setWhy(!why)}>
          No Run
        </button>
        {why && <p class="faint code-run-said">{runner.why}</p>}
      </div>
    );
  }
  const run = (pageRuns.value[page] ?? []).find((one) => one.block === block) ?? null;
  const go = async (allow: string[]) => {
    setAsking(null);
    setFailed(null);
    setRunning(true);
    try {
      const answer: RunAnswer = await runBlock(page, block, language, code(), allow);
      if ('asks' in answer) setAsking({ asks: answer.asks, said: answer.said, allow: [...allow, answer.asks] });
      else keepRun(answer.run);
    } catch (error) {
      setFailed(error instanceof Error ? error.message : String(error));
    } finally {
      setRunning(false);
    }
  };
  const outcome = run?.outcome;
  const stale = run !== null && run.code !== code();
  return (
    <div class="code-run" data-block={block} data-lang={language} data-running={running ? 'yes' : undefined}>
      <div class="code-run-bar">
        <button type="button" class="code-run-button" disabled={running || !status.may} title={status.may ? `Run it behind the wall (${runner.tool})` : `Running a block takes extensions:${status.package}`} onClick={() => void go([])}>
          {running ? 'Running' : 'Run'}
        </button>
        {run && (
          <span class="faint code-run-ended" data-exit={run.outcome.exit ?? undefined}>
            {endedSaid(run.outcome)}
            {run.outcome.gpu ? ` · on ${run.outcome.gpu}` : ''} · {run.who}, {ago(run.at)}
          </span>
        )}
      </div>
      {asking && (
        <div class="code-run-asking" role="alertdialog" aria-label="Before it runs">
          <p>{asking.said}</p>
          <div class="row">
            <button type="button" class="primary" onClick={() => void go(asking.allow)}>
              Run it
            </button>
            <button type="button" onClick={() => setAsking(null)}>
              Not now
            </button>
          </div>
        </div>
      )}
      {failed && <p class="code-run-failed">{failed}</p>}
      {outcome && (
        <div class="code-run-out" data-stage={outcome.stage}>
          {stale && <p class="faint code-run-stale">Ran before this block was changed.</p>}
          {outcome.output && <pre class="code-run-output">{outcome.output}</pre>}
          {outcome.errors && <pre class="code-run-errors">{outcome.errors}</pre>}
          {outcome.stopped && <p class="code-run-stopped">{outcome.stopped}</p>}
          {outcome.cut && <p class="faint">More was printed than is kept.</p>}
          {!outcome.walled && <p class="faint">Run with no wall.</p>}
        </div>
      )}
    </div>
  );
}
