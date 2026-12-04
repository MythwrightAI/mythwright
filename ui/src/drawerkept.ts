// The drawer is the tab's it was opened beside.
//
// It is put away when another tab is shown, as it always was, and kept
// meanwhile under the tab that was showing when it was opened: shown
// again, that tab has it back, as it was. It is simply there (`back`, which
// the frame draws with no way in, and which says at once that it is at
// rest), what it holds is drawn again from what it was handed, and how far
// its parts were scrolled is put back (`views/returned.tsx`, over the scope
// of the tab's drawer). Only a tab that is open has one kept, and only one:
// what is kept for a tab goes with it (`forget`), and a drawer put away by
// itself (its button, Escape, whatever said so, what it held opened as a
// tab of its own) is not kept anywhere.
//
// Its tab shown again by the same press that would put it away (the tab
// that is showing pressed again) puts it away as before: it is kept only
// where another tab came to show.
//
// What it shows is drawn again from what it was handed. A drawer of
// something that can be taken away (a card, a row, something running) says
// how it is asked whether that is gone (`gone`); given back, it is asked,
// and a drawer of what is gone is put away and kept for nobody, as one put
// away by its own button is. What it shows meanwhile is what it showed.

import { effect, signal } from '@preact/signals';
import { ApiError } from './api.ts';
import { shifting } from './drawerleaves.ts';
import { drawerKeeper, drawerScope, keepAgain, keepsDrawer } from './returned.ts';
import { active, drawer } from './store.ts';
import type { Drawer } from './store.ts';

/** The drawer of each tab that is not showing, as it stood when another was shown. */
const away = new Map<string, Drawer>();
/** The tab the open drawer is of. */
let owner: string | null = null;
/** The drawer last seen open, to tell one given back from one opened. */
let seen: Drawer | null = null;
let giving: Drawer | null = null;

/**
 * Told as the drawer comes to hold something else, before what the one
 * before kept is let go of, which `views/drawerback.tsx` answers: `replacing`
 * says what the drawer's scope is to hold now (what was set aside for one
 * gone back to, or nothing), `closed` that it was put away, while what it
 * held is still on the page.
 */
export const drawerSteps = {
  replacing: (_was: Drawer | null, _now: Drawer, _scope: string | null): Map<string, unknown> | undefined => undefined,
  closed: (_was: Drawer | null, _scope: string | null): void => {},
};

/** Whether the open drawer is one given back to its tab: drawn with no way in. */
export const back = signal(false);

/** The tab the open drawer is of, for what it keeps of itself (its scope). */
export const drawerOwner = signal<string | null>(null);

/**
 * How many times a drawer was opened afresh (not given back to its tab), for what shares the right of the page with it:
 * a Tools panel beside a channel or a table puts itself away as one is opened, one at a time (card 881).
 */
export const drawerOpened = signal(0);

effect(() => {
  const now = drawer.value;
  if (now === seen) return;
  const was = seen;
  seen = now;
  if (now === null) {
    drawerSteps.closed(was, owner ? drawerScope(owner) : null);
    owner = null;
    back.value = false;
  } else if (now === giving) {
    back.value = true;
  } else {
    // A drawer opened afresh is of the tab showing, and keeps nothing of the one it took the place of, unless it
    // is one gone back to, which has what it kept then (`drawerSteps`).
    owner = active.peek() || null;
    const scope = owner ? drawerScope(owner) : null;
    const kept = drawerSteps.replacing(was, now, scope);
    if (scope) keepAgain(scope, kept);
    back.value = false;
    drawerOpened.value = drawerOpened.peek() + 1;
  }
  drawerOwner.value = owner;
  giving = null;
});

drawerKeeper.away = (showing: string) => {
  const open = drawer.peek();
  // The tab showing pressed again puts its drawer away and keeps nothing, as it always did.
  if (open && keepsDrawer(owner, showing)) away.set(owner!, open);
  // Put away because another tab is shown, it goes with its tab and does not glide out over the one that comes;
  // put away by its own tab pressed again, it goes out as any drawer somebody puts away.
  shifting.now = showing !== active.peek();
  try {
    drawer.value = null;
  } finally {
    shifting.now = false;
  }
};

drawerKeeper.back = () => {
  const key = active.peek();
  const kept = away.get(key);
  if (!kept) return;
  away.delete(key);
  giving = kept;
  owner = key;
  drawer.value = kept;
  void kept.gone?.().then((yes) => {
    if (yes && drawer.peek() === kept) drawer.value = null;
  });
};

drawerKeeper.forget = (key: string | null) => {
  if (key === null) {
    away.clear();
    owner = drawerOwner.value = null;
    return;
  }
  away.delete(key);
  // A drawer open over the tab that was closed is nobody's: it stays as it was, and is not kept when another tab shows.
  if (owner === key) owner = drawerOwner.value = null;
};

/** How a drawer of a thing read by `read` asks whether it is gone: the daemon says there is no such thing. */
export const goneBy = (read: () => Promise<unknown>) => (): Promise<boolean> =>
  read().then(
    () => false,
    (err) => err instanceof ApiError && err.status === 404,
  );

/** How many tabs have a drawer kept, for a test to count. */
export const keptDrawers = (): string[] => [...away.keys()];
