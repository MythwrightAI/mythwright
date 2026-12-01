// A visual being made, in the drawer's Visual, to be watched: the stages as
// the agent goes through them, its plan as it says it, a sketch of the page
// as it is written (drawn with no script from what is written so far where
// something of it shows, else the plan's sentences as a skeleton), how long
// it has taken and what it cost once its turn says, and Stop. What it shows
// comes from the turn's own events (`making.ts`), followed from the client's
// start (`watching.ts`) and never asked for again; only the clock beside it
// ticks.

import { useEffect, useState } from 'preact/hooks';
import { useEvents } from '../ui.tsx';
import { attempt } from '../store.ts';
import { costSaid, makerOf, standing } from '../visuals.ts';
import type { Visual } from '../visuals.ts';
import { elapsedSaid, partialOf, planOf, sketchOf, STAGE_SAID, STAGES, stageOf, threadOf } from '../making.ts';
import { topicsApi } from '../topicsread.ts';
import { watchedOf } from '../watching.ts';

export function Making({ topic, visual, mayStop }: { topic: string; visual: Visual; mayStop: boolean }) {
  const thread = threadOf(topic, visual.id, visual.at);
  const watched = watchedOf(thread);
  // The clock that says how long it has taken: what it draws is the time, and nothing is asked of the daemon by it.
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const ticking = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(ticking);
  }, []);
  const [stopping, setStopping] = useState(false);
  const stage = stageOf(watched);
  const plan = planOf(watched.said);
  const sketch = sketchOf(partialOf(watched.said));
  const reached = STAGES.indexOf(stage);
  const cost = watched.ended ? costSaid(watched.cost) : '';
  return (
    <div class="visual-making" data-stage={stage}>
      <p class="visual-standing" role="status">
        {standing(visual)}
      </p>
      <ol class="making-stages" aria-label="How far it has come">
        {STAGES.map((one, nth) => (
          <li key={one} data-stage={one} aria-current={nth === reached ? 'step' : undefined} class={nth < reached ? 'done' : nth === reached ? 'now' : ''}>
            {STAGE_SAID[one]}
          </li>
        ))}
      </ol>
      {plan && (
        <p class="making-plan" aria-live="polite">
          {plan}
        </p>
      )}
      <div class="making-sketch">
        {sketch ? (
          <iframe class="making-frame" title="A sketch of the visual as it is written" sandbox="" srcdoc={sketch} />
        ) : (
          <ul class="making-skeleton" aria-label="A sketch of the plan">
            {(plan ? plan.split(/(?<=[.!?])\s+/) : ['', '', '']).map((line, nth) => (
              <li key={nth}>{line}</li>
            ))}
          </ul>
        )}
      </div>
      <div class="making-foot">
        <span class="faint">
          <time class="making-elapsed">{elapsedSaid(now - visual.at)}</time>
          {' · '}
          {makerOf(visual)}
          {' · '}
          <span class="making-cost">{cost ? `cost ${cost}` : watched.ended ? 'its program said no cost' : 'cost said when its turn ends'}</span>
        </span>
        <span class="grow" />
        {mayStop && (
          <button
            type="button"
            class="ghost grave"
            disabled={stopping}
            onClick={() => {
              setStopping(true);
              void attempt(() => topicsApi.stopVisual(topic, visual.id)).finally(() => setStopping(false));
            }}
          >
            Stop
          </button>
        )}
      </div>
    </div>
  );
}

/** What the setting is called, wherever it is shown (`kernel::topics::visual::ROW`). */
export const PICKED_SAID = 'Visuals picked as a page is written';
/** What is said beneath it: the most is of what a writer picks by itself. */
export const NEVER_LIMITED = 'Asking for a visual at will is never limited: Visualise, Ask for a simulation, Make again and Ask for changes each make one whatever this says.';
/** The table of the project's settings that holds it, beside its board. */
export const PICKED_TABLE = 'page-visuals';

/**
 * Whether a page's writer picks the passages a moving picture would help most as it writes or revises a page of the
 * project, each made a visual (`topics::picked`), and how many at most a page: the one row of the project's
 * `page-visuals` table, read once and followed as that row is written, from here or anywhere else (a cell, the settings
 * file, `topic visuals`).
 */
export function AsWritten({ project }: { project: string }) {
  const [now, setNow] = useState<{ on: boolean; most: number } | null>(null);
  const read = () => void attempt(() => topicsApi.written(project)).then((read) => read && setNow(read));
  useEffect(() => {
    let live = true;
    void attempt(() => topicsApi.written(project)).then((read) => live && read && setNow(read));
    return () => {
      live = false;
    };
  }, [project]);
  useEvents(['record.updated', 'record.created'], (event) => event.data.project === project && event.data.collection === PICKED_TABLE && read(), [project]);
  if (!now) return null;
  const set = (body: { on?: boolean; most?: number }) => void attempt(() => topicsApi.setWritten(project, body)).then((read) => read && setNow(read));
  return (
    <div class="visual-written" role="group" aria-label={PICKED_SAID}>
      <label>
        <input type="checkbox" checked={now.on} onChange={(event) => set({ on: event.currentTarget.checked })} />
        <span>{PICKED_SAID}</span>
      </label>
      <label class="faint">
        <span>at most</span>
        <input type="number" min={0} max={10} value={now.most} disabled={!now.on} aria-label="How many at most a page" onChange={(event) => set({ most: Number(event.currentTarget.value) })} />
        <span>a page</span>
      </label>
      <p class="faint visual-never">{NEVER_LIMITED}</p>
    </div>
  );
}
