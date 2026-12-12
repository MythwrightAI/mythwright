// The start screen as the page has it (`startscreen.ts`, `shaped::started` in the daemon): read once the stream of
// events is there, and again whenever its file is saved, made or taken away (`part.start`), so that every open window
// shows the factory's own screen at once, with no reload and no asking again on a timer. Read as the client's themes
// are (`themes:read`); nobody's once nobody is signed in.

import { effect, signal } from '@preact/signals';
import { gathered, OWN } from './gathered.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { startedOf } from './startscreen.ts';
import type { Started } from './startscreen.ts';
import { me } from './store.ts';

/** The start screen as it was last read; nothing until it is, or where it cannot be. */
export const started = signal<Started | null>(null);

let asked = 0;
/** Reads it; of two reads at once, the later is kept. */
export async function readStarted(): Promise<void> {
  const who = me.value?.actor;
  if (!who || !covers(me.value?.principal.scopes ?? [], 'themes:read')) return;
  const nth = ++asked;
  const read = await gathered<unknown>('/parts/start', OWN).catch(() => null);
  if (nth !== asked || me.value?.actor !== who) return;
  const screen = startedOf(read);
  if (screen) started.value = screen;
}

// What the event says is how the file stands, not the screen: the screen is read again, where its version is new.
stream.on(
  'part.start',
  (event) => {
    if (me.value && event.data?.version !== started.value?.version) void readStarted();
  },
  () => void readStarted(),
);
// Read once the stream is there, and again whenever it is back, since what was said meanwhile was not heard.
stream.onStatus((up) => {
  if (up && me.value) void readStarted();
});
effect(() => {
  if (!me.value) started.value = null;
});
