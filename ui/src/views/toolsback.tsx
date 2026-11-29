// The back line at the top of the Tools panel, and the trail it goes back
// along (`toolsback.ts`, with what it shares with the drawer's in `backline.tsx`).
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
import { useLayoutEffect } from 'preact/hooks';
import { COMMENTS } from '../cardasked.ts';
import { shown } from '../context.ts';
import { scrollsIn } from './returned.tsx';
import type { Scrolled } from '../returned.ts';
import { active, channels, contextAt, contextCard, contextFront, contextMember, contextTab, contextTabs, setContextTabs, showContextTab } from '../store.ts';
import { atAgain, backFrom, isThing, lineOf, PANEL_PLACES, pushed, toolsKeeper } from '../toolsback.ts';
import type { Place, Step } from '../toolsback.ts';
import { BackLine, drawnAnew, notTabs, pressedIn, tabShowing, useBackKey } from './backline.tsx';

/** The panel, as it is found on the page. */
const PANEL = 'aside.context';

const trail = signal<Step<Place>[]>([]);
/** Counted each time a step here draws the panel anew; what it is to be scrolled to is `scrollsNext`. */
const stepped = signal(0);
let scrollsNext: Scrolled[] | null = null;
/** What is in front of the panel's tabs as it was last drawn: the store does not know whether a thread is open. */
let inFront: Place['front'] = null;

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

let leaving: Omit<Step<Place>, 'to'> | null = null;

toolsKeeper.leaving = () => {
  leaving = null;
  // The panel the press was in: with tabs side by side there may be another.
  const root = pressedIn(PANEL);
  if (!root) {
    if (trail.peek().length > 0) trail.value = [];
    return;
  }
  const from = placeNow();
  if (!isThing(from)) return;
  // The tab of what shows (a card's Comments), not the panel's own row of tabs.
  const { which, on } = from.front ? { which: null, on: null } : tabShowing(root, '.context-body');
  leaving = { from: { ...from, at: atAgain(from, which, COMMENTS) }, name: nameOf(from), on, scrolls: scrollsIn(root, notTabs) };
};

toolsKeeper.came = () => {
  const step = leaving;
  leaving = null;
  if (!step) return;
  const was = trail.peek();
  // Not drawn again yet: what is in front is what the store now says, which opening something puts out of the way.
  const now = pushed(was, { ...step, to: placeNow(contextFront.peek() === null ? null : inFront) }, PANEL_PLACES);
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
  const step = backFrom(trail.peek(), placeNow(), PANEL_PLACES);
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

/** The way back to what the panel showed before, under its tabs, while there is one. */
export function ToolsBack({ front }: { front: Place['front'] }) {
  inFront = front;
  const step = lineOf(trail.value, placeNow(front), PANEL_PLACES);
  return step && <BackLine step={step} onBack={goBack} />;
}

/** For the panel: puts its parts where they were scrolled as a step draws it anew, and goes back with Alt and the left arrow. */
export function useSteps(find: () => Element | null): void {
  const count = stepped.value;
  useLayoutEffect(() => {
    const kept = scrollsNext;
    scrollsNext = null;
    return kept ? drawnAnew(find, kept) : undefined;
  }, [count]);
  useBackKey(PANEL, goBack);
}
