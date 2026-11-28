// What a page reads of a behaviour by its name, beyond what the client's
// first shapes ask for (`api.ts`, which is at its ceiling): what it says
// of itself as it is now (`GET /api/behaviours/{name}`, its current
// version's meta), and which behaviours the factory keeps
// (`GET /api/behaviours`), for a form that asks its settings or a
// comparison that names another way. Nothing here keeps or follows
// anything: the views do.

import { call } from './api.ts';
import { nameOf } from './behaving.ts';
import type { Meta } from './behaving.ts';

/** One version of a behaviour, as the daemon lists them. */
export interface Kept {
  name: string;
  version: string;
  meta: Meta;
  current?: boolean;
}

/**
 * What the behaviour an instance runs says of itself now, by its name
 * whatever version is written after it (`std/bot@4`): its current
 * version's, else its newest; nothing where there is no behaviour of the
 * name, as for a text from before.
 */
export async function metaOf(runs: string): Promise<Meta | null> {
  const read = await call<{ versions: Kept[] }>('GET', `/behaviours/${encodeURIComponent(nameOf(runs))}`).catch(() => null);
  const versions = read?.versions ?? [];
  return (versions.find((one) => one.current) ?? versions[versions.length - 1])?.meta ?? null;
}

/** The behaviours the factory keeps, each by its name at its current version. */
export async function keptBehaviours(): Promise<{ name: string; version: string }[]> {
  const read = await call<{ behaviours: { name: string; version: string }[] }>('GET', '/behaviours').catch(() => null);
  return read?.behaviours ?? [];
}

/** The versions a behaviour has, the newest last: each a way a comparison may name (`name@version`). */
export async function versionsOf(name: string): Promise<Kept[]> {
  const read = await call<{ versions: Kept[] }>('GET', `/behaviours/${encodeURIComponent(nameOf(name))}`).catch(() => null);
  return read?.versions ?? [];
}
