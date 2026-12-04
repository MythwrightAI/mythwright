// A process's steps laid out, as its page's Steps tab and the row of
// boxes over a run draw them (card 904): from `GET /api/processes/{id}/steps`
// (`runs::laid`), each flow's steps as its blueprint lays them out or as
// they were learned from its runs; and a run's own steps set on them, so
// that each box says how its step stands in that run, one the run never
// decided not run, and one nothing lays out drawn where it began.
//
// Functions of plain values, with their cases in `laidout.test.ts`.

import type { Run, Step } from './gave.ts';

/** One step of a flow, with what it came to in the runs read. */
export interface Counted {
  key: string;
  says?: string;
  ended: number;
  failed: number;
  not_run: number;
}

/** One flow's steps, as the daemon lays them out. */
export interface Flow {
  flow: string;
  laid_out: boolean;
  housekeeping: boolean;
  runs: number;
  steps: Counted[];
  more: number;
}

/** A process's steps by flow, and how many of its runs they were counted over. */
export interface LaidOut {
  flows: Flow[];
  runs: number;
}

/** How a box stands in a run. */
export type Lit = Step['status'] | 'not run';

/** One box of the row over a run. */
export interface Box {
  key: string;
  says: string;
  lit: Lit;
  /** The step of the run it stands for, the first where it stands for several. */
  step: string | null;
  /** Nothing lays it out: the run decided it, and it is drawn where it began. */
  extra: boolean;
}

/** Which flow a run is of, by the name its steps are laid out under. */
export const flowOf = (run: Pick<Run, 'flow'>): string => (run.flow.startsWith('on.') ? run.flow.slice(3) : run.flow);

/** Whether the step laid out as `laid` stands for `key`: the same key, or, where `laid` ends in `-`, any it begins. */
export const standsFor = (laid: string, key: string): boolean => (laid.endsWith('-') ? key.startsWith(laid) : laid === key);

/** How the steps a laid out key stands for stand, worst first. */
function worst(steps: readonly Step[]): Lit {
  const rank: Record<Step['status'], number> = { failed: 4, running: 3, cancelled: 2, ok: 1, skipped: 0 };
  return steps.reduce<Lit>((was, one) => (was === 'not run' || rank[one.status] > rank[was as Step['status']] ? one.status : was), 'not run');
}

/**
 * The boxes over `run`: its flow's steps as laid out, each lit by the run's steps it stands for, and each step the run
 * decided that nothing lays out, after the box laid out before it began. Nothing where the flow has no steps.
 */
export function boxesOf(laid: LaidOut | null, run: Pick<Run, 'flow' | 'steps'>): Box[] {
  const flow = laid?.flows.find((one) => one.flow === flowOf(run));
  const steps = run.steps ?? [];
  const boxes: Box[] = (flow?.steps ?? []).map((one) => {
    const mine = steps.filter((step) => standsFor(one.key, step.step));
    return { key: one.key, says: one.says ?? '', lit: worst(mine), step: mine[0]?.step ?? null, extra: false };
  });
  steps.forEach((step, at) => {
    if (boxes.some((box) => !box.extra && standsFor(box.key, step.step))) return;
    // After the last box whose step began before it: where it began among the others.
    const before = steps.slice(0, at).map((one) => one.step);
    let place = 0;
    boxes.forEach((box, nth) => {
      if (box.step !== null && before.includes(box.step)) place = nth + 1;
    });
    boxes.splice(place, 0, { key: step.step, says: '', lit: step.status, step: step.step, extra: true });
  });
  return boxes;
}

/** A box's state, in a word, as its tip and its row's Status say it. */
export function litSaid(lit: Lit): string {
  const said: Record<Lit, string> = { ok: 'Ended', failed: 'Failed', running: 'Running', skipped: 'Skipped', cancelled: 'Cancelled', 'not run': 'Not run' };
  return said[lit];
}
