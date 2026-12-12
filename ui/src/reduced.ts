// Whether less movement is asked for (card 1317): one signal the whole client
// reads, kept as the system's setting is changed while the page is open.
//
// The style sheet asks the same question in its own `@media
// (prefers-reduced-motion: reduce)` rules, which stay where they are: this is
// for what moves from code (a tab settling, a mark sliding under a tab, a
// row scrolled smoothly, a card flown to its column, a screen fading). Each
// of those asked the browser again in a function of its own, four times in
// the same words; now they read this, and one setting changed mid-way is
// heard by every one at once.

import { signal } from '@preact/signals';
import type { ReadonlySignal } from '@preact/signals';

/** The question, in the words the style sheet asks it in. */
export const REDUCED = '(prefers-reduced-motion: reduce)';

/** What a media query answers, as much of it as is read here. */
export interface Asked {
  matches: boolean;
  addEventListener(type: 'change', listener: (event: { matches: boolean }) => void): void;
}

/** A signal of what `asked` answers, kept as it changes; never true where nothing can be asked (no window). */
export function following(asked: Asked | null): ReadonlySignal<boolean> {
  const held = signal(asked?.matches ?? false);
  asked?.addEventListener('change', (event) => (held.value = event.matches));
  return held;
}

/** Whether less movement is asked for just now. */
export const lessMotion = following(typeof matchMedia === 'function' ? matchMedia(REDUCED) : null);

/** Whether less movement is asked for: then what would move is where it goes at once. */
export const still = (): boolean => lessMotion.value;
