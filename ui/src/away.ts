// Whether the tab a view is drawn for is away: kept drawn in the desktop window, hidden, while another shows (card 961,
// `awake.ts`; decision 0007).
//
// A view away does nothing: what is said is held for it and handed over, in order, as it shows again (`useEvents`);
// keys pressed are not its (`useAwayRef`, read by each listener on the window); what ticks does not tick; and a page
// says it is gone from its room's people while away (`topiclive.tsx`). Outside a tab (the drawer, a dialog, a page
// drawn elsewhere, a browser) nothing is ever away.
import { createContext } from 'preact';
import { useContext, useRef } from 'preact/hooks';

export interface AwayOf {
  /** Whether the tab is away now. */
  away: boolean;
  /** Says that what was held for it while away is more than is kept: the tab is taken off the page, and drawn anew when it shows. */
  overflowed: () => void;
}

export const Away = createContext<AwayOf | null>(null);

/** How many events are held for a view while it is away before it is let go of instead, to be read anew. */
export const HELD_MOST = 500;

/** Whether the tab this is drawn for is away. */
export function useAway(): boolean {
  return useContext(Away)?.away ?? false;
}

/** The same, as a ref, for what is asked outside a drawing (a key listener on the window, a timer). */
export function useAwayRef(): { current: boolean } {
  const away = useAway();
  const ref = useRef(away);
  ref.current = away;
  return ref;
}

/** Where a view is found on the page by what is asked from outside it: those showing, never one away. */
export const SHOWN_VIEW = '.view:not([data-away])';
