// The client's frame meter (card 960): off unless the person turns it on, on this browser alone. While on, it times
// its own frames (the gaps between them, from `requestAnimationFrame`) while the pointer moves over a table and while
// nothing happens, and its longest drawings with what set them off (an event's topic, or what was pressed); shows
// them live in a small readout in a corner; and says them to the factory a minute at a time (`/api/client/frames`),
// which keeps them as rows of Client frames where the person keeps them so. Off, it runs nothing: no frame is asked
// for, no drawing timed, nothing listened to.

import { options } from 'preact';
import { signal } from '@preact/signals';
import { call } from './api.ts';
import { desktop } from './desktop.ts';
import { stream } from './events.ts';
import { figuresOf, kindNow } from './metered.ts';
import type { Figures, Kind } from './metered.ts';

const KEPT = 'client.meter';
/** At rest, how often a few frames are timed, and how many. */
const SAMPLED_EVERY_MS = 1000;
const SAMPLED_FRAMES = 6;

/** Whether the meter is on, in this browser. */
export const meterOn = signal(read());

/** What the readout shows, a second at a time. */
export const meterShown = signal<{ pointer: Figures; rest: Figures; longest: number; cause: string } | null>(null);

function read(): boolean {
  try {
    return localStorage.getItem(KEPT) === 'on';
  } catch {
    return false;
  }
}

