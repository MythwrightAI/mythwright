// Which line of the side panel is marked as what shows (card 799).
//
// A line is current where what it opens is what shows. What a table's lines
// open is shown in the table's place, under a path back to it
// (`views/sametab.tsx`): while it shows, the table it was opened from (the
// path's first part) is still where the reader is, and its line stays marked,
// as a page's line stays marked while something of the page is open over it.
// A line of the thing itself, where one is listed (Recents), is marked too.

import { computed } from '@preact/signals';
import { active, tabs } from './store.ts';
import { tabKey, trailOf } from './tab.ts';

/** The key of what the path over what shows begins at: the table something is shown in the place of, or what shows. */
export const showingFrom = computed(() => {
  const now = active.value;
  const tab = tabs.value.find((one) => tabKey(one) === now);
  return tab ? tabKey(trailOf(tab)[0]!) : now;
});

/** Whether the line of the thing of key `key` is marked as what shows: it shows, or it is what shows was opened from. */
export const isCurrent = (key: string): boolean => key === active.value || key === showingFrom.value;
