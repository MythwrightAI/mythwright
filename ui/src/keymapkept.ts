// The keys whoever is signed in bound themselves, as the page has them:
// read once the stream of events is there, and followed. What a keymap is,
// and how it is checked, is `commands.ts`.
//
// It is kept with their account (`people::keymap`), so that it is there in
// every window and browser they sign in to; what is said of it
// (`keymap.kept`) carries it whole, so another open page follows it with
// nothing read again. A change is heard at once: the layers (`keymap`) are
// worked out again from it, and the next key pressed is heard by them.
// Which commands were run lately, which the palette lists first, is this
// browser's alone. Whether Vim mode is on is kept beside the keymap, and
// followed the same way.

import { computed, effect, signal } from '@preact/signals';
import { call } from './api.ts';
import { gathered, OWN } from './gathered.ts';
import { layered, ownBindings, ranLately } from './commands.ts';
import type { Binding, Layered, Section } from './commands.ts';
import { CLIENT_KEYS } from './commandspecs.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { me, toast } from './store.ts';

/** Whether this is a Mac's keyboard, where `mod` is ⌘ and not Ctrl. */
export const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);

/** What the account keeps, as the daemon hands it. */
export type KeptKeymap = { keymap: Section[] | null; vim?: boolean; nth: number; changed?: number | null };

export const keymapping = {
  read: () => gathered<KeptKeymap>('/keymap', OWN),
  keep: (keymap: Section[]) => call<KeptKeymap>('PUT', '/keymap', keymap),
  vim: (on: boolean) => call<KeptKeymap>('PUT', '/keymap/vim', { vim: on }),
};

const held = () => me.value?.principal.scopes ?? [];
/** Whether whoever is signed in has a keymap kept with their account to read: it is how the client is for them, as their themes are. */
const readsKeymap = () => covers(held(), 'themes:read');
/** Whether they may change it there: otherwise a change is this page's alone, until it is read again. */
export const writesKeymap = () => covers(held(), 'themes:write');

/** The person's own keymap, as it was last read or kept. */
export const ownKeymap = signal<Section[]>([]);
/** Whether Vim mode is on for them: off until they turn it on. */
export const vimOn = signal(false);

/**
 * Where a package's keys will come in, between the client's and the person's own: each package that brings
 * commands will add its bindings here, with the layer `package`. None does yet.
 */
export const packagedKeys = signal<Binding[]>([]);

/** The layers one over another: what every key pressed is heard by. */
export const keymap = computed<Layered>(() => layered([CLIENT_KEYS, packagedKeys.value, ownBindings(ownKeymap.value)], mac));

/** How many times the keymap was written, as it was told: the later of two is what is heard. */
let nth = 0;

function heard(told: KeptKeymap): void {
  if (told.nth < nth) return;
  nth = told.nth;
  ownKeymap.value = told.keymap ?? [];
  vimOn.value = told.vim === true;
}

let reading: Promise<void> | null = null;
/** Reads the account's keymap. */
export function readKeymap(): Promise<void> {
  if (reading) return reading;
  reading = (async () => {
    const who = me.value?.actor;
    if (!who || !readsKeymap()) return;
    const read = await keymapping.read().catch(() => null);
    if (!read || me.value?.actor !== who) return;
    heard(read);
  })().finally(() => {
    reading = null;
  });
  return reading;
}

/** Keeps `next` as the account's, heard at once; what the daemon refuses is said in its sentence and the one before is heard again. Whether it was kept. */
export async function keepKeymap(next: Section[]): Promise<boolean> {
  const was = ownKeymap.peek();
  ownKeymap.value = next;
  if (!writesKeymap()) return true;
  try {
    heard(await keymapping.keep(next));
    return true;
  } catch (error) {
    ownKeymap.value = was;
    toast(error instanceof Error ? error.message : String(error), true);
    return false;
  }
}

/** Turns Vim mode on or off, at once; kept with the account where it may be. Whether it was kept. */
export async function keepVim(on: boolean): Promise<boolean> {
  const was = vimOn.peek();
  vimOn.value = on;
  if (!writesKeymap()) return true;
  try {
    heard(await keymapping.vim(on));
    return true;
  } catch (error) {
    vimOn.value = was;
    toast(error instanceof Error ? error.message : String(error), true);
    return false;
  }
}

stream.on('keymap.kept', (event) => {
  const data = event.data as { owner?: string; keymap?: Section[] | null; vim?: boolean; nth?: number };
  if (!me.value || data.owner !== me.value.actor || typeof data.nth !== 'number') return;
  heard({ keymap: data.keymap ?? null, vim: data.vim, nth: data.nth });
});
stream.onStatus((up) => {
  if (up && me.value) void readKeymap();
});

// Somebody else signs in: what they keep is read afresh, and nothing of the one before is heard.
let signedIn: string | undefined;
effect(() => {
  const actor = me.value?.actor;
  if (actor === signedIn) return;
  signedIn = actor;
  nth = 0;
  ownKeymap.value = [];
  vimOn.value = false;
});

const RECENT = 'client.commands.recent';
function recentKept(): string[] {
  try {
    const kept = JSON.parse(localStorage.getItem(RECENT) ?? '[]') as unknown;
    return Array.isArray(kept) ? kept.filter((one): one is string => typeof one === 'string') : [];
  } catch {
    return [];
  }
}
/** The commands run lately in this browser, the latest first. */
export const recent = signal<string[]>(typeof localStorage === 'undefined' ? [] : recentKept());
/** Says that `id` was run now. */
export function ran(id: string): void {
  recent.value = ranLately(recent.peek(), id);
  try {
    localStorage.setItem(RECENT, JSON.stringify(recent.value));
  } catch {
    /* not remembered */
  }
}
