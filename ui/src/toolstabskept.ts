// The tabs every channel's Tools panel comes with, as the factory has them (`shaped::tooled` in the daemon, card 1178):
// `channels/tools.toml` of its application project, or the tabs as they ship where it is not there or cannot be read.
// Read once the stream of events is there, and again whenever the file is saved, made or taken away (`part.tools`), so
// every open window takes a change up at once, asking nothing on a timer. Read as the client's themes are
// (`themes:read`); until it is read, and once nobody is signed in, the panel has the tabs as they ship.

import { effect } from '@preact/signals';
import { DEFAULT_TABS, usualOf } from './context.ts';
import { gathered, OWN } from './gathered.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { me } from './store.ts';
import { usualTabs } from './toolspanel.ts';

/** The version of the file last read, which an event names: read again only where it says another. */
let version: unknown = null;
let asked = 0;

/** Reads them; of two reads at once, the later is kept. */
export async function readUsualTabs(): Promise<void> {
  const who = me.value?.actor;
  if (!who || !covers(me.value?.principal.scopes ?? [], 'themes:read')) return;
  const nth = ++asked;
  const read = await gathered<{ version?: unknown }>('/parts/tools', OWN).catch(() => null);
  if (nth !== asked || me.value?.actor !== who) return;
  const tabs = usualOf(read);
  if (!tabs) return;
  version = read?.version ?? null;
  if (tabs.join() !== usualTabs.peek().join()) usualTabs.value = tabs;
}

stream.on(
  'part.tools',
  (event) => {
    if (me.value && event.data?.version !== version) void readUsualTabs();
  },
  () => void readUsualTabs(),
);
// Read once the stream is there, and again whenever it is back, since what was said meanwhile was not heard.
stream.onStatus((up) => {
  if (up && me.value) void readUsualTabs();
});
effect(() => {
  if (!me.value) {
    version = null;
    usualTabs.value = [...DEFAULT_TABS];
  }
});
