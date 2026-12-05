// One thing at a time at the right of the page (card 881; the owner, 2026-12-03: "we can technically open two drawers
// at once, I'd prefer just one active at a time"). The drawer and a Tools panel beside a channel or a table are one
// place: whichever was opened last is the one there. A panel coming puts away a drawer open beside it; a drawer opened
// beside the page a panel is of puts that panel away. Each goes as it goes when somebody puts it away, its still copy
// going out as the other comes in (card 874).
//
// A panel put away by a drawer that was opened by a press inside it (a row an automation acted on, a blueprint's
// settings beside a channel, what a line of its Details makes) comes back when that drawer is put away, as it was left
// (at the part it showed): the drawer was a step into the panel, and putting it away goes back a step, one at a time
// still. A drawer opened from anywhere else (a row of the table, a card) is what was opened last, and the panel stays
// put away. Not where the drawer went with its tab as another tab was shown, nor where the panel was opened again
// meanwhile.

import { effect } from '@preact/signals';
import { useEffect, useRef } from 'preact/hooks';
import { drawerOpened, drawerOwner } from '../drawerkept.ts';
import { shifting } from '../drawerleaves.ts';
import { active, drawer } from '../store.ts';
import { useScope } from './returned.tsx';

/** What the last press was on (a pointer, or a key), heard before anything it does. */
let pressed: EventTarget | null = null;
if (typeof window !== 'undefined') {
  for (const kind of ['pointerdown', 'keydown']) window.addEventListener(kind, (event) => void (pressed = event.target), true);
}
/** Whether the last press was inside a Tools panel. */
const pressedInPanel = (): boolean => pressed instanceof Element && pressed.closest('.table-tools, aside.context') !== null;

/**
 * For a panel that is `beside` the page of the tab drawing it now: `away` is how it is put away, `back` how it is
 * brought back. Opened, it puts the drawer away; a drawer opened afresh beside this tab (never one given back to it)
 * has it put away, and brought back once that drawer is put away where a press inside the panel opened it.
 */
export function useOneAtATime(beside: boolean, away: () => void, back: () => void): void {
  const scope = useScope();
  const was = useRef(beside);
  // Put away by a drawer that is still open, to be brought back when it is put away.
  const displaced = useRef(false);
  const backNow = useRef(back);
  backNow.current = back;
  useEffect(() => {
    if (beside && !was.current) {
      displaced.current = false;
      if (drawer.peek() !== null) drawer.value = null;
    }
    was.current = beside;
  }, [beside]);
  const opened = drawerOpened.value;
  const seen = useRef(opened);
  useEffect(() => {
    if (opened === seen.current) return;
    seen.current = opened;
    if (was.current && scope !== null && drawerOwner.peek() === scope) {
      displaced.current = pressedInPanel();
      away();
    }
  }, [opened]);
  // Heard as the drawer is put away, without drawing the page again for every drawer handed other contents.
  useEffect(
    () =>
      effect(() => {
        const now = drawer.value;
        if (now !== null || !displaced.current) return;
        displaced.current = false;
        // Gone with its tab as another was shown, it is kept for that tab, and the panel stays put away with it.
        if (shifting.now || scope === null || active.peek() !== scope) return;
        backNow.current();
      }),
    [scope],
  );
}
