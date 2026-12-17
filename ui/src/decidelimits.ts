// What the factory says of its questions (card 1479): the most choices a
// `decide` block offers (`decide.most`) and past how many its choices are
// drawn with a box to find one by its words (`decide.find_after`), kept by
// the daemon (`talk::decided`) and changed by whoever holds `admin` (`mw
// decide --set most=150`). Read once the stream of events is there, and
// again as it is told they changed (`decide.tuned`): never on a timer. Until
// they are read, what the daemon says where nobody has said otherwise.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { holdMost, LIMITS } from './decide.ts';
import { stream } from './events.ts';
import { me } from './store.ts';

/** The two settings, as plain numbers. */
export interface Limits {
  most: number;
  find_after: number;
}

/** The settings as they were last read. */
export const decideLimits = signal<Limits>(LIMITS);

/** The settings a reading of them says, each by its name (`decide.most`), its default where it says none. */
export function limitsOf(read: { settings?: { name: string; value: number }[] }): Limits {
  const said = (name: string, otherwise: number) => read.settings?.find((one) => one.name === `decide.${name}`)?.value ?? otherwise;
  return { most: said('most', LIMITS.most), find_after: said('find_after', LIMITS.find_after) };
}

let asked = 0;
/** Reads them; of two reads at once, the later is kept. */
export async function readDecideLimits(): Promise<void> {
  if (!me.value) return;
  const nth = ++asked;
  const read = await call<{ settings: { name: string; value: number }[] }>('GET', '/decide/settings').catch(() => null);
  if (nth !== asked || !read) return;
  const limits = limitsOf(read);
  holdMost(limits.most);
  decideLimits.value = limits;
}

stream.on('decide.tuned', () => void readDecideLimits(), () => void readDecideLimits());
stream.onStatus((up) => {
  if (up && me.value) void readDecideLimits();
});
