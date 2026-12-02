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
//
// A block whose fence names hidden tests (`python tests=rate`) is run with
// them after it, and says how many passed and what each that failed said.
// Whoever may change the page has them folded under the block, called
// Tests (hidden), to read and change; anybody else is told only that Run
// checks the block against hidden tests, and is never sent them.

import type { Signal } from '@preact/signals';
import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { codeOn, endedSaid, keepRun, keepTests, mayReadTests, pageRuns, pageTests, readRuns, readTests, runBlock, runnerOf, testsSaid } from '../coderun.ts';
import type { RunAnswer, Tested } from '../coderun.ts';
import { ago } from '../util.ts';

interface Placed {
  page: string;
  block: number;
  language: string;
  tests: string | null;
  code: () => string;
  changed: Signal<number>;
}

/** Draws block `at` of `page` into `host`; what takes it away. */
export function drawRun(host: HTMLElement, at: Placed): () => void {
  render(<RanBlock {...at} />, host);
  return () => render(null, host);
}

function RanBlock({ page, block, language, tests, code, changed }: Placed) {
  const status = codeOn.value;
  const runner = runnerOf(status, language);
  const [running, setRunning] = useState(false);
  const [asking, setAsking] = useState<{ asks: string; said: string; allow: string[] } | null>(null);
  const [why, setWhy] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    if (runner) void readRuns(page);
    if (runner && tests) void readTests(page);
  }, [page, Boolean(runner), tests]);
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
      const answer: RunAnswer = await runBlock(page, block, language, code(), allow, tests);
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
      {tests && <HiddenTests page={page} name={tests} />}
      {outcome && (
        <div class="code-run-out" data-stage={outcome.stage}>
          {stale && <p class="faint code-run-stale">Ran before this block was changed.</p>}
          {outcome.tests && <TestsWent tested={outcome.tests} />}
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

/** How a run's hidden tests went: how many passed, and what each that failed said. */
function TestsWent({ tested }: { tested: Tested }) {
  const all = tested.passed === tested.total;
  return (
    <div class="code-run-tests" data-passed={tested.passed} data-total={tested.total} data-all={all ? 'yes' : 'no'}>
      <p class="code-run-tests-said">{testsSaid(tested)}</p>
      {tested.failed.length > 0 && (
        <ul class="code-run-tests-failed" aria-label="What failed">
          {tested.failed.map((words, at) => (
            <li key={at}>{words}</li>
          ))}
        </ul>
      )}
    </div>
  );
}

/**
 * A block's hidden tests: for whoever may change the page, folded under it as Tests (hidden), to read and change;
 * for anybody else, a line saying Run checks it against hidden tests, and nothing of them.
 */
function HiddenTests({ page, name }: { page: string; name: string }) {
  const kept = pageTests.value[page]?.[name] ?? null;
  const [text, setText] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [said, setSaid] = useState<string | null>(null);
  if (!mayReadTests(page)) return <p class="faint code-tests-hidden">Run checks it against hidden tests.</p>;
  const now = text ?? kept?.tests ?? '';
  const changed = now !== (kept?.tests ?? '');
  const save = async () => {
    setSaving(true);
    setSaid(null);
    try {
      await keepTests(page, name, now);
      setText(null);
    } catch (error) {
      setSaid(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  };
  return (
    <details class="code-tests" data-name={name}>
      <summary>
        Tests (hidden) <span class="faint">{kept ? `${name} · ${kept.who}` : `${name} · none kept yet`}</span>
      </summary>
      <p class="faint code-tests-why">Run after the block, as one program. Only whoever may change this page sees them; a reader is told how many passed and what failed.</p>
      <textarea class="code-tests-text" aria-label={`Hidden tests ${name}`} spellcheck={false} value={now} rows={Math.min(16, Math.max(4, now.split('\n').length + 1))} onInput={(event) => setText(event.currentTarget.value)} />
      <div class="row">
        <button type="button" class="code-tests-save" disabled={saving || !changed} onClick={() => void save()}>
          {saving ? 'Saving' : 'Save tests'}
        </button>
        {said && <span class="code-run-failed">{said}</span>}
      </div>
    </details>
  );
}
