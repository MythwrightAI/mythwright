// What the bell's lines and the kinds of notice come to, worked out with no
// page: what a notice opens, how the kinds are listed in Settings and what
// a switch says of where it stands, and what the bell comes to as
// something is said of the box. What reads and follows is `noticed.ts`.

import { afterAway, afterRead, afterUnread } from './inbox.ts';
import type { Changed, Line } from './inbox.ts';

/** One kind of notice, as Settings shows it to whoever asks. */
export interface Kind {
  kind: string;
  label: string;
  /** The event it is said from; empty for the inbox's own lines that are news. */
  topic: string;
  says: string;
  told: boolean;
  shipped: boolean;
  /** Whether it rings for whoever asks, of the project asked of where one was. */
  told_now: boolean;
  /** What they chose themselves, and what the project chose; nothing where nobody did. */
  mine: boolean | null;
  project: boolean | null;
}

/** What a notice opens, from what it is about: a card, a row, a page, a run, a project, a project's environments, a channel, the notes of the releases. */
export type Opened =
  | { kind: 'card'; id: string; project: string }
  | { kind: 'record'; id: string }
  | { kind: 'page'; id: string }
  | { kind: 'run'; id: string }
  | { kind: 'project'; id: string }
  | { kind: 'environment'; project: string; name: string }
  | { kind: 'channel'; id: string }
  | { kind: 'releases'; id: string };

/** What a notice opens, or nothing where it opens nothing (or is no notice). */
export function opensNotice(line: Line): Opened | null {
  if (line.kind !== 'notice') return null;
  const split = line.about.indexOf(':');
  if (split < 0) return null;
  const [what, id] = [line.about.slice(0, split), line.about.slice(split + 1)];
  if (!id) return null;
  switch (what) {
    case 'card':
      return { kind: 'card', id, project: line.project ?? id.replace(/-\d+$/, '') };
    case 'environment': {
      const slash = id.indexOf('/');
      return slash < 0 ? null : { kind: 'environment', project: id.slice(0, slash), name: id.slice(slash + 1) };
    }
    case 'record':
    case 'page':
    case 'run':
    case 'project':
    case 'channel':
    case 'releases':
      return { kind: what, id };
    default:
      return null;
  }
}

/** The kinds as Settings lists them: those said from an event first, as they ship, then the inbox's own lines. */
export function kindsListed(kinds: Kind[]): Kind[] {
  return [...kinds].sort((a, b) => Number(a.topic === '') - Number(b.topic === '') || Number(b.shipped) - Number(a.shipped) || a.label.localeCompare(b.label));
}

/** What a kind's switch says of where its state comes from, for whoever reads it out. */
export function choiceSaid(kind: Kind): string {
  if (kind.mine !== null) return 'you chose';
  if (kind.project !== null) return 'the resource group chose';
  return kind.told ? 'on unless you say' : 'off unless you say';
}

/** What the bell comes to as something is said of the box: its lines, its count, and whether it is to be read again. */
export function heardOnBell(lines: Line[], unread: number, owner: string, event: Changed, now: number): { lines: Line[]; unread: number; again: boolean } {
  const data = event.data;
  if (data.owner !== owner) return { lines, unread, again: false };
  const counted = typeof data.notices === 'number' ? data.notices : unread;
  switch (event.topic) {
    case 'inbox.told':
      return { lines, unread: counted, again: data.bell === true };
    case 'inbox.read':
      return { lines: afterRead(lines, data.lines ?? [], now), unread: counted, again: false };
    case 'inbox.unread':
      return { lines: afterUnread(lines, data.lines ?? []), unread: counted, again: false };
    case 'inbox.away':
      return { lines: afterAway(lines, data.lines ?? []), unread: counted, again: false };
    default:
      return { lines, unread, again: false };
  }
}

