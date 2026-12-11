// Chat about this… (card 1105): what the part of a table's Tools panel that talks about the table in a channel works
// out, as plain values: which channels are offered and in what order, and what a message sent from there says of the
// table as its context. Nothing here imports from the page.

import type { Channel } from './api.ts';
import { mayChange } from './channeldocs.ts';
import type { Writer } from './channeldocs.ts';

/** What names the table in a channel's Docs and in a message's context: its address as a resource. */
export const tableDoc = (project: string, name: string): string => `table:${project}/${name}`;

/**
 * The channels offered to chat about a table of `project` in: those `by` may write in (as the daemon holds it, the
 * same rule that offers adding to a channel's Docs), never a conversation, which is no channel; the project's own
 * first, then the rest, each by its name; and, where something is typed, those whose name or title holds it.
 */
export function chatChannels(all: Channel[], project: string, by: Writer, typed: string): Channel[] {
  const sought = typed.trim().toLowerCase().replace(/^#/, '');
  const named = (one: Channel) => (one.kept ? (one.title ?? one.name) : one.name);
  return all
    .filter((one) => !one.conversation && mayChange(one, by))
    .filter((one) => sought === '' || named(one).toLowerCase().includes(sought))
    .sort((one, other) => Number(other.project === project) - Number(one.project === project) || named(one).localeCompare(named(other)));
}

/** What a table is looked at as, for a message's context: its view by name, and its filter in words where it has one. */
export interface Looked {
  project: string;
  name: string;
  /** What it is called where it is read. */
  title: string;
  /** Where it opens at the view looked at, from the top of the factory's page (`/shop/stock#open`). */
  path: string;
  view: string;
  /** Its filter in words, each condition as its chip says it; empty where it has none. */
  filter: string[];
}

/** The line a message sent from the part ends with: the table as a link, with its view and filter, and its address. */
export function contextLine(looked: Looked): string {
  const filter = looked.filter.length > 0 ? `, filtered to ${looked.filter.join('; ')}` : '';
  return `About [${looked.title}](${looked.path}) (\`${tableDoc(looked.project, looked.name)}\`, its view ${looked.view}${filter})`;
}

/** A message as it is sent from the part: what was written, and under it the table as its context. */
export function withContext(written: string, looked: Looked): string {
  return `${written.trim()}\n\n${contextLine(looked)}`;
}