/** The engine the page runs in, as it says itself, in a few words. */
export function engine(agent = navigator.userAgent): string {
  const chrome = /(?:Chrome|Chromium)\/(\d+)/.exec(agent);
  if (chrome && !/Edg\//.test(agent)) return `Chromium ${chrome[1]}`;
  const firefox = /Firefox\/(\d+)/.exec(agent);
  if (firefox) return `Firefox ${firefox[1]}`;
  const webkit = /AppleWebKit\/([\d.]+)/.exec(agent);
  return webkit ? `WebKit ${webkit[1]}` : 'unknown';
}

/** What the meter gathers for the minute under way. */
interface Gathered {
  gaps: Record<Kind, number[]>;
  renders: number;
  over16: number;
  longest: number;
  cause: string;
}

const fresh = (): Gathered => ({ gaps: { pointer: [], rest: [], other: [] }, renders: 0, over16: 0, longest: 0, cause: '' });

let stop: (() => void) | null = null;

/** Turns the meter on or off, kept for this browser. */
export function turnMeter(on: boolean): void {
  meterOn.value = on;
  try {
    localStorage.setItem(KEPT, on ? 'on' : 'off');
  } catch {
    // Kept for this page alone.
  }
  if (on) start();
  else stop?.();
}

function start(): void {
  if (stop) return;
  let gathered = fresh();
  let last = performance.now();
  let frame = 0;
  let sampling = 0;
  // What happened last, and when: the pointer over a table, anything at all, and what set a drawing off.
  const at = { table: -1e9, any: -1e9, cause: '', causeAt: -1e9 };
  // Every frame is timed while anything is being done. At rest a frame asked for every frame would be most of what
  // the meter costs, and the page draws nothing then by itself: so a few frames are asked for once a second, and
  // their gaps say how free the page is to draw.
  let left = 0;
  const tick = (now: number) => {
    const gap = now - last;
    last = now;
    const kind = kindNow(now, at.table, at.any);
    const gaps = gathered.gaps[kind];
    if (gaps.length < 10_000) gaps.push(gap);
    if (kind !== 'rest' || --left > 0) frame = requestAnimationFrame(tick);
    else {
      frame = 0;
      sampling = window.setTimeout(sample, SAMPLED_EVERY_MS);
    }
  };
  const begin = (frames: number) => {
    left = frames;
    frame = requestAnimationFrame((now) => {
      last = now;
      frame = requestAnimationFrame(tick);
    });
  };
  const sample = () => {
    sampling = 0;
    begin(SAMPLED_FRAMES);
  };
  /** Something done: every frame timed again, where the meter was only sampling. */
  const woken = () => {
    if (frame !== 0) return;
    clearTimeout(sampling);
    sampling = 0;
    begin(SAMPLED_FRAMES);
  };
  begin(SAMPLED_FRAMES);
  const moved = (event: PointerEvent) => {
    at.any = event.timeStamp;
    woken();
    if ((event.target as Element | null)?.closest?.('table.grid')) at.table = event.timeStamp;
  };
  const pressed = (event: Event) => {
    at.any = event.timeStamp;
    woken();
    const target = event.target as Element | null;
    at.cause = `pressed ${target?.getAttribute?.('aria-label') ?? target?.textContent?.trim().slice(0, 40) ?? event.type}`;
    at.causeAt = event.timeStamp;
  };
  document.addEventListener('pointermove', moved, { passive: true, capture: true });
  document.addEventListener('pointerdown', pressed, { passive: true, capture: true });
  document.addEventListener('keydown', pressed, { passive: true, capture: true });
  document.addEventListener('wheel', pressed, { passive: true, capture: true });
  // What set a drawing off is all it takes of an event: nothing passed on and missed is read again for it.
  const heard = stream.on(
    '**',
    (event) => {
      at.cause = event.topic;
      at.causeAt = performance.now();
    },
    () => {},
  );
  // Each drawing Preact makes, timed: the queue of components to draw again is run as this says.
  const was = options.debounceRendering;
  options.debounceRendering = (draw) => {
    const run = () => {
      const began = performance.now();
      draw();
      const took = performance.now() - began;
      gathered.renders += 1;
      if (took > 16) gathered.over16 += 1;
      if (took > gathered.longest) {
        gathered.longest = took;
        gathered.cause = began - at.causeAt < 500 ? at.cause : '';
      }
    };
    (was ?? queueMicrotask)(run);
  };
  // A second at a time the readout, a minute at a time the factory.
  const shown = setInterval(() => {
    meterShown.value = { pointer: figuresOf(gathered.gaps.pointer), rest: figuresOf(gathered.gaps.rest), longest: gathered.longest, cause: gathered.cause };
  }, 1000);
  const report = () => {
    const minute = gathered;
    gathered = fresh();
    return say(minute);
  };
  const said = setInterval(() => void report(), 60_000);
  // For the checks, which have the minute said at once rather than wait for it (`scripts/metered.mjs`).
  (window as unknown as { __meter?: { report: () => Promise<void> } }).__meter = { report };
  stop = () => {
    cancelAnimationFrame(frame);
    clearTimeout(sampling);
    clearInterval(shown);
    clearInterval(said);
    document.removeEventListener('pointermove', moved, { capture: true });
    document.removeEventListener('pointerdown', pressed, { capture: true });
    document.removeEventListener('keydown', pressed, { capture: true });
    document.removeEventListener('wheel', pressed, { capture: true });
    heard();
    options.debounceRendering = was;
    delete (window as unknown as { __meter?: unknown }).__meter;
    meterShown.value = null;
    stop = null;
  };
}

/** Says a minute of what was measured to the factory. */
async function say(minute: Gathered): Promise<void> {
  const pointer = figuresOf(minute.gaps.pointer);
  const rest = figuresOf(minute.gaps.rest);
  await call('POST', '/client/frames', {
    engine: engine(),
    window: desktop ? 'desktop' : 'tab',
    pointer_frames: pointer.frames,
    pointer_middle: pointer.middle,
    pointer_p95: pointer.p95,
    pointer_slowest: pointer.slowest,
    rest_frames: rest.frames,
    rest_middle: rest.middle,
    rest_p95: rest.p95,
    rest_slowest: rest.slowest,
    other_frames: minute.gaps.other.length,
    renders: minute.renders,
    render_longest: minute.longest,
    renders_over_16: minute.over16,
    cause: minute.cause || null,
  }).catch(() => {});
}

if (meterOn.peek()) start();
