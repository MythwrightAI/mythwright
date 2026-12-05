// Whether the rail stands at the frame's left (card 925; the owner, 2026-12-04: "a hot key to make the siderail appear
// and disappear"). Hidden, its places are still each reached by its keys (Alt and 1 to 6) and from the palette, and the
// page has its room. It is the reader's, kept in this browser as the side panel's fold is (`sidepanel.ts`). On a phone
// the rail lies over the page with the side panel and goes with it, so this is not worn there (`app.tsx`).

import { signal } from '@preact/signals';

const SAVED_RAIL = 'client.rail';

/** Whether what was kept says the rail is hidden: only the word `hidden` does. */
export function railHiddenOf(saved: string | null): boolean {
  return saved === 'hidden';
}

function savedRail(): boolean {
  try {
    return railHiddenOf(localStorage.getItem(SAVED_RAIL));
  } catch {
    return false;
  }
}

export const railHidden = signal<boolean>(typeof localStorage === 'undefined' ? false : savedRail());

/** Hides the rail, or shows it again, and keeps which. */
export function foldRail(): void {
  railHidden.value = !railHidden.value;
  try {
    localStorage.setItem(SAVED_RAIL, railHidden.value ? 'hidden' : 'shown');
  } catch {
    /* not remembered */
  }
}
