// Search this panel (`side.seek`, card 1165): the keyboard put in the box of the side panel shown. The command is run
// from wherever the key was pressed, and the panel may be folded away then, its box not drawn: so it asks, and the box
// of whichever panel is drawn takes the keyboard as it is drawn or drawn again (`useSeekAsked`), once for each asking.

import { signal } from '@preact/signals';
import type { RefObject } from 'preact';
import { useEffect } from 'preact/hooks';

/** How many times the panel's box has been asked for: each asking is answered once, by the box drawn then. */
const asked = signal(0);
let answered = 0;

/** Asks the box of the side panel shown for the keyboard. */
export function askSeek(): void {
  asked.value += 1;
}

/** Whether an asking is still to be answered, where `now` were asked so far and `done` were answered: a pure step of `useSeekAsked`. */
export const seekWaits = (now: number, done: number): boolean => now > done;

/** A panel's box: given the keyboard, what it holds chosen, where it was asked for and has not been since it was last given it. */
export function useSeekAsked(box: RefObject<HTMLInputElement | null>): void {
  const now = asked.value;
  useEffect(() => {
    if (!seekWaits(now, answered) || !box.current) return;
    answered = now;
    box.current.focus();
    box.current.select();
  }, [now]);
}
