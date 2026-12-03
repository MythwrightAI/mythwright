// What a page reads of a blueprint by its name, beyond what the client's
// first shapes ask for (`api.ts`, which is at its ceiling): what it says
// of itself as it is now (`GET /api/blueprints/{name}`, its current
// version's meta), and which blueprints the factory keeps
// (`GET /api/blueprints`), for a form that asks its settings or a
// comparison that names another way. Nothing here keeps or follows
// anything: the views do.

import { call } from './api.ts';
import { nameOf } from './behaving.ts';
import type { Meta } from './behaving.ts';

/** One version of a blueprint, as the daemon lists them. */
export interface Kept {
  name: string;
  version: string;
  meta: Meta;
  current?: boolean;
}

/**
 * What the blueprint an instance runs says of itself now, by its name
 * whatever version is written after it (`std/bot@4`): its current
 * version's, else its newest; nothing where there is no blueprint of the
 * name, as for a text from before.
 */
export async function metaOf(runs: string): Promise<Meta | null> {
  const read = await call<{ versions: Kept[] }>('GET', `/blueprints/${encodeURIComponent(nameOf(runs))}`).catch(() => null);
  const versions = read?.versions ?? [];
  return (versions.find((one) => one.current) ?? versions[versions.length - 1])?.meta ?? null;
}

/** The blueprints the factory keeps, each by its name at its current version. */
export async function keptBlueprints(): Promise<{ name: string; version: string }[]> {
  const read = await call<{ blueprints: { name: string; version: string }[] }>('GET', '/blueprints').catch(() => null);
  return read?.blueprints ?? [];
}

/** The versions a blueprint has, the newest last: each a way a comparison may name (`name@version`). */
export async function versionsOf(name: string): Promise<Kept[]> {
  const read = await call<{ versions: Kept[] }>('GET', `/blueprints/${encodeURIComponent(nameOf(name))}`).catch(() => null);
  return read?.versions ?? [];
}

/** What a blueprint is written in, where the program ships it (`rust` or `javascript`); one of a factory's or a project's own is JavaScript. */
export async function writtenOf(runs: string): Promise<{ written: 'rust' | 'javascript'; shipped: boolean } | null> {
  const read = await call<{ shipped?: boolean; written?: 'rust' | 'javascript' }>('GET', `/blueprints/${encodeURIComponent(nameOf(runs))}`).catch(() => null);
  if (!read) return null;
  return { written: read.written ?? 'javascript', shipped: read.shipped === true };
}

/** What each action does, in a sentence, by its name: the runner's catalog (`GET /api/actions`). */
export async function actionsSaid(): Promise<Record<string, string>> {
  const read = await call<{ actions: { name: string; summary: string }[] }>('GET', '/actions').catch(() => null);
  return Object.fromEntries((read?.actions ?? []).map((one) => [one.name, one.summary]));
}
