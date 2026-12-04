// The resource types kept by the factory (card 865, G4), as the client holds them: read the first time anything asks
// (New → a type, a typed table's page, a type's own page) and followed, read again on `type.saved` and `type.removed`
// and as the stream comes back. Whoever may not read the factory's groups is answered no list, and holds none.

import { effect, signal } from '@preact/signals';
import { api } from './api.ts';
import { stream } from './events.ts';
import { me } from './store.ts';
import type { KeptType } from './typesof.ts';

/** The types kept, by name; `null` until they are read. */
export const typesKept = signal<KeptType[] | null>(null);

let asked = false;

async function readTypes(): Promise<void> {
  const all = await api.types();
  typesKept.value = [...all].sort((one, other) => one.name.localeCompare(other.name));
}

/** The types, read the first time anything asks for them. */
export function typesOnce(): KeptType[] | null {
  if (!asked && me.peek()) {
    asked = true;
    // Refused (somebody who may not read the groups) is held as none, and not asked again until somebody else signs in.
    void readTypes().catch(() => (typesKept.value = []));
  }
  return typesKept.value;
}

stream.on(['type.saved', 'type.removed'], () => {
  if (asked) void readTypes().catch(() => undefined);
});
stream.onStatus((up) => {
  if (up && asked) void readTypes().catch(() => undefined);
});
// Nobody's once somebody else is signed in.
let signedAs: string | undefined;
effect(() => {
  const actor = me.value?.actor;
  if (actor === signedAs) return;
  signedAs = actor;
  asked = false;
  typesKept.value = null;
});
