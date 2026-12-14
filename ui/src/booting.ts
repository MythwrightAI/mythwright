// A quiet screen while the client starts, and again while the daemon is away under an open page (card 869, the owner:
// "a sleek minimalist loading screen that fades in and out when the content is ready"). The mark, grey, on the theme's
// ground, and nothing else; no spinner, no colour. It is in the page before anything of the client has loaded
// (`index.html`, its look in `booting.css`, which the page's style sheet carries in its head) and fades in only once
// loading has taken a moment (`BOOTING_WAITS`), so a quick start shows nothing of it; it fades out once the first view
// has been drawn whole (`booted`, from `main.tsx`), or at once where the client could not start, to say so. Where the
// daemon is not answering an open page (it is being started again), `views/restarting.tsx` puts the same screen over
// the page, saying what it waits on, until the events arrive again. The mark is still (card 987). It goes as a slight,
// calm fade, nothing else moving (card 938, the owner: "just a very slight fade nothing crazy"); where less movement is
// asked for, a shorter one, since a fade moves nothing, and where the engine has no `animate`, the same fade as a
// transition of its opacity.

// **An animation of the mark** is kept ready and drawn nowhere today (card 987: still for now, with the ability to
// animate kept). It goes in by the screen saying `data-animate`: on `#booting` in `index.html` for the start, and on
// the `.booting-again` of `views/restarting.tsx` for the daemon away. Its keyframes and what each stroke does are in
// `booting.css` under `.booting[data-animate]` (card 974's wave is there). Whatever goes in **must stop with the
// fade**: `goes` puts `.booting-going` on the screen as it begins to fade, and the style sheet pauses every stroke's
// animation under it, so nothing moves in the mark while it goes, and it must be `none` where less motion is asked for.
// `scripts/booting.mjs` sets the attribute itself to hold both, and holds that, unset, nothing in the screen moves.

// **A factory's own loading screen** (card 1205, `shaped::booted`): `start/booting.svg` of the application project is put
// in the page by the daemon in place of the mark (`#booting` then says `data-own`, and the mark's size and colour here
// are not worn by it), and `start/booting.css` as a `<style id="booting-own">` in the head, so both are there from the
// first frame. Its animations are its own, and go as the screen goes; its sheet is taken away with the screen.
// `scripts/ownbooting.mjs` holds it.

// **What the screen says** (card 1310, `kernel::booting`): a line at a time under the mark, from `start/booting.txt` of the
// application project (the lines that ship where there is none), put in the screen by the daemon as `#booting-lines`, a
// `<span>` of text each, and shown in turn by the style it puts in the head (`#booting-lines-sheet`): nothing of the
// client's runs for it, so it is there from the first frame. It goes with the screen, its sheet with the factory's own,
// and stops changing as the screen fades (`booting.css`). `scripts/bootinglines.mjs` holds it.

import { still as lessMotion } from './reduced.ts';

/** How long loading goes on before the screen begins to come, in milliseconds: the style sheet's delay too. */
export const BOOTING_WAITS = 400;
/** How long the screen takes to go, in milliseconds: a slight fade, easing out. */
export const BOOTING_GOES = 300;
/** How long it takes where less movement is asked for: shorter, but still a fade and not a cut. */
export const BOOTING_GOES_STILL = 120;

/**
 * How long a screen at `opacity` takes to go (card 1322): the part of the whole fade that is left of it, so one that had
 * come a little way goes in as little of the time, and one that was whole in all of it.
 */
export function goesIn(opacity: number, still: boolean): number {
  const whole = still ? BOOTING_GOES_STILL : BOOTING_GOES;
  return Math.round(whole * Math.min(1, Math.max(0, opacity)));
}

/**
 * Has `screen` go: faded out from where it stands, in as much of the fade's time as it had come (`goesIn`), then
 * `gone`; at once only where it was never seen. It takes no press as it goes (`.booting-going`, card 1322): what is
 * under it was drawn, and a press is the page's. The start's screen is taken off the page (`remove`); one a view draws
 * is put away by the view, told by `gone`.
 */
export function goes(screen: HTMLElement | null, gone?: () => void, remove = true): void {
  if (!screen?.isConnected) return gone?.();
  const now = Number(getComputedStyle(screen).opacity);
  const off = () => {
    if (remove) screen.remove();
    gone?.();
  };
  if (now < 0.01) return off();
  const duration = goesIn(now, lessMotion());
  screen.style.animation = 'none';
  screen.style.opacity = String(now);
  screen.classList.add('booting-going');
  if (typeof screen.animate === 'function') {
    screen.animate([{ opacity: now }, { opacity: 0 }], { duration, easing: 'ease-out', fill: 'forwards' }).finished.then(off, off);
    return;
  }
  // No `animate` in this engine: the same fade as a transition, begun from where it stands once that is drawn. A
  // transition that never ends (a page hidden meanwhile) is not waited on past its time and a frame or two.
  let ended = false;
  const end = () => {
    if (ended) return;
    ended = true;
    off();
  };
  screen.addEventListener('transitionend', end, { once: true });
  requestAnimationFrame(() => {
    screen.style.transition = `opacity ${duration}ms ease-out`;
    screen.style.opacity = '0';
    setTimeout(end, duration + 100);
  });
}

/**
 * The sheet of the factory's own loading screen (`start/booting.css`), which the daemon puts in the page's head with its
 * picture (`shaped::booted`): worn while the screen shows, and taken away with it, so that it is worn by nothing else.
 */
const ownSheet = (): void => {
  document.getElementById('booting-own')?.remove();
  // And the style that shows the screen's lines in turn (`kernel::booting::sheet`), worn by nothing else either.
  document.getElementById('booting-lines-sheet')?.remove();
};

/** The first view is drawn whole, or the client could not start (`failed`): the start's screen goes. */
export function booted(failed = false): void {
  if (typeof document === 'undefined') return;
  const screen = document.getElementById('booting');
  if (failed) {
    screen?.remove();
    return ownSheet();
  }
  // At once (card 1322): what was rendered is in the page, and an animation begins with the first frame painted, which
  // paints what was rendered under it, so nothing half drawn shows through; one never seen is taken away before that
  // frame. Two frames waited first were some 30 ms of every start, and at a quarter of the speed some 120.
  goes(screen, ownSheet);
}
