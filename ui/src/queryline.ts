// A view's filter written as a line, in the syntax people know from issue trackers' search (card 36):
// `is:open label:bug assignee:@me no:assignee -label:ops`, typed into a view's search and read on Enter. The daemon
// reads it (`typed::queried`, through `GET …/rows?q=`, which holds the rows it answers to the same) into conditions of
// the view's filter as it keeps them, so that what the line says becomes the view's chips, the reader's own until
// saved as any change of a view is; its words that are no qualifier stay in the search. What it could not read is
// said back, and filters nothing. This holds nothing of the page, so that its tests can read it.

import { createContext } from 'preact';
import { call } from './api.ts';
import type { Condition, FilterPart } from './filtering.ts';

/** Whether a line says a qualifier (`label:bug`, `-label:ops`, `is:open`), and so is read as a filter, not words. */
export function qualified(line: string): boolean {
  return /(^|\s)-?[a-z][a-z_-]*:[^\s/]/i.test(line);
}

/** What the daemon read a line as. */
export interface Queried {
  filter: Condition[];
  /** Its words that are no qualifier, to search for. */
  find: string;
  /** What of it could not be read, as it was written, with why. */
  unread: { said: string; why: string }[];
}

/** A view's place (`<project>.<table>.<view>`) as the daemon's rows are asked by. */
export function placeOf(at: string): { project: string; table: string; view: string } | null {
  const [project, table, ...view] = at.split('.');
  return project && table && view.length > 0 ? { project, table, view: view.join('.') } : null;
}

/** The line read by the daemon against the view at `at`, as whoever asks. */
export async function readLine(at: string, line: string): Promise<Queried> {
  const place = placeOf(at);
  if (!place) return { filter: [], find: line, unread: [] };
  const asked = new URLSearchParams({ view: place.view, q: line, limit: '1' });
  const answer = await call<{ query?: Queried }>('GET', `/collections/${encodeURIComponent(place.project)}/${encodeURIComponent(place.table)}/rows?${asked}`);
  return answer.query ?? { filter: [], find: line, unread: [] };
}

/** A view's filter with what a line read added after it, each condition once. */
export function withRead(filter: FilterPart[], read: Condition[]): FilterPart[] {
  const same = (one: FilterPart, other: Condition) => JSON.stringify(one) === JSON.stringify(other);
  return [...filter, ...read.filter((one) => !filter.some((had) => same(had, one)))];
}

/** What of a line could not be read, in a sentence: nothing where all of it was. */
export function unreadSaid(unread: Queried['unread']): string {
  return unread.map((one) => `${one.said}: ${one.why}`).join('; ');
}

/**
 * What reads a line typed in a view's search (`QueryLine`, given by the view's row of tools, `TuneRow`): its qualifiers
 * made conditions of the view's filter, after those in force; what it answers is what the line said beside. Nothing
 * outside a row of tools, where the search is words alone.
 */
export const QueryLine = createContext<((line: string) => Promise<Queried>) | null>(null);
