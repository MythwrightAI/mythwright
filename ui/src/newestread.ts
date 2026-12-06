// Which row each pin of a table's newest is now (card 1017), as the page
// has it: read once it is pinned, one row of the table and no more, and
// read again as the client hears that a row of that table was added,
// changed or taken away, or that a library's files were written. Nothing
// is polled, and nothing is kept: the pin stays as it was pinned, and the
// line is drawn by whichever row is the newest as it was last read. What a
// pin is and how it is said is `newest.ts`.
//
// A table whose rows the reader may not read (a private one, or one of a
// project they lost) is refused, and its pin is then drawn nowhere, as a
// pin of something gone is passed over (`isGone` of `lately.ts`).

import { computed, effect, signal } from '@preact/signals';
import { ApiError } from './api.ts';
import { thingsFrom } from './arranged.ts';
import { arrangement } from './arrangedkept.ts';
import { coalesce, stream } from './events.ts';
import { askedFor, CHANGES, newestSaid, newestTitle, touches } from './newest.ts';
import type { Found, Newest } from './newest.ts';
import { rowsApi } from './rowsapi.ts';
import { collections, entered, me, newestOpener, openTab } from './store.ts';
import type { Tab } from './tab.ts';
import { tabKey } from './tab.ts';
import { opened } from './views/thingrows.tsx';

/** Which row each pin is, by its key, as far as it was read. */
const found = signal<Record<string, Found>>({});

/** The pins of a table's newest among what whoever is signed in pinned. */
const pins = computed(() => thingsFrom(arrangement.value).filter((thing): thing is Newest => thing.kind === 'newest'));

/** The pins whose rows were refused, by key: passed over wherever pins are listed. */
export const refusedPins = computed(() =>
  Object.entries(found.value)
    .filter(([, one]) => one === 'refused')
    .map(([key]) => key),
);

/** What reads each pin's row again, after a burst of what may have changed it: one reading for twenty files written. */
const readers = new Map<string, () => void>();

/** Reads which row `pin` is now. A refusal is kept as one; anything else that fails leaves it as it was, to be read again. */
function read(pin: Newest): Promise<Found | null> {
  const key = tabKey(pin);
  const who = me.peek()?.actor;
  return rowsApi.window(pin.project, pin.name, askedFor(pin)).then(
    (answer): Found => {
      const one: Found = { row: answer.rows[0] ?? null };
      if (me.peek()?.actor === who) found.value = { ...found.peek(), [key]: one };
      return one;
    },
    (error) => {
      if (!(error instanceof ApiError) || (error.status !== 403 && error.status !== 404)) return null;
      if (me.peek()?.actor === who) found.value = { ...found.peek(), [key]: 'refused' };
      return 'refused';
    },
  );
}

/** Reads `pin` again soon, once for a burst. */
function readSoon(pin: Newest): void {
  const key = tabKey(pin);
  let reader = readers.get(key);
  if (!reader) {
    reader = coalesce(() => void read(pin), 60);
    readers.set(key, reader);
  }
  reader();
}

// Whoever signs in has pins of their own: nothing read for another is drawn for them.
effect(() => {
  void me.value?.actor;
  found.value = {};
  readers.clear();
});

// Each pin is read once it is pinned, and once whoever pinned it has entered.
effect(() => {
  if (!entered.value || !me.value) return;
  const had = found.peek();
  for (const pin of pins.value) if (!(tabKey(pin) in had)) void read(pin);
});

// A row added to a table, or a library's document written, may be its newest now.
stream.on(
  CHANGES,
  (event) => {
    for (const pin of pins.peek()) if (touches(pin, event.topic, event.data as Record<string, unknown> | undefined)) readSoon(pin);
  },
  // Some of what was said may have been missed: each is read again.
  () => pins.peek().forEach(readSoon),
);

const tableOf = (pin: Newest) => (collections.value[pin.project] ?? []).find((one) => one.name === pin.name);

/** What the pin's line is drawn as: the table's newest row by its title, before it is read what it is of. */
export function newestTab(pin: Newest): { title: string; said: string } {
  const table = tableOf(pin);
  return { title: newestTitle(pin, table, found.value[tabKey(pin)]), said: newestSaid(pin, table) };
}

/** What the pin opens now, where that is a tab: a document as its file; nothing for any other row, which opens over its table, or before it is read. */
export function newestShows(pin: Newest): Tab | null {
  const now = found.value[tabKey(pin)];
  const table = tableOf(pin);
  if (!table || !now || now === 'refused' || !now.row) return null;
  return opened(pin.project, table, now.row).tab;
}

/** What a table is opened as, where it has no row yet to open. */
function tableTab(pin: Newest): Tab {
  const table = tableOf(pin);
  return table?.store === 'documents' ? { kind: 'library', project: pin.project, name: pin.name } : { kind: 'table', project: pin.project, name: pin.name };
}

/** Opens the row a pin is now: as that row opens anywhere (a document as its file, any other over its table), or its table while it has none. */
export async function openNewest(pin: Newest): Promise<void> {
  const now = found.peek()[tabKey(pin)] ?? (await read(pin));
  const table = (collections.peek()[pin.project] ?? []).find((one) => one.name === pin.name);
  if (now === 'refused' || !table) return;
  if (now?.row) opened(pin.project, table, now.row).press();
  else openTab(tableTab(pin));
}

newestOpener.open = (pin) => void openNewest(pin);
