// The back line at the top of the drawer, and the trail it goes back along
// (`toolsback.ts`, as the Tools panel's: what they share is `backline.tsx`).
//
// A place here is what the drawer was handed (a card's form, somebody read
// about, a row's form), known by itself: two drawers of one card are two
// places. Whatever hands the drawer something else (`drawerSteps`, told by
// `drawerkept.ts` before what the drawer's scope kept is let go of) makes a
// step where the last press was inside the drawer and nothing was pressed
// elsewhere since (a press in a menu opened from inside it is inside it,
// `pressedAt`): a card gone to from a relation's menu opens on its board
// a moment after the press, the drawer put away and opened again on it.
// The step keeps what the drawer's scope held (the tab its card showed,
// what was typed), and going back hands the drawer what it held then with
// that put back. Anything else handed it (a card pressed on the board, a
// line of the inbox, an address), the drawer put away, or another tab
// shown, starts the trail afresh.

import { batch, signal } from '@preact/signals';
import { useLayoutEffect } from 'preact/hooks';
import { drawerSteps } from '../drawerkept.ts';
import { keptOf } from '../returned.ts';
import type { Scrolled } from '../returned.ts';
import { drawer } from '../store.ts';
import type { Drawer } from '../store.ts';
import { backFrom, cameBack, lineOf, pushed } from '../toolsback.ts';
import type { Places, Step } from '../toolsback.ts';
import { BackLine, drawnAnew, notTabs, pressedAt, tabShowing, useBackKey } from './backline.tsx';
import { scrollsIn } from './returned.tsx';

/** The drawer, as it is found on the page. */
const DRAWER = '.main > .drawer';

/** Each drawer by itself: a number each, kept no longer than the drawer is. */
const known = new WeakMap<Drawer, number>();
let made = 0;
const DRAWERS: Places<Drawer> = {
  key: (one) => {
    let number = known.get(one);
    if (number === undefined) known.set(one, (number = made += 1));
    return String(number);
  },
  // Whatever the drawer held is gone back to: a list in it (a table's rows) has no way back of its own here.
  thing: () => true,
};

/** A step, with what the drawer's scope held as it was left. */
type Left = Step<Drawer> & { kept?: Map<string, unknown> };

const trail = signal<Left[]>([]);
/** Counted each time a step here draws the drawer anew; what it is to be scrolled to is `scrollsNext`. */
const stepped = signal(0);
let scrollsNext: Scrolled[] | null = null;

/** Whether the last press was inside the drawer, and nothing else was pressed, typed outside it or gone to since. */
let armed = false;
if (typeof window !== 'undefined') {
  const inside = (event: Event) => pressedAt(event.target)?.closest(DRAWER) != null;
  window.addEventListener('click', (event) => void (armed = inside(event)), true);
  window.addEventListener('keydown', (event) => void (armed &&= inside(event)), true);
  window.addEventListener('popstate', () => void (armed = false));
}

const afresh = () => {
  if (trail.peek().length > 0) trail.value = [];
};

/** What the drawer held, as a step from it is to keep it: read while it is still on the page. */
function leftOf(was: Drawer, scope: string | null): Omit<Left, 'to'> {
  const root = document.querySelector(DRAWER);
  return { from: was, name: was.title, on: tabShowing(root, '.drawer-body').on, scrolls: root ? scrollsIn(root, notTabs) : [], kept: scope ? keptOf(scope) : undefined };
}

/**
 * What the drawer held as a press inside it put it away: a card gone to from
 * a relation's menu opens on its board, which puts the drawer away and
 * opens it again on that card, and that is one step.
 */
let away: Omit<Left, 'to'> | null = null;

drawerSteps.closed = (was, scope) => {
  away = armed && was ? leftOf(was, scope) : null;
  if (!away) afresh();
};

drawerSteps.replacing = (was, now, scope) => {
  const all = trail.peek();
  const pressed = armed;
  armed = false;
  const left = was ? null : away;
  away = null;
  // Handed back what the last step left, by the line, the keys, or a way back of its own: that step gone back on.
  if (cameBack(all, now, DRAWERS)) {
    const step = all.at(-1)!;
    batch(() => {
      trail.value = all.slice(0, -1);
      scrollsNext = step.scrolls;
      stepped.value += 1;
    });
    return step.kept;
  }
  // Not drawn again yet: what is on the page is what the drawer held, where it was not put away first.
  const from = pressed ? (was ? leftOf(was, scope) : left) : null;
  if (!from) {
    afresh();
    return undefined;
  }
  const next = pushed(all, { ...from, to: now }, DRAWERS);
  batch(() => {
    trail.value = next;
    // What was opened begins at its top, not where what it took the place of was scrolled.
    scrollsNext = [];
    stepped.value += 1;
  });
  return undefined;
};

/** Goes back one step, where the back line is offered. Says whether it did. */
function goBack(): boolean {
  const now = drawer.peek();
  const step = now && backFrom(trail.peek(), now, DRAWERS);
  if (!step) return false;
  // Told as any drawer handed over is (`drawerSteps.replacing`), which finds it the step gone back on.
  drawer.value = step.to.from;
  return true;
}

/** The way back to what the drawer held before, under its head, while there is one. */
export function DrawerBack({ now }: { now: Drawer }) {
  const step = lineOf(trail.value, now, DRAWERS);
  return step && <BackLine step={step} onBack={goBack} />;
}

/** For the frame: puts the drawer's parts where they were scrolled as a step draws it anew, and goes back with Alt and the left arrow. */
export function useDrawerSteps(): void {
  const count = stepped.value;
  useLayoutEffect(() => {
    const kept = scrollsNext;
    scrollsNext = null;
    return kept ? drawnAnew(() => document.querySelector(DRAWER), kept) : undefined;
  }, [count]);
  useBackKey(DRAWER, goBack);
}
