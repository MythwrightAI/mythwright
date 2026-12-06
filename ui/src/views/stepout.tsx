// What a step of a run opens into, in its row of the run's page and in
// the drawer its Open shows it in: why it failed and the whole of what it
// gave, where its row's line does not say all of it, and what it wrote to
// its log, drawn from its end a window at a time through the run's log
// route and followed as it writes (`log.line`). What it read is kept by
// its tab (`useKept`), so that a tab shown again is as it was.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { LogLine, Step } from '../api.ts';
import { coalesce } from '../events.ts';
import { outputWhole } from '../made.ts';
import type { Made } from '../made.ts';
import type { Received } from '../received.ts';
import { logBetween, tailLog } from '../runread.ts';
import { drawnOf, earlierAsked, earlierSaid, earlierThan, WINDOW } from '../staged.ts';
import { useEvents } from '../ui.tsx';
import { useKept } from './returned.tsx';
import { JsonView } from './jsonview.tsx';

/**
 * What a step's row opens into, under three heads (card 904): what it Received (what it was handed, and for the run's
 * first step what set the run off, `received.ts`), what it Gave (why it failed, whole, where its line says only the
 * first of it; the whole of what it gave, where its line does not say all of it), and its Log, where it wrote anything
 * (`logged`); then what else its row holds (a call's own steps, `more`).
 */
export function StepInside({ run, step, made, logged, received, more }: { run: string; step: Step; made: Made; logged: boolean; received?: Received; more?: ComponentChildren }) {
  const gave = !made.failed && made.more && step.output !== null && step.output !== undefined;
  const failed = !!step.error && made.more;
  return (
    <div class="step-inside" data-step={step.step} data-status={step.status}>
      {received && <StepReceived received={received} />}
      {(failed || gave) && (
        <section class="step-part step-part-gave" aria-label="Gave">
          {/* What it gave is shown Raw or as a tree, with the switch on the head's line (`jsonview.tsx`). */}
          {gave ? <JsonView value={step.output} raw={outputWhole(step.output)} label="What it gave" rawClass="step-gave" head={<h4 class="step-part-head">Gave</h4>} /> : <h4 class="step-part-head">Gave</h4>}
          {failed && <pre class="code-box error-text step-error">{step.error}</pre>}
        </section>
      )}
      {logged && (
        <section class="step-part step-part-log" aria-label="Log">
          <h4 class="step-part-head">Log</h4>
          <StepLog run={run} step={step.step} going={step.status === 'running'} />
        </section>
      )}
      {more}
    </div>
  );
}

/** Whether a step's row has what it received to open into: something it was handed, or what set its run off. */
export function receivedToShow(received: Received): boolean {
  return received.heard !== null || (received.handed !== null && Object.keys(received.handed).length > 0);
}

/** What a step received, under its head: what set the run off, where it is the first step, and what it was handed. */
function StepReceived({ received }: { received: Received }) {
  if (!receivedToShow(received) && received.kept !== 'not kept') return null;
  const head = <h4 class="step-part-head">Received</h4>;
  const heard = received.heard;
  const handed = received.handed && Object.keys(received.handed).length > 0 ? received.handed : null;
  return (
    <section class="step-part step-part-received" aria-label="Received" data-kept={received.kept}>
      {/* The head on the line of the first value's switch, as Gave's is; alone where there is no value under it. */}
      {!heard && !handed && head}
      {heard && <JsonView value={{ topic: heard.topic, data: heard.data }} raw={`${heard.topic}\n${outputWhole(heard.data)}`} label="What set the run off" rawClass="step-heard" head={head} />}
      {handed && <JsonView value={handed} raw={outputWhole(handed)} label="What it was handed" rawClass="step-received" head={heard ? undefined : head} />}
      {received.said && <p class="faint step-part-said">{received.said}</p>}
    </section>
  );
}

/** What of a step's output the page has: its last lines read and written since, how many it draws at most, and where its beginning was let go. */
interface Tail {
  lines: LogLine[];
  most: number;
  let_go: string | null;
}

/**
 * What a step wrote, drawn from its end a window at a time (`WINDOW`):
 * the last lines kept are read from the end of its file, those written
 * as it goes are added and the oldest drawn let go past the window, and
 * Show earlier reads the window before the first that is drawn. However
 * long the output, so many lines are drawn and no more.
 */
export function StepLog({ run, step, going }: { run: string; step: string; going: boolean }) {
  // Kept by the tab, by run and step: shown again at once when the tab is, and read again behind.
  const [tail, setTail] = useKept<Tail | null>(`pipelinerun.log:${run}/${step}`, null);
  const most = tail?.most ?? WINDOW;
  const box = useRef<HTMLDivElement>(null);
  const [earlier, setEarlier] = useState(false);
  const read = useMemo(
    () =>
      coalesce(
        () =>
          void tailLog(run, step, most)
            .then((got) => setTail((was) => ({ lines: got.lines, let_go: got.let_go, most: was?.most ?? WINDOW })))
            .catch(() => setTail((was) => was ?? { lines: [], let_go: null, most: WINDOW })),
        60,
      ),
    [run, step, most],
  );
  useEffect(read, [run, step]);
  // A step that ends after the page read it has what it wrote at the end read too.
  useEffect(() => {
    if (!going) read();
  }, [going]);
  useEvents(
    'log.line',
    (event) => {
      if (event.source?.run !== run || event.source?.step !== step) return;
      setTail((known) => {
        const lines: LogLine[] = known?.lines ?? [];
        const now = known?.most ?? WINDOW;
        const added = [...lines, { line: (lines.at(-1)?.line ?? 0) + 1, ts: event.ts, stream: event.data.stream, text: event.data.text }];
        return { let_go: known?.let_go ?? null, most: now, lines: drawnOf(added, now) };
      });
    },
    [run, step],
    read,
  );
  // Read the first time, it shows its end: what was written last is what is read first.
  const first = useRef(tail === null);
  useLayoutEffect(() => {
    if (!first.current || !tail || !box.current) return;
    first.current = false;
    box.current.scrollTop = box.current.scrollHeight;
  }, [tail]);
  if (!tail) return <div class="log step-log faint">Reading what it wrote</div>;
  if (tail.lines.length === 0) return <p class="faint step-log-none">{tail.let_go ?? (going ? 'Nothing written yet.' : 'It wrote nothing.')}</p>;
  const before = earlierThan(tail.lines);
  const showEarlier = async () => {
    const asked = earlierAsked(tail.lines[0]!.line, WINDOW);
    if (!asked) return;
    setEarlier(true);
    const got = await logBetween(run, step, asked.after, asked.limit).catch(() => []);
    setEarlier(false);
    setTail((was) => (was ? { ...was, lines: [...got, ...was.lines], most: was.most + got.length } : was));
  };
  return (
    <div class="log step-log" ref={box} data-lines={tail.lines.length} data-first={tail.lines[0]!.line}>
      {tail.let_go && before === 0 && <div class="s">{tail.let_go}</div>}
      {before > 0 && (
        <button type="button" class="ghost link step-log-earlier" disabled={earlier} onClick={() => void showEarlier()}>
          {earlier ? 'Reading what came before' : earlierSaid(before, WINDOW)}
        </button>
      )}
      {tail.lines.map((line) => (
        <div key={line.line} class={line.stream === 'e' ? 'e' : line.stream === 's' ? 's' : ''}>
          {line.text || ' '}
        </div>
      ))}
    </div>
  );
}
