// A field that names pages (`of: ['@pages']`, `typed::fields::PAGES`), as
// plain values: which fields do, the pages it may name as rows a relation
// draws (by title, with its icon), and what its picker offers for what is
// typed.
//
// A relation of pages is drawn and picked from the pages whoever looks may
// read, which the client has whole already (`topicsread.ts`, as the Pages
// panel lists them): nothing more is asked of the daemon, and a page not
// among them is one they may not read (or one that is gone, which they are
// not told apart, since telling them apart would be reading it). Such a page
// is said as a hidden page, never by its title. A wiki's pages and a
// library's documents may be named; a library and its folders, which are
// pages of what is in them, are not.

import { said } from './table.ts';
import type { Field, Named, Row } from './table.ts';
import type { TopicLine } from './topicpage.ts';

/** What a relation of pages says it names (`typed::fields::PAGES`): no table can be called it. */
export const PAGES = '@pages';

export { HIDDEN_PAGE } from './table.ts';

/** Whether a field names pages, not rows of a table of its project. */
export function namesPages(field: Pick<Field, 'kind' | 'of'>): boolean {
  return (field.kind === 'record' || field.kind === 'records') && field.of[0] === PAGES;
}

/** Whether a page may be named by a relation: a wiki's page, or a library's document. */
export function nameable(line: Pick<TopicLine, 'kind'>): boolean {
  return line.kind === undefined || line.kind === 'document';
}

/** The fields a page is known by where it is named: its title. */
export const PAGE_FIELDS: Field[] = [{ name: 'title', kind: 'text', of: [], required: true } as Field];

/** A page as a row a relation draws: its title, and its icon as its `icon` field holds it. */
export function pageRow(line: TopicLine): Row {
  return { id: line.id, number: line.number, data: { title: line.title, icon: line.icon ?? '' }, position: line.position, created: line.created, updated: line.updated };
}

/** What a relation of pages names, for the pages whoever looks may read (`lines`): any other is hidden. */
export function pagesNamed(lines: TopicLine[]): Named[string] {
  return { fields: PAGE_FIELDS, rows: lines.filter(nameable).map(pageRow), hidden: true };
}

/** The icon of a page named, as its row holds it; nothing where it has none of its own. */
export function iconOfRow(row: Row | null | undefined): string | null {
  const icon = said(row?.data.icon).trim();
  return icon === '' ? null : icon;
}

/**
 * What a relation of pages offers for what was `typed`, none of those `held`
 * already, at most `most`: before anything is typed the pages last changed;
 * typed, a page whose id it is, then those whose title begins with it, then
 * those whose title holds it, whatever its capitals, each among them by title.
 */
export function pageOffers(lines: TopicLine[], typed: string, held: string[], most: number): { id: string; words: string; icon: string | null }[] {
  const words = typed.trim().toLowerCase();
  const open = lines.filter((line) => nameable(line) && !held.includes(line.id));
  const offer = (line: TopicLine) => ({ id: line.id, words: line.title, icon: line.icon });
  if (words === '') return [...open].sort((a, b) => b.updated - a.updated || a.title.localeCompare(b.title)).slice(0, most).map(offer);
  const title = (line: TopicLine) => line.title.toLowerCase();
  const byTitle = (a: TopicLine, b: TopicLine) => a.title.localeCompare(b.title);
  const exact = open.filter((line) => line.id.toLowerCase() === words);
  const begins = open.filter((line) => !exact.includes(line) && title(line).startsWith(words)).sort(byTitle);
  const holds = open.filter((line) => !exact.includes(line) && !title(line).startsWith(words) && title(line).includes(words)).sort(byTitle);
  return [...exact, ...begins, ...holds].slice(0, most).map(offer);
}
