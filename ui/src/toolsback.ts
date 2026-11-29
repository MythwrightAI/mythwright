// The way back in the Tools panel beside a channel, kept as a short trail.
//
// What the panel shows is a few things at once (which tab, the card on its
// Board, whoever is read about under Channel, a thread in front), and
// pressing something inside it (a name in a card's comments, a card named
// by an agent, a card a relation names) puts something else there. Each
// such step leaves what was showing on the trail, with what it was called,
// the tab it was on and where it was scrolled; the back line at the top
// of the panel, or Alt and the left arrow, returns to it. Something opened
// from outside the panel (a name in the channel, a line of the inbox, an
// address, another tab shown) starts the trail afresh. It is not kept over
// reading the page again. Nothing here reads the page: this is the
// trail, and `views/toolsback.tsx` keeps it.

import { MEMBERS } from './context.ts';
import type { Scrolled } from './returned.ts';

/** What the panel shows, as far as a step away and back goes by. */
export interface Place {
  /** The reader's tab showing: `board`, the Channel tab (`MEMBERS`), or another. */
  tab: string | null;
  /** A thread or the composer in front of the tabs, or neither. */
  front: 'thread' | 'write' | null;
  /** The card open on the Board tab, and the comment it was opened at. */
  card: string | null;
  at: number | null;
  /** Whoever is read about under Channel. */
  member: string | null;
}

/** One step away: where from, what it was called and on which of its tabs, where it was scrolled, and what it opened. */
export interface Left {
  from: Place;
  to: Place;
  name: string;
  /** The tab inside it that was showing (a card's Comments), where it has tabs. */
  on: string | null;
  scrolls: Scrolled[];
}

/** How many steps are kept: past this the oldest goes. */
export const KEPT = 20;

/** What a place shows, by the one part of it that is seen: two places of one key look the same. */
export function keyOf(place: Place): string {
  if (place.front) return `front:${place.front}`;
  if (place.tab === 'board') return `board:${place.card ?? ''}`;
  if (place.tab === MEMBERS) return `member:${place.member ?? ''}`;
  return `tab:${place.tab ?? ''}`;
}

/**
 * Whether a place shows one thing, to be gone back to: a card, somebody,
 * a thread or what is being written. A list (the board, the channel's
 * members, what was attached) is not: the way back to it is its own.
 */
export function isThing(place: Place): boolean {
  if (place.front) return true;
  if (place.tab === 'board') return place.card !== null;
  if (place.tab === MEMBERS) return place.member !== null;
  return false;
}

/** The trail with one step more, where the step is one: from a thing, to something else. The oldest goes past `KEPT`. */
export function pushed(trail: Left[], step: Left): Left[] {
  if (!isThing(step.from) || keyOf(step.from) === keyOf(step.to)) return trail;
  return [...trail, step].slice(-KEPT);
}

/** The step the back line offers to go back on: the last, while what it opened is what shows. */
export function lineOf(trail: Left[], now: Place): Left | null {
  const last = trail.at(-1);
  return last && keyOf(last.to) === keyOf(now) ? last : null;
}

/** Going back one step: the place to show again, and the trail without it. Nothing where the back line is not offered. */
export function backFrom(trail: Left[], now: Place): { to: Left; trail: Left[] } | null {
  const to = lineOf(trail, now);
  return to ? { to, trail: trail.slice(0, -1) } : null;
}

/** What the back line says: what it shows (`shop-571 · Comments`), and what it says to whoever hears it read. */
export function lineWords(step: Pick<Left, 'name' | 'on'>): { shows: string; says: string } {
  const on = step.on?.trim() || null;
  return { shows: on ? `${step.name} · ${on}` : step.name, says: on ? `Back to ${step.name}, ${on}` : `Back to ${step.name}` };
}

/** The comment a card is to be shown at again: the one it was opened at, only while its Comments is the tab showing. */
export function atAgain(place: Place, on: string | null, comments: string): number | null {
  return on === comments ? place.at : null;
}

/** Whether a key press asks to go back in the panel: Alt and the left arrow, with nothing else held, and nothing being typed. */
export function goesBack(event: { key: string; altKey?: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }, typing: boolean): boolean {
  return !typing && event.key === 'ArrowLeft' && event.altKey === true && !event.ctrlKey && !event.metaKey && !event.shiftKey;
}

/**
 * What becomes of a part being put back where it was scrolled, as it is
 * found now: waited for, not yet there or not yet long enough; there; or
 * to be scrolled. Unlike a tab shown again (`putBack`), a part the view
 * scrolled itself is put back all the same: a card opened at a comment
 * brings it into view once read, and the reader had left it elsewhere.
 */
export function holdAt(kept: Scrolled, found: { top: number; left: number; most: number; mostLeft: number } | null): 'wait' | 'there' | { top: number; left: number } {
  if (!found) return 'wait';
  if (Math.abs(found.top - kept.top) <= 1 && Math.abs(found.left - kept.left) <= 1) return 'there';
  if (found.most < kept.top - 1 || found.mostLeft < kept.left - 1) return 'wait';
  return { top: kept.top, left: kept.left };
}

/**
 * What the store tells as something is opened in the panel (`showMember`,
 * `showCard`), which `views/toolsback.tsx` answers: it stands on the store,
 * which cannot ask it. `leaving` comes before the panel changes, `came` after.
 */
export const toolsKeeper = { leaving: (): void => {}, came: (): void => {} };
