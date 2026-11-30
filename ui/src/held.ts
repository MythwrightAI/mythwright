// An edge that is held and dragged, paced to what the page can draw.
//
// A pointer says where it is far more often than a page is drawn, and
// each time an edge used to tell whoever kept the width, which drew the
// whole view again: a channel with a few hundred things said in it was
// drawn again at every step of a drag, and the edge trailed the pointer.
// Held this way, the width goes straight onto the layout, at most once
// a frame with the last place winning, and whoever keeps the width is
// told once, when the edge is let go. What the width may be is worked
// out once as the drag begins, not at every step.
//
// And where the page cannot be laid out again as fast as the screen is
// drawn (a board of a few hundred cards beside the side panel, in the
// desktop window's WebKit drawn without a GPU), laying it out at every
// frame leaves the edge far behind the pointer. So each frame drawn live
// is timed, from the width put on to the next frame, and once they run
// long (`runsLong`) the rest of the drag is a preview: only the edge's
// line moves, with the width beside it, and the page is laid out once,
// at the width it is let go at. A page that was slow once is slow again,
// so every drag after it on this page is a preview from the start.

export interface Holding {
  /** The pointer is at `x` now. */
  move(x: number): void;
  /** The edge was let go: what was last asked for is drawn, and is what it came to. */
  letGo(): number;
  /** The drag was called off: it is as wide as when it was taken hold of. */
  callOff(): number;
}

export interface Held {
  /** How wide it was when it was taken hold of, and where the pointer was. */
  width: number;
  x: number;
  /** Which way makes it wider: 1 where the edge is its right, -1 where it is its left. */
  towards: 1 | -1;
  /** The width it may have for the one that was asked. */
  fit: (asked: number) => number;
  /** Puts a width straight onto the layout. */
  draw: (width: number) => void;
  /**
   * Shows a width without laying anything out, `laid` being the one the layout has: the edge's line moved by a
   * transform, the width said beside it. An edge without it is always drawn live.
   */
  show?: (width: number, laid: number) => void;
  /** Takes away what `show` put up, as the width it came to is drawn. */
  unshow?: () => void;
  /** Asks to be called at the next frame, with the time it began, and takes the asking back: the browser's, but for a test. */
  frame?: (work: (at: number) => void) => number;
  unframe?: (asked: number) => void;
}

/** A frame longer than this missed at least three of a 60 Hz screen's: drawn at under 17 a second. */
export const LONG_FRAME = 60;
/** How many frames in a row over `LONG_FRAME` say the page cannot keep up: a quarter of a second at the least. */
export const LONG_RUN = 4;
/** A frame longer than this is longer than the checks allow any frame of a live drag (`sideedge.mjs`), by itself. */
export const VERY_LONG_FRAME = 150;

/**
 * Whether the frames drawn live so far in a drag ran long, each timed from the frame the width was put on in to
 * the next (the times the browser gives each frame, which are the screen's: 16.7 ms where it keeps up, 33.3
 * where it missed one, 50 where it missed two): `LONG_RUN` in a row over `LONG_FRAME`, or one over
 * `VERY_LONG_FRAME`. The first is not counted: it is where the page takes on what an edge being held looks like
 * (`holding`), once. Frames missed now and then, even several in a row, are what a page that keeps up does on a
 * busy machine: the Tools panel's edge beside two thousand things said, in Chromium with the machine's load at
 * 26, drew five frames of 50 ms in a row, and is to stay live. A page that cannot keep up misses three or more at
 * every frame: the board beside the side panel in Chromium slowed ten times takes 80 to 160 ms a frame, and it
 * is longer in WebKit drawn without a GPU.
 */
export function runsLong(frames: readonly number[]): boolean {
  const counted = frames.slice(1);
  return counted.some((took, nth) => took > VERY_LONG_FRAME || (nth >= LONG_RUN - 1 && counted.slice(nth - LONG_RUN + 1, nth + 1).every((one) => one > LONG_FRAME)));
}

/** Whether this page's edges are previews from the start, as they are once frames of a drag ran long; and each frame of the last drag drawn live, for the checks. */
export const paced = { preview: false, frames: [] as number[] };

if (typeof window !== 'undefined') (window as unknown as { __held: typeof paced }).__held = paced;

