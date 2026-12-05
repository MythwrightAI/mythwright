// What the Tools panel's way back (`toolsback.tsx`) and the drawer's
// (`drawerback.tsx`) share: the line itself, which press is being answered,
// what tab showed inside what is left, Alt and the left arrow, and putting
// back where what is gone back to was scrolled while it is read again. The
// trail they go back along is `toolsback.ts`.

import { useEffect } from 'preact/hooks';
import { FRAMES } from '../returned.ts';
import type { Scrolled } from '../returned.ts';
import { goesBack, holdAt, lineWords } from '../toolsback.ts';
import type { Step } from '../toolsback.ts';
import { partAt } from './returned.tsx';
import { openedFrom } from './rowmenu.tsx';
import { useAwayRef } from '../away.ts';

/**
 * Where a press or a key was, as a way back goes by: one in the menu is in
 * what opened it, so that a card gone to from a relation's menu in the
 * drawer (Go to card) is a step from the drawer, as a press in it is.
 * Read as the press begins, while the menu is still open.
 */
export function pressedAt(target: EventTarget | null): Element | null {
  if (!(target instanceof Element)) return null;
  return target.closest('.row-menu') ? (openedFrom() ?? target) : target;
}

/** The press the window is dispatching now, while it is, and where it was (`pressedAt`). */
let press: Event | null = null;
let at: Element | null = null;
if (typeof window !== 'undefined')
  window.addEventListener(
    'click',
    (event) => {
      press = event;
      at = pressedAt(event.target);
    },
    true,
  );

/** What the press being dispatched now was in, of what `selector` finds; nothing once it is over or where it was elsewhere. */
export function pressedIn(selector: string): Element | null {
  if (press === null || press.eventPhase === Event.NONE || at === null) return null;
  return at.closest(selector);
}

/**
 * The tab showing inside what is in `root` (a card's Comments), by what is
 * kept of it (`data-tab`) and what it is called: one under `within`, so
 * that a row of tabs of `root`'s own (the panel's) is not taken for it.
 */
export function tabShowing(root: Element | null, within: string): { which: string | null; on: string | null } {
  const tab = root?.querySelector(`${within} [role="tablist"] [role="tab"][aria-selected="true"]`);
  // Called by its name, without how many it holds beside it.
  return { which: tab?.getAttribute('data-tab') ?? null, on: (tab?.getAttribute('data-name') ?? tab?.textContent)?.trim() || null };
}

/** The way back, at the top of what it goes back in: what it goes back to and the tab it was on, and "Back to …" to whoever hears it read. */
export function BackLine({ step, onBack }: { step: Step<unknown>; onBack: () => void }) {
  const { shows, says } = lineWords(step);
  return (
    <button type="button" class="ghost tools-back" aria-label={says} title={`${says} (Alt+←)`} onClick={onBack}>
      <span aria-hidden="true">←</span>
      <span class="truncate">{shows}</span>
    </button>
  );
}

/** Whether a key pressed here is being typed into something. */
const typing = (target: EventTarget | null): boolean => target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));

/**
 * Goes back with Alt and the left arrow (`back`, which says whether it
 * did) while the keyboard is in what `selector` finds or nowhere (a name
 * pressed and gone from the page leaves it nowhere), never while
 * something is being typed, and not where something else went back already.
 */
export function useBackKey(selector: string, back: () => boolean): void {
  const awayRef = useAwayRef();
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      if (event.defaultPrevented || !goesBack(event, typing(event.target))) return;
      const at = document.activeElement;
      if (at && at !== document.body && !at.closest(selector)) return;
      if (back()) event.preventDefault();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
}

/** The parts of what is found to leave out of where it was scrolled: its rows of tabs, which keep themselves in view. */
export const notTabs = (part: Element): boolean => part.closest('[role="tablist"]') !== null;

/** How long what was gone back to is held where it was scrolled while it is drawn: a card is read again before it is as long as it was. */
const HOLD = FRAMES * 2;

/**
 * What is found, drawn anew by a step: each part at its top, then those
 * kept put back where they were scrolled and held there, a frame at a
 * time, until the reader does anything or `HOLD` frames have passed. Says
 * how to end it.
 */
export function drawnAnew(find: () => Element | null, kept: Scrolled[]): () => void {
  const root = find();
  if (!root) return () => {};
  for (const one of [root, ...root.querySelectorAll('*')]) if (one.scrollTop !== 0) one.scrollTop = 0;
  if (kept.length === 0) return () => {};
  const ends = ['wheel', 'pointerdown', 'keydown', 'touchstart'];
  let frames = 0;
  let frame = 0;
  const done = () => {
    cancelAnimationFrame(frame);
    for (const what of ends) window.removeEventListener(what, done, true);
  };
  const look = () => {
    const now = find();
    if (now)
      for (const one of kept) {
        const part = partAt(now, one);
        const what = holdAt(one, part && { top: part.scrollTop, left: part.scrollLeft, most: part.scrollHeight - part.clientHeight, mostLeft: part.scrollWidth - part.clientWidth });
        if (typeof what === 'object') part!.scrollTo(what.left, what.top);
      }
    if ((frames += 1) >= HOLD) done();
    else frame = requestAnimationFrame(look);
  };
  for (const what of ends) window.addEventListener(what, done, true);
  look();
  return done;
}
