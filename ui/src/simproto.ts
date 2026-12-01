// How a page in a frame is played by the client's keys: a visual an agent
// made, or a simulation of a project's (a sandbox) drawn among a page's
// words. A frame is a place of its own (`livepage.tsx`), which the client
// cannot reach into, so they talk by `postMessage`, and a page that follows
// this is played by keys whether or not it has the keyboard itself
// (`docs/working/visuals.md` says it for whoever writes one):
//
//   to it    { <id>: 'sim', do: 'toggle' | 'play' | 'pause' | 'step' | 'next' | 'prev' | 'restart' | 'speed' | 'seek', value? }
//   from it  { <id>: 'sim', state: { playing, step, speed, n, steps?, speeds?, at? } }
//
// where `<id>` is the product's id (`brand.toml`), which the client reads
// from `/api/meta` and hands in as `key`, the name being written once.
//
// It answers every message with its state, one whose `do` it does not know
// too, and says it again whenever it changes by itself. Visuals made before
// it spoke an older tongue, `{ visual: 'play' | 'pause' | 'seek', at }` and
// `{ visual: 'time', at, playing }`, which is still understood and spoken to
// them. This is the pure part, with its cases (`simproto.test.ts`); the
// frames themselves are `simframes.ts`.

/** What the client tells a page to do. */
export type SimDo = 'toggle' | 'play' | 'pause' | 'step' | 'next' | 'prev' | 'restart' | 'speed' | 'seek';

/** How a page stands, as it last said. What it did not say is `null`. */
export interface SimState {
  playing: boolean;
  /** The step of its lesson it is at, from 1. */
  step: number | null;
  /** How many steps its lesson has. */
  steps: number | null;
  /** How fast it plays, in its own measure. */
  speed: number | null;
  /** The speeds it has, slowest first, which 1, 2 and 3 name. */
  speeds: number[] | null;
  /** A figure of its own it says for whoever reads it (a fan-out says how wide). */
  n: number | null;
  /** How far through it is, from 0 to 1. */
  at: number | null;
}

/** Which tongue a page speaks: this protocol, or the one visuals spoke before it. */
export type Dialect = 'sim' | 'visual';

export interface Heard {
  dialect: Dialect;
  state: SimState;
}

/** What the client says to a page as it is drawn, to learn whether it follows the protocol: it answers with its state. */
export const helloOf = (key: string): Record<string, unknown> => ({ [key]: 'sim' });

/** How far h, l and the arrows scrub, of the whole. */
export const SCRUB = 0.05;

const figure = (value: unknown): number | null => (typeof value === 'number' && Number.isFinite(value) ? value : null);
const fraction = (value: unknown): number | null => {
  const said = figure(value);
  return said === null ? null : Math.min(1, Math.max(0, said));
};

/** What a page said, read: its state in either tongue; `null` for anything else it, or anything, said. */
export function heardFrom(said: unknown, key: string): Heard | null {
  if (!said || typeof said !== 'object') return null;
  const one = said as Record<string, unknown>;
  if (one[key] === 'sim' && one.state && typeof one.state === 'object') {
    const state = one.state as Record<string, unknown>;
    const speeds = Array.isArray(state.speeds) ? state.speeds.filter((speed): speed is number => figure(speed) !== null) : [];
    return {
      dialect: 'sim',
      state: {
        playing: state.playing === true,
        step: figure(state.step),
        steps: figure(state.steps),
        speed: figure(state.speed),
        speeds: speeds.length > 0 ? speeds : null,
        n: figure(state.n),
        at: fraction(state.at),
      },
    };
  }
  if (one.visual === 'time' && figure(one.at) !== null) {
    return { dialect: 'visual', state: { playing: one.playing === true, step: null, steps: null, speed: null, speeds: null, n: null, at: fraction(one.at) } };
  }
  return null;
}

/** The value `speed` is told for the key 1, 2 or 3: that one of the speeds it said it has, or the figure itself where it said none. */
export function speedFor(state: SimState, level: number): number {
  return state.speeds?.[level - 1] ?? state.speeds?.at(-1) ?? level;
}

/** Where scrubbing by `by` (a share of the whole, back where it is less than 0) takes a page that said how far through it is. */
export function scrubbed(state: SimState, by: number): number | null {
  return state.at === null ? null : Math.min(1, Math.max(0, Math.round((state.at + by) * 1000) / 1000));
}

/**
 * The message that tells a page of `dialect`, standing as it last said, to do `what` (`value` for `speed` and `seek`);
 * `null` where it cannot be told it: a visual of the older tongue knows only play, pause and where to go.
 */
export function toldAs(key: string, dialect: Dialect, what: SimDo, state: SimState, value?: number): Record<string, unknown> | null {
  if (dialect === 'sim') return value === undefined ? { [key]: 'sim', do: what } : { [key]: 'sim', do: what, value };
  switch (what) {
    case 'toggle':
      return { visual: state.playing ? 'pause' : 'play' };
    case 'play':
    case 'pause':
      return { visual: what };
    case 'seek':
      return value === undefined ? null : { visual: 'seek', at: value };
    case 'restart':
      return { visual: 'seek', at: 0 };
    default:
      return null;
  }
}

/** What a page's state says, in a line beside it: whether it plays, the step it is at and how fast. */
export function stateSaid(state: SimState): string {
  const parts = [state.playing ? 'Playing' : 'Paused'];
  if (state.step !== null) parts.push(state.steps !== null ? `step ${state.step} of ${state.steps}` : `step ${state.step}`);
  if (state.at !== null && state.step === null) parts.push(`${Math.round(state.at * 100)}% through`);
  if (state.speed !== null) parts.push(`speed ${state.speed}×`);
  return parts.join(' · ');
}

/**
 * Which of a page's `count` visuals and simulations, in the order they stand, `]v` (`step` 1) or `[v` (-1) goes to from
 * the one at `at` (`null` where none has the keyboard: from `before`, the first that stands below the top of what is
 * shown, or past the last); `null` past either end, as Vim's motions stop there.
 */
export function stopAfter(count: number, at: number | null, step: 1 | -1, before = 0): number | null {
  if (count === 0) return null;
  const next = at === null ? (step === 1 ? before : before - 1) : at + step;
  return next >= 0 && next < count ? next : null;
}
