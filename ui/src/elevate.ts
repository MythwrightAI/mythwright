// Elevated access in the client (`people::elevated`): what a person holds
// only for a few minutes after confirming it's them, how long is left of it,
// and what a refusal for want of it asks the page (`views/elevated.tsx`).
//
// What is held now, and until when, is the daemon's to say (`/api/me`'s
// `elevation` and `held_back`), read once and again on each
// `identity.elevation.*` heard. How long is left is worked out here on the
// page's clock, so that an elevation that has run out is drawn as over at
// once, before the daemon's word that it ended arrives.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import type { Principal } from './api.ts';

/** A session's elevated access: until when, and how it was proved (`people::elevated`). */
export interface Elevation {
  id: string;
  until: number;
  proved: string;
}

/** An elevation as the record keeps it, with what was done in it. */
export interface KeptElevation {
  id: string;
  account: string;
  name: string;
  session: string;
  proved: string;
  why: string | null;
  began: number;
  until: number;
  ended: number | null;
  how: string | null;
  did: { at: number; method: string; path: string; status: number }[];
}

/**
 * What a refusal for want of elevated access asks of the page: whether the
 * person confirmed it's them (`views/elevated.tsx`), after which `call`
 * asks what was refused once more. Until something answers, nothing is.
 */
export const elevating = { confirm: (_said: string, _why: string): Promise<boolean> => Promise.resolve(false) };

/** The daemon's routes of it (`api::routes::elevated`). */
export const elevation = {
  withPassword: (body: { password: string; why?: string }) => call<{ elevation: Elevation }>('POST', '/me/elevate', body),
  asked: (why?: string) => call<{ code: string; expires: number; cli: string }>('POST', '/me/elevate/asked', { why }),
  end: () => call<{ ended: boolean }>('DELETE', '/me/elevate'),
  record: (all: boolean, space?: string | null) => call<{ elevations: KeptElevation[] }>('GET', `/elevations?all=${all}${space ? `&workspace=${encodeURIComponent(space)}` : ''}`),
  minutes: () => call<{ minutes: number; fewest: number; most: number }>('GET', '/system/elevation'),
  sayMinutes: (minutes: number) => call<{ minutes: number }>('PUT', '/system/elevation', { minutes }),
};

/** The area of what is held only while elevated (`kernel::principal::ELEVATED`). */
export const ELEVATED = 'elevated';

/** Whether a scope is held only while elevated. */
export const elevatedScope = (scope: string): boolean => scope.split(':')[0] === ELEVATED;

/** What a person holds once elevated, beside what they hold now: what the page offers them. */
export function heldOnce(principal: Pick<Principal, 'scopes' | 'held_back'> | null | undefined): string[] {
  if (!principal) return [];
  return [...principal.scopes, ...(principal.held_back ?? [])];
}

/** Whether an elevation lasts at `now`. */
export function lasts(elevation: Elevation | null | undefined, now: number): elevation is Elevation {
  return !!elevation && elevation.until > now;
}

/** Whole minutes left, a minute begun counted whole: `8` with seven and a half to go. */
export function minutesLeft(until: number, now: number): number {
  return Math.max(0, Math.ceil((until - now) / 60_000));
}

/** What the indicator says: `Elevated · 8 min`, and under a minute `Elevated · <1 min`. */
export function indicated(until: number, now: number): string {
  const left = until - now;
  return left < 60_000 ? 'Elevated · <1 min' : `Elevated · ${minutesLeft(until, now)} min`;
}

/** How an elevation was proved, as a person reads it. */
export function provedSaid(proved: string): string {
  switch (proved) {
    case 'password':
      return 'password';
    case 'data folder':
      return 'terminal on this machine';
    case 'data folder, for a page':
      return 'terminal, for a page';
    default:
      return proved;
  }
}

/** How an elevation ended, as a person reads it; nothing while it lasts. */
export function endedSaid(how: string | null | undefined): string {
  switch (how) {
    case null:
    case undefined:
      return '';
    case 'expired':
      return 'ran out';
    case 'ended':
      return 'ended';
    case 'signed out':
      return 'signed out';
    case 'elevated again':
      return 'confirmed again';
    case 'stopped':
      return 'the factory stopped';
    case 'one request':
      return 'one request';
    default:
      return how;
  }
}

/** What a refusal asks of the page while it waits: what was said, what asked, and how it settles. */
export interface Asked {
  said: string;
  why: string;
  settle: (confirmed: boolean) => void;
}

/** The refusal waiting on the person, where one is: one at a time; another asked meanwhile waits on the same answer. */
export const asking = signal<Asked | null>(null);

/** What is drawn of time, on the page's clock: moved on while something is elevated (`views/elevated.tsx`). */
export const now = signal(Date.now());
