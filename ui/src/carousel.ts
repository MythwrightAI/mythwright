// Files looked at one at a time over the window and stepped through (card 994; the owner, 2026-12-06: "see
// attachments in a modal with carousel features to swipe through the images"), in `views/carousel.tsx`: what each
// is shown as, where a step goes, which keys step, and when a swipe or a trackpad's sideways scroll is a step.
// Functions of plain values, with their cases (`carousel.test.ts`).

import { peekKind } from './peeked.ts';
import type { PeekKind } from './peeked.ts';
import { DRAWN_PICTURES, played } from './pictures.ts';

/** One file the viewer may show, as much of it as showing it needs. */
export interface Viewed {
  id: string;
  name: string;
  media: string;
  size: number;
}

/** How a file is shown in the viewer: drawn, played (a video or a sound), or as a file is peeked at (a table, text, a PDF, or said not to be shown). */
export type ViewedAs = 'video' | 'sound' | PeekKind;

/**
 * How `one` is shown. A picture is drawn as one (an SVG too: drawn as a picture, nothing in it runs); a video or a
 * sound is played, by the kinds a channel and a page play (`played`); anything else is shown as a file attached to a
 * message is peeked at.
 */
export function viewedAs(one: { name: string; media: string }): ViewedAs {
  const type = one.media.split(';')[0]!.trim().toLowerCase();
  if (DRAWN_PICTURES.includes(type)) return 'picture';
  const plays = played(type);
  if (plays) return plays;
  return peekKind(one.name, one.media);
}

/** Which of `count` is shown after a step `by` from `at`: round from the last to the first and back. */
export function stepped(at: number, by: number, count: number): number {
  if (count <= 0) return 0;
  return (((at + by) % count) + count) % count;
}

/** Where `at` of `count` is said: "2 of 5". */
export const placeSaid = (at: number, count: number): string => `${at + 1} of ${count}`;

/** What a key pressed in the viewer does: steps back or on, or goes to the first or the last; `null` where it is not the viewer's. */
export function keyed(key: { key: string; ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean; shiftKey?: boolean }, at: number, count: number): number | null {
  if (key.ctrlKey || key.metaKey || key.altKey || count < 2) return null;
  if (key.key === 'ArrowRight' || key.key === 'PageDown') return stepped(at, 1, count);
  if (key.key === 'ArrowLeft' || key.key === 'PageUp') return stepped(at, -1, count);
  if (key.key === 'Home') return 0;
  if (key.key === 'End') return count - 1;
  return null;
}

/** How far a finger goes sideways before it is a swipe, in pixels. */
export const SWIPE_PX = 40;

/**
 * Which way a finger that went `dx` across and `dy` down swiped: on (-1 moved left, so the next is shown) as a page
 * is turned, back, or none where it went too little or more down than across.
 */
export function swiped(dx: number, dy: number): 1 | -1 | 0 {
  if (Math.abs(dx) < SWIPE_PX || Math.abs(dx) < Math.abs(dy) * 1.5) return 0;
  return dx < 0 ? 1 : -1;
}

/** How far a trackpad scrolls sideways before it is a step, in pixels. */
export const SCROLL_PX = 60;
/** How long a trackpad is still before what it scrolls next is a gesture of its own, in milliseconds. */
export const SCROLL_QUIET_MS = 220;

/** A trackpad's sideways scroll as it is heard: how far this gesture went, when it was last heard, and whether it stepped. */
export interface Scrolled {
  sum: number;
  last: number;
  stepped: boolean;
}

export const STILL: Scrolled = { sum: 0, last: -Infinity, stepped: false };

/**
 * A wheel heard (`dx` across, `dy` down, at `at` milliseconds): what the gesture comes to, and a step where this one
 * took it past `SCROLL_PX` across. One gesture steps once, however long it goes on gliding; a gesture is the scrolls
 * with no gap of `SCROLL_QUIET_MS` between them. Scrolling more down than across is not a step.
 */
export function wheeled(was: Scrolled, dx: number, dy: number, at: number): { now: Scrolled; step: 1 | -1 | 0 } {
  const fresh = at - was.last > SCROLL_QUIET_MS;
  const base = fresh ? { sum: 0, stepped: false } : was;
  if (Math.abs(dy) > Math.abs(dx)) return { now: { sum: base.sum, last: at, stepped: base.stepped }, step: 0 };
  const sum = base.sum + dx;
  if (base.stepped || Math.abs(sum) < SCROLL_PX) return { now: { sum, last: at, stepped: base.stepped }, step: 0 };
  return { now: { sum, last: at, stepped: true }, step: sum > 0 ? 1 : -1 };
}
