// Where each thing of a graph stands, worked out in a worker of its own, so
// that laying out thousands of things never holds the page's frames: the
// page asks with what is drawn (`Asked`) and is handed where each stands
// (`Told`), as plain numbers, and draws.
//
// A graph laid out for the first time is handed over only once it is
// still, so that it is first drawn as it settles and not moving out of a
// heap; meanwhile the page is told how far along it is. A graph read
// again, where its things stood before, moves only what changed, and is
// handed over as it moves, a step of the page's frames at a time.
//
// The build makes this file a script of its own (`worker:` in `build.mjs`),
// which `graphlaid.ts` starts; `Working` holds nothing of a worker, so that
// its cases (`graphwork.test.ts`) ask it as the page does.

import { ALPHA_MIN, Layout } from './graphlayout.ts';
import type { Dims } from './graphlayout.ts';

/** What the page asks: where the things `ids`, linked by `links` (pairs of their places), stand. */
export interface Asked {
  /** Which asking this is: what is handed back says it, and an older one is passed over. */
  asked: number;
  ids: string[];
  links: Int32Array;
  dims: Dims;
  seed: number;
  /** Where things stood when last laid out, by id. */
  was?: Stood | null;
  /** That it is the graph as it was left, still: no step taken. */
  still?: boolean;
}

/** What is handed back: where each stands (`dims` numbers each, in the order asked), or how far along a first layout is. */
export interface Told {
  asked: number;
  pos?: Float32Array;
  settled: boolean;
  /** Of a first layout, how far along it is, from 0 to 1. */
  along: number;
}

/** How long a step of the page's frames may work before it hands over what it came to, in milliseconds. */
export const SLICE = 14;

/** The layout the page asked for last, moved a slice at a time. */
export class Working {
  private layout: Layout | null = null;
  private asked = 0;
  /** Whether it is handed over only once still: a graph laid out for the first time. */
  private quiet = false;
  private told = false;

  ask(asked: Asked): void {
    const stood = new Map<string, Float32Array>();
    const was = asked.was;
    if (was) was.ids.forEach((id, i) => stood.set(id, was.pos.subarray(i * asked.dims, (i + 1) * asked.dims)));
    const pairs: [string, string][] = [];
    for (let l = 0; l + 1 < asked.links.length; l += 2) pairs.push([asked.ids[asked.links[l]!]!, asked.ids[asked.links[l + 1]!]!]);
    this.layout = new Layout(asked.ids, pairs, asked.dims, asked.seed, stood.size > 0 ? stood : undefined);
    if (asked.still) this.layout.alpha = 0;
    this.asked = asked.asked;
    this.quiet = stood.size === 0;
    this.told = false;
  }

  /** Whether there is more to work out, or to hand over. */
  get busy(): boolean {
    return this.layout !== null && (!this.layout.settled || !this.told);
  }

  /** Moves the layout for as long as `slice` allows (a step at least), and says what it came to: nothing where nothing was asked. */
  step(now: () => number, slice = SLICE): Told | null {
    const layout = this.layout;
    if (!layout || !this.busy) return null;
    const began = now();
    while (!layout.settled) {
      layout.tick();
      if (now() - began >= slice) break;
    }
    const settled = layout.settled;
    if (this.quiet && !settled) return { asked: this.asked, settled, along: alongOf(layout.alpha) };
    this.told = settled;
    return { asked: this.asked, pos: Float32Array.from(layout.pos), settled, along: 1 };
  }
}

/** Where things stood, `dims` numbers each in the order of `ids`: what the page keeps and hands back as `was`. */
export interface Stood {
  ids: string[];
  pos: Float32Array;
}

/**
 * Where everything stood that has stood anywhere: `newer`, and of `older`
 * whatever `newer` does not hold (a thing filtered out a moment ago), so
 * that a filter taken away again finds each where it was; never a place
 * not yet worked out.
 */
export function merged(newer: Stood, older: Stood | null | undefined, dims: number): Stood {
  // A place not yet laid out (what was new as the page drew before the worker answered) is no place.
  const placed = (pos: Float32Array, i: number) => Number.isFinite(pos[i * dims]);
  const ids: string[] = [];
  const at: number[] = [];
  newer.ids.forEach((id, i) => placed(newer.pos, i) && (ids.push(id), at.push(...newer.pos.subarray(i * dims, (i + 1) * dims))));
  const have = new Set(ids);
  older?.ids.forEach((id, i) => !have.has(id) && placed(older.pos, i) && (ids.push(id), at.push(...older.pos.subarray(i * dims, (i + 1) * dims))));
  return { ids, pos: Float32Array.from(at) };
}

/** How far along cooling a layout is, by how hot it is still: from 0 to 1. */
export function alongOf(alpha: number): number {
  return Math.min(1, Math.max(0, Math.log(Math.max(alpha, ALPHA_MIN)) / Math.log(ALPHA_MIN)));
}

// In a worker: each asking taken as it comes, and worked a slice at a time
// between them, so that a newer asking is heard before an older one is done.
const scope = globalThis as unknown as { WorkerGlobalScope?: unknown; onmessage: ((event: MessageEvent<Asked>) => void) | null; postMessage(told: Told, moved: Transferable[]): void };
if (typeof scope.WorkerGlobalScope !== 'undefined') {
  const working = new Working();
  let going = false;
  const go = () => {
    const told = working.step(() => performance.now());
    if (told) scope.postMessage(told, told.pos ? [told.pos.buffer] : []);
    going = working.busy;
    if (going) setTimeout(go, 0);
  };
  scope.onmessage = (event) => {
    working.ask(event.data);
    if (!going) {
      going = true;
      setTimeout(go, 0);
    }
  };
}
