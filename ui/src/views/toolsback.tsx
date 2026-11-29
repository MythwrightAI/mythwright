// The back line at the top of the Tools panel, and the trail it goes back
// along (`toolsback.ts`).
//
// A step is made where the store opens something in the panel
// (`showMember`, `showCard`, which tell `toolsKeeper`): pressed inside the
// panel, what showed there is left on the trail, with its name, the tab
// inside it that showed and where its parts were scrolled; pressed anywhere
// else, or with no press at all (an address, the page read again), the
// trail starts afresh, as it does when another tab is shown. Which press
// is being answered is the one the window is dispatching now: a press
// that is over says nothing of what is opened after it.

import { batch, effect, signal } from '@preact/signals';
import { useEffect, useLayoutEffect } from 'preact/hooks';
import { COMMENTS } from '../cardasked.ts';
import { shown } from '../context.ts';
import { FRAMES } from '../returned.ts';
import type { Scrolled } from '../returned.ts';
import { active, channels, contextAt, contextCard, contextFront, contextMember, contextTab, contextTabs, setContextTabs, showContextTab } from '../store.ts';
import { atAgain, backFrom, goesBack, holdAt, isThing, lineOf, lineWords, pushed, toolsKeeper } from '../toolsback.ts';
import type { Left, Place } from '../toolsback.ts';
import { partAt, scrollsIn } from './returned.tsx';

/** The panel, as it is found on the page. */
const PANEL = 'aside.context';

const trail = signal<Left[]>([]);
/** Counted each time a step here draws the panel anew; what it is to be scrolled to is `scrollsNext`. */
const stepped = signal(0);
let scrollsNext: Scrolled[] | null = null;
/** What is in front of the panel's tabs as it was last drawn: the store does not know whether a thread is open. */
let inFront: Place['front'] = null;

/** The press the window is dispatching now, while it is. */
let press: Event | null = null;
if (typeof window !== 'undefined') window.addEventListener('click', (event) => void (press = event), true);
const pressedIn = (selector: string): boolean => press !== null && press.eventPhase !== Event.NONE && press.target instanceof Element && press.target.closest(selector) !== null;

// Another tab shown (another channel, the board, a page found by search) starts the trail afresh.
effect(() => {
  void active.value;
  if (trail.peek().length > 0) trail.value = [];
});

function placeNow(front: Place['front'] = inFront): Place {
  return { tab: shown(contextTabs.value, contextTab.value), front, card: contextCard.value, at: contextAt.value, member: contextMember.value };
}

/** What a place is called on the back line: a card by its id, somebody by their name in the channel showing. */
function nameOf(place: Place): string {
  if (place.front === 'thread') return 'Thread';
  if (place.front === 'write') return 'Composer';
  if (place.tab === 'board') return place.card ?? 'Board';
  const actor = place.member ?? '';
  const channel = channels.peek().find((one) => `channel:${one.id}` === active.peek());
  return channel?.members.find((one) => one.actor === actor)?.name ?? actor.slice(actor.indexOf(':') + 1);
}

let leaving: Omit<Left, 'to'> | null = null;

toolsKeeper.leaving = () => {
  leaving = null;
  if (!pressedIn(PANEL)) {
    if (trail.peek().length > 0) trail.value = [];
    return;
  }
  const from = placeNow();
  if (!isThing(from)) return;
  // The panel the press was in: with tabs side by side there may be another.
  const root = (press!.target as Element).closest(PANEL);
  // The tab of what shows (a card's Comments), not the panel's own row of tabs.
  const tab = from.front ? null : root?.querySelector('.context-body [role="tablist"] [role="tab"][aria-selected="true"]');
  const which = tab?.getAttribute('data-tab') ?? null;
  leaving = {
    from: { ...from, at: atAgain(from, which, COMMENTS) },
    name: nameOf(from),
    on: tab?.textContent?.trim() || null,
    scrolls: root ? scrollsIn(root, (part) => part.closest('[role="tablist"]') !== null) : [],
  };
};

toolsKeeper.came = () => {
  const step = leaving;
  leaving = null;
  if (!step) return;
  const was = trail.peek();
  // Not drawn again yet: what is in front is what the store now says, which opening something puts out of the way.
  const now = pushed(was, { ...step, to: placeNow(contextFront.peek() === null ? null : inFront) });
  if (now === was) return;
  batch(() => {
    trail.value = now;
    // What was opened begins at its top, not where what it took the place of was scrolled.
    scrollsNext = [];
    stepped.value += 1;
  });
};

/** Goes back one step, where the back line is offered. Says whether it did. */
export function goBack(): boolean {
  const step = backFrom(trail.peek(), placeNow());
  if (!step) return false;
  const was = step.to.from;
  batch(() => {
    contextFront.value = was.front;
    contextCard.value = was.card;
    contextAt.value = was.at;
    contextMember.value = was.member;
    if (was.tab !== null) {
      if (!contextTabs.peek().includes(was.tab)) setContextTabs([...contextTabs.peek(), was.tab]);
      showContextTab(was.tab);
    }
    trail.value = step.trail;
    scrollsNext = step.to.scrolls;
    stepped.value += 1;
  });
  return true;
}

/** The way back to what the panel showed before, at its top, while there is one: what it was and the tab it was on. */
export function BackLine({ front }: { front: Place['front'] }) {
  inFront = front;
  const step = lineOf(trail.value, placeNow(front));
  if (!step) return null;
  const { shows, says } = lineWords(step);
  return (
    <button type="button" class="ghost tools-back" aria-label={says} title={`${says} (Alt+←)`} onClick={() => goBack()}>
      <span aria-hidden="true">←</span>
      <span class="truncate">{shows}</span>
    </button>
  );
}

/** Whether a key pressed here is being typed into something. */
const typing = (target: EventTarget | null): boolean => target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));

/** How long what was gone back to is held where it was scrolled while it is drawn: a card is read again before it is as long as it was. */
const HOLD = FRAMES * 2;

/**
 * For the panel: puts its parts where they were scrolled as a step draws
 * it anew, and goes back with Alt and the left arrow while the keyboard is
 * in the panel or nowhere (a name pressed and gone from the page leaves it
 * nowhere), never while something is being typed.
 */
export function useSteps(find: () => Element | null): void {
  const count = stepped.value;
  useLayoutEffect(() => {
    const kept = scrollsNext;
    scrollsNext = null;
    const root = kept && find();
    if (!kept || !root) return;
    for (const one of [root, ...root.querySelectorAll('*')]) if (one.scrollTop !== 0) one.scrollTop = 0;
    return held(find, kept);
  }, [count]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || !goesBack(event, typing(event.target))) return;
      const at = document.activeElement;
      if (at && at !== document.body && !at.closest(PANEL)) return;
      if (goBack()) event.preventDefault();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
}

/** Holds each kept part where it was scrolled, a frame at a time, until the reader does anything or `HOLD` frames have passed. Says how to end it. */
function held(find: () => Element | null, kept: Scrolled[]): () => void {
  if (kept.length === 0) return () => {};
  const ends = ['wheel', 'pointerdown', 'keydown', 'touchstart'];
  let frames = 0;
  let frame = 0;
  const done = () => {
    cancelAnimationFrame(frame);
    for (const what of ends) window.removeEventListener(what, done, true);
  };
  const look = () => {
    const root = find();
    if (root)
      for (const one of kept) {
        const part = partAt(root, one);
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
