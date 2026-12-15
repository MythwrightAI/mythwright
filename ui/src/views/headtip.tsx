// A tip that stands over what it is the tip of and never under it: a column head's, which says what the column is for
// (card 1461; the browser's own, from a `title`, was drawn under the pointer and sat over the table's first row). Pointed
// at a moment, as the browser's own is, it shows above the head, as wide as its words need and no wider than the
// window; pressed, left or scrolled away from, it goes. A screen reader hears the words as the head's description.

import { createPortal } from 'preact';
import type { VNode } from 'preact';
import { useEffect, useId, useRef, useState } from 'preact/hooks';

/** How long a head is pointed at before its tip shows, as long as the browser's own waits. */
const WAIT = 500;
/** How far above the head the tip stands. */
const GAP = 4;
/** The widest a tip is. */
const WIDEST = 320;

/** Where the tip stands: its left edge, and how far its foot is from the window's foot. */
interface At {
  left: number;
  bottom: number;
}

/** What a head with a tip of `words` is given: what it listens to and the id of its description, and the tip, drawn beside it. */
export function useAboveTip(words: string | null): { on: Record<string, unknown>; tip: VNode | null; hush: () => void } {
  const id = useId();
  const [at, setAt] = useState<At | null>(null);
  const timer = useRef<number | null>(null);
  const hush = () => {
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = null;
    setAt(null);
  };
  useEffect(() => hush, []);
  useEffect(() => {
    if (!at) return;
    // Scrolled, or the window changed, the head is somewhere else: the tip goes rather than stand over something.
    window.addEventListener('scroll', hush, true);
    window.addEventListener('resize', hush);
    return () => {
      window.removeEventListener('scroll', hush, true);
      window.removeEventListener('resize', hush);
    };
  }, [at !== null]);
  if (!words) return { on: {}, tip: null, hush };
  const point = (event: PointerEvent) => {
    if (event.pointerType === 'touch') return;
    const head = event.currentTarget as HTMLElement;
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      timer.current = null;
      if (!head.isConnected) return;
      const box = head.getBoundingClientRect();
      setAt({ left: Math.max(4, Math.min(box.left, window.innerWidth - WIDEST - 4)), bottom: window.innerHeight - box.top + GAP });
    }, WAIT);
  };
  return {
    hush,
    on: { onPointerEnter: point, onPointerLeave: hush, onPointerDown: hush, onKeyDown: hush, 'aria-describedby': id },
    tip: (
      <>
        <span id={id} hidden>
          {words}
        </span>
        {at &&
          createPortal(
            <div class="head-tip" role="tooltip" style={{ left: `${at.left}px`, bottom: `${at.bottom}px`, maxWidth: `${WIDEST}px` }}>
              {words}
            </div>,
            document.body,
          )}
      </>
    ),
  };
}
