// A quiet screen while the client starts, and again while the daemon is away under an open page (card 869, the owner:
// "a sleek minimalist loading screen that fades in and out when the content is ready"). The mark, grey, on the theme's
// ground, and nothing else; no spinner, no colour. It is in the page before anything of the client has loaded
// (`index.html`, its look in `booting.css`, which the page's style sheet carries in its head) and fades in only once
// loading has taken a moment (`BOOTING_WAITS`), so a quick start shows nothing of it; it fades out once the first view
// has been drawn whole (`booted`, from `main.tsx`), or at once where the client could not start, to say so. Where the
// daemon is not answering an open page (it is being started again), `views/restarting.tsx` puts the same screen over
// the page, saying what it waits on, until the events arrive again. Where less movement is asked for it appears and
// goes without fading.

import { still as lessMotion } from './tabheld.ts';

/** How long loading goes on before the screen begins to come, in milliseconds: the style sheet's delay too. */
export const BOOTING_WAITS = 400;
/** How long the screen takes to go, in milliseconds. */
export const BOOTING_GOES = 200;

/**
 * Has `screen` go: faded out from where it stands, then `gone`; at once where it was never seen or nothing fades. The
 * start's screen is taken off the page (`remove`); one a view draws is put away by the view, told by `gone`.
 */
export function goes(screen: HTMLElement | null, gone?: () => void, remove = true): void {
  if (!screen?.isConnected) return gone?.();
  const now = Number(getComputedStyle(screen).opacity);
  const off = () => {
    if (remove) screen.remove();
    gone?.();
  };
  if (now < 0.01 || lessMotion() || typeof screen.animate !== 'function') return off();
  screen.style.animation = 'none';
  screen.style.opacity = String(now);
  screen.classList.add('booting-going');
  screen.animate([{ opacity: now }, { opacity: 0 }], { duration: BOOTING_GOES, easing: 'ease-in', fill: 'forwards' }).finished.then(off, off);
}

/** The first view is drawn whole, or the client could not start (`failed`): the start's screen goes. */
export function booted(failed = false): void {
  if (typeof document === 'undefined') return;
  const screen = document.getElementById('booting');
  if (failed) return void screen?.remove();
  // Drawn, and then a frame painted with it: what was rendered is on the screen before the screen over it goes.
  requestAnimationFrame(() => requestAnimationFrame(() => goes(screen)));
}
