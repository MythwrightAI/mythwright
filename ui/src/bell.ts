// The bell at the top right of the window: whoever is signed in told,
// from wherever they are, what happened that they may want to know of,
// and a log of it that drops down under the bell without taking them
// anywhere.
//
// What it lists is news, one short line each (`noticed.ts`): a card
// added to a board of a project they work in, a card come to Review or
// Done, a deployment ready or failed, a card a train landed, a page they
// follow changed, a message that names them. Not the inbox's lines again:
// the inbox keeps what waits on them (an approval, a review asked, a
// question put to them), and its place on the rail counts that. Each line
// says what happened and when; pressing one opens what it is of.
// Beside what the box holds it says how many wait unread in channels of
// another workspace than the one the side panel is of, which the foot of
// the side panel used to say: a line for each such workspace, which shows
// it.
//
// Here is what is worked out with no page: what the bell says, which lines
// are listed, what a line says happened, where the list drops to, and where
// the keyboard goes in it. What draws it is `views/bell.tsx`.

import { signal } from '@preact/signals';
import { asListed, ofConversation, whereOf } from './inbox.ts';
import type { Line } from './inbox.ts';

/** Whether the log under the bell is down. */
export const bellOpen = signal(false);


/** What the bell is called, for whoever hears it read out or points at it: that something waits unread on it, as its dot says (no number), and how many in channels of other workspaces. */
export function bellCalled(unread: number, elsewhere: number): string {
  const box = unread > 0 ? ', unread' : '';
  const away = elsewhere > 0 ? `, and ${elsewhere} unread in ${elsewhere === 1 ? 'a channel' : 'channels'} of another workspace` : '';
  return `Notifications${box}${away}`;
}

/**
 * The lines the log lists, the latest told first, as the bell gives them, a
 * window at a time (`noticed.ts`): a conversation that is archived waits
 * unread for nobody and is left to the inbox's own Archived part.
 */
export function listedOf(lines: Line[]): Line[] {
  return asListed(lines).live;
}

/** What happened, in a few words after who it was from: what a line is said to be in the log. */
export function happened(line: Line): string {
  const where = whereOf(line);
  // What replies to what they said, naming them or not (card 1169): to them, so whom it answers goes unsaid.
  if (line.why === 'replied' && (line.kind === 'named' || line.kind === 'commented')) {
    const of = line.on_record ? where.replace(/, in reply to .*$/, '') : where ? `in ${where}` : '';
    return of ? `replied to you ${of}` : 'replied to you';
  }
  switch (line.kind) {
    case 'named':
      return where ? `named you in ${where}` : 'named you';
    case 'message':
      return ofConversation(line) ? `wrote to you in ${line.said?.channel_title ?? 'a conversation'}` : where ? `wrote to you in ${where}` : 'wrote to you';
    case 'commented':
      return where ? `named you ${where}` : 'named you in a comment';
    case 'followed': {
      const on = line.on_record;
      if (on?.replied) return `replied ${where}`;
      if (on?.topic === 'record.commented') return `commented ${where}`;
      // What else changed a page is said as the page's history says it, after where it is.
      return where ? `changed ${where.replace(/^on /, '')}` : 'changed a page you follow';
    }
    case 'following':
      return line.why === 'digest' ? 'what you follow changed' : 'something you follow changed';
    case 'told':
      return 'told you';
    case 'given':
      return 'gave you a card';
    case 'decided':
      return 'answered a question';
    case 'notice':
      // A notice says who did what in its own words.
      return line.says ?? '';
    default:
      return where;
  }
}

/** A workspace other than the one the side panel is of, with how many wait unread in its channels. */
export interface Elsewhere {
  id: string;
  name: string;
  unread: number;
}

/** What a line of a workspace where something waits says. */
export const elsewhereSays = (where: Elsewhere): string => `${where.unread} unread in ${where.unread === 1 ? 'a channel' : 'channels'} of ${where.name}`;

/** The workspaces other than `showing` where anything waits unread in a channel, the most first, then by name. */
export function elsewhereOf(all: { id: string; name: string }[], showing: string | null, unreadIn: (id: string) => number): Elsewhere[] {
  return all
    .filter((one) => one.id !== showing)
    .map((one) => ({ id: one.id, name: one.name, unread: unreadIn(one.id) }))
    .filter((one) => one.unread > 0)
    .sort((a, b) => b.unread - a.unread || a.name.localeCompare(b.name));
}

/** Where the keyboard goes among `count` lines from line `at` (-1: none has it) for a key: none, for a key that moves nothing. */
export function stepTo(count: number, at: number, key: string): number | null {
  if (count <= 0) return null;
  switch (key) {
    case 'ArrowDown':
      return at < 0 ? 0 : Math.min(count - 1, at + 1);
    case 'ArrowUp':
      return at < 0 ? count - 1 : Math.max(0, at - 1);
    case 'Home':
      return 0;
    case 'End':
      return count - 1;
    default:
      return null;
  }
}

/** Between the log and the window's sides, and between it and the bell. */
const GUTTER = 8;
const GAP = 4;
/** How wide the log is where there is room. */
export const LOG_WIDTH = 380;
/** How tall the log is at most, however tall the window: a short list it scrolls, not a wall down the page. */
export const LOG_TALLEST = 520;

/**
 * Where the log is put, from the bell's box and the window's size: under
 * the bell, its right edge at the bell's, as wide as it is where there is
 * room and else the window's width less a gutter on each side, and no
 * taller than the room under it. It is never past either side.
 */
export function placed(bell: { left: number; right: number; bottom: number }, width: number, height: number): { left: number; top: number; width: number; maxHeight: number } {
  const wide = Math.min(LOG_WIDTH, width - 2 * GUTTER);
  const right = Math.min(width - GUTTER, Math.max(bell.right, GUTTER + wide));
  const left = Math.max(GUTTER, right - wide);
  const top = bell.bottom + GAP;
  return { left, top, width: wide, maxHeight: Math.max(120, Math.min(LOG_TALLEST, height - top - GUTTER)) };
}
