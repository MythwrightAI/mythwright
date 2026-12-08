// A take an agent asked for (`mw blueprint take`, `told::taken`): what
// somebody else applied moved onto the version its blueprint finds now,
// once whoever applied it approves, and still running as them. As a told
// line's part shows it: who asks to move what, onto which version, whom it
// runs as before and after, what that version may use, how it stands, and
// whether whoever reads may approve or decline it, which is the daemon's
// to say. Nothing here asks anything or holds anything of the page, so that
// its tests can read it.

import { nameOf } from './behaving.ts';

/** A take asked for, as whoever reads is shown it (`Asks::shown_take`). */
export interface Take {
  ask: string;
  kind: 'take';
  project: string;
  blueprint: string;
  version: string;
  /** The version the blueprint finds there now: another than `version` once it was loaded again. */
  finds: string;
  instances: { id: string; key: string; was: string }[];
  /** What the version may use, held by whoever it runs as. */
  needs: string[];
  applier: { actor: string; name: string };
  asker: { actor: string; name: string };
  status: 'waiting' | 'approved' | 'declined' | 'stale' | 'withdrawn' | 'expired';
  decided: { by: string; name: string; at: number; why: string; took?: { key: string; failed?: string }[] } | null;
  at: number;
  may: boolean;
  why_not?: string | null;
}

/** The part of a told line that names a take asked for: what it comes to now, or why the reader is shown nothing of it. */
export interface TakePart {
  kind: 'take';
  project: string | null;
  take?: Take;
  ask?: string;
  refused?: string;
}

/** What is moved, in words: `tally`, or `2 instances (recount, tally)`. */
function moved(take: Take): string {
  const keys = take.instances.map((one) => one.key);
  return keys.length === 1 ? String(keys[0]) : `${keys.length} instances (${keys.join(', ')})`;
}

/** What the part is headed with: who asks to move what of which blueprint onto which version. */
export function takeHead(take: Take): string {
  return `${take.asker.name} asks to move ${moved(take)} of ${nameOf(take.blueprint)} onto version ${take.version}`;
}

/** Whom it runs as, and what the version may use: what approving gives the version. */
export function takeRunsAs(take: Take): string {
  const uses = take.needs.length > 0 ? `, and may use ${take.needs.join(', ')}` : '';
  return `It runs as ${take.applier.name} before and after${uses}.`;
}

/** How it stands, in words: what waits, or what it came to and by whom. */
export function takeStanding(take: Take): string {
  const by = take.decided?.name || 'Somebody';
  const why = take.decided?.why?.trim() ? `: ${take.decided.why.trim()}` : '';
  switch (take.status) {
    case 'waiting':
      return `It waits for ${take.applier.name} to approve it, and nothing moves until then.`;
    case 'approved': {
      const failed = (take.decided?.took ?? []).filter((one) => one.failed).map((one) => `${one.key} (${one.failed})`);
      const left = failed.length > 0 ? ` Not taken: ${failed.join(', ')}.` : '';
      return `${by} approved it: it takes version ${take.version} and runs as ${take.applier.name} still.${left}`;
    }
    case 'declined':
      return `${by} declined it${why}, and nothing moved.`;
    case 'stale':
      return `${nameOf(take.blueprint)} finds another version since, so this take is not made.`;
    case 'expired':
      return 'Nobody decided it in the time it waits, and nothing moved.';
    case 'withdrawn':
      return 'It was withdrawn, and nothing moved.';
  }
}

/** What whoever reads is offered: Approve and Decline, or neither and why where the daemon says. */
export function takeOffered(take: Take): { decide: boolean; why: string | null } {
  if (take.status !== 'waiting') return { decide: false, why: null };
  return take.may ? { decide: true, why: null } : { decide: false, why: take.why_not ?? null };
}

/** What a decision came to, said once the daemon has answered. */
export function takeDecidedSaid(take: Take): string | null {
  switch (take.status) {
    case 'approved':
      return `Approved: ${moved(take)} of ${nameOf(take.blueprint)} take version ${take.version}.`;
    case 'declined':
      return `Declined: nothing of ${nameOf(take.blueprint)} moves.`;
    default:
      return null;
  }
}
