// What notices and the kinds of notice come to, worked out with no page:
// what a notice (a line of the inbox said from an event) opens, how the
// kinds are listed in System's What you are told and what a switch says of
// where it stands. What asks the daemon is `noticed.ts`.

import type { Line } from './inbox.ts';

/** One kind of notice, as What you are told shows it to whoever asks. */
export interface Kind {
  kind: string;
  label: string;
  /** The event it is said from; empty for the inbox's own lines that are news. */
  topic: string;
  says: string;
  told: boolean;
  shipped: boolean;
  /** Whether it is told whoever asks, of the project asked of where one was. */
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

/** The kinds as What you are told lists them: those said from an event first, as they ship, then the inbox's own lines. */
export function kindsListed(kinds: Kind[]): Kind[] {
  return [...kinds].sort((a, b) => Number(a.topic === '') - Number(b.topic === '') || Number(b.shipped) - Number(a.shipped) || a.label.localeCompare(b.label));
}

/** What a kind's switch says of where its state comes from, for whoever reads it out. */
export function choiceSaid(kind: Kind): string {
  if (kind.mine !== null) return 'you chose';
  if (kind.project !== null) return 'the project chose';
  return kind.told ? 'on unless you say' : 'off unless you say';
}