/** Takes hold of an edge. Nothing is drawn until the pointer moves. */
export function hold(held: Held): Holding {
  const frame = held.frame ?? ((work) => requestAnimationFrame(work));
  const unframe = held.unframe ?? ((asked) => cancelAnimationFrame(asked));
  const show = held.show;
  let previewing = show !== undefined && paced.preview;
  let wanted = held.width;
  let drawn = held.width;
  let shown = held.width;
  let showing = false;
  let asked: number | null = null;
  let timing: number | null = null;
  const frames: number[] = (paced.frames = []);
  const timed = (began: number) => (at: number) => {
    timing = null;
    frames.push(at - began);
    if (!previewing && runsLong(frames)) previewing = paced.preview = true;
  };
  const draw = (at: number) => {
    asked = null;
    if (previewing && show) {
      if (wanted === shown) return;
      shown = wanted;
      showing = true;
      show(shown, drawn);
      return;
    }
    if (wanted === drawn) return;
    drawn = shown = wanted;
    held.draw(drawn);
    if (show && timing === null) timing = frame(timed(at));
  };
  const settle = (width: number) => {
    if (asked !== null) unframe(asked);
    if (timing !== null) unframe(timing);
    asked = timing = null;
    if (showing) held.unshow?.();
    showing = false;
    wanted = shown = width;
    if (wanted !== drawn) {
      drawn = wanted;
      held.draw(drawn);
    }
    return drawn;
  };
  return {
    move(x) {
      wanted = held.fit(held.width + (x - held.x) * held.towards);
      if (asked === null) asked = frame(draw);
    },
    letGo: () => settle(wanted),
    callOff: () => settle(held.width),
  };
}

/**
 * An edge moved without anything being laid out: its line, by a transform `by` across, lit, with `width` said
 * beside the pointer, which is `down` from the edge's top. What says it is of a size of its own, so changing its words
 * lays out only it.
 */
export function showWidth(edge: HTMLElement, by: number, width: number, down: number): void {
  edge.classList.add('previewing');
  edge.style.transform = `translateX(${by}px)`;
  const says = edge.querySelector<HTMLElement>('.edge-says');
  if (says) {
    says.textContent = `${width} px`;
    says.style.transform = `translateY(${Math.max(0, Math.round(down) - 32)}px)`;
  }
}

/** The edge back where the layout has it, as what it was let go at is laid out. */
export function unshowWidth(edge: HTMLElement): void {
  edge.classList.remove('previewing');
  edge.style.removeProperty('transform');
}

/** What was in sight at the foot of a list that scrolls, and how far its foot was from the list's. */
interface Kept {
  list: Element;
  seen: Element;
  from: number;
}
let keeping: Kept[] = [];

/** How far the foot of what was in sight is from the foot of its list now. */
function footOf(one: Kept): number {
  return one.list.getBoundingClientRect().bottom - one.seen.getBoundingClientRect().bottom;
}

/**
 * Puts each list that scrolls back where it was read from: what was in
 * sight at its foot is at its foot again. What is out of sight in such a
 * list is not laid out (`inview.ts`), so its height is what it last was or
 * a guess, and the list would slip as an edge is held.
 */
export function keepPlace(): void {
  for (const one of keeping) {
    if (!one.seen.isConnected) continue;
    const slipped = footOf(one) - one.from;
    if (Math.abs(slipped) >= 1) one.list.scrollTop -= slipped;
  }
}

/**
 * While an edge is held the pointer keeps the shape of one over whatever
 * it crosses, nothing is selected on the way, and every list of things
 * said keeps its place: taken hold of, where each is read from is noted;
 * let go, each is put back there once everything is laid out again.
 */
export function holding(on: boolean): void {
  if (on) {
    keeping = [...document.querySelectorAll('.messages')].flatMap((list) => {
      const foot = list.getBoundingClientRect().bottom;
      // The last thing said that begins above the foot of the list is what is read at its foot.
      const seen = [...list.children].reverse().find((each) => each.getBoundingClientRect().top < foot);
      return seen ? [{ list, seen, from: foot - seen.getBoundingClientRect().bottom }] : [];
    });
  }
  document.documentElement.classList.toggle('edge-held', on);
  keepPlace();
  if (!on) keeping = [];
}
