// A page of a wiki as its own page has it: which
// page an address means among the topics the page read, and where it is
// drawn as being. Plain values, so that
// its cases can read it; the tree itself is `wikis.ts`.
//
// An address is `/page/<words>-<number>` (`pageaddress.ts`): the words of
// a page's title and its number, which alone says which page it is, so that
// one renamed, or moved to another wiki, is still found by a link to it.
// Every address there was still opens: `/page/<wiki>/<page>`, the page of
// that wiki called so; `/page/<title>`, the one page of any wiki called so;
// and `/page/<id>` its page.

import { isTopicId, titleKey } from './topicpage.ts';
import type { TopicLine } from './topicpage.ts';
import { besideOf, readTree, subtreeOf } from './wikis.ts';
import { pageNumberIn } from './pageaddress.ts';
import type { Tree } from './wikis.ts';

/** A page as what it is under and how it stands says it: its id and title. */
export interface Named {
  id: string;
  title: string;
}

/** The tree of the topics as the page read them. */
export function treeOfLines(lines: readonly TopicLine[]): Tree {
  return readTree(
    lines.map((line) => ({
      id: line.id,
      parent: line.parent,
      position: line.position,
      owner: null,
    })),
  );
}

const called = (line: TopicLine, key: string) => titleKey(line.title) === key;

/** What an address names: the page, the pages it could be, or nothing. */
export type Found = { found: TopicLine } | { several: TopicLine[] } | null;

const ofThese = (these: TopicLine[]): Found => (these.length === 1 ? { found: these[0]! } : these.length > 1 ? { several: these } : null);

/**
 * The page `name` names, in the wiki `wiki` names where it says one. An id
 * is that page, wherever it is; words written as a page's address is
 * (`release-notes-12`, `12`) are the page of that number, whatever its
 * title now, where there is one. Failing those, the page of that wiki called
 * so, whatever its capitals; failing that, the one page of any wiki called
 * so; where several are, which they are; failing that, a library's page by
 * its id, or its one document called so. So the number wins over a title
 * that ends in one: an address of before that named a page `release-12` by
 * its title opens page 12 where there is a page 12, and that page where not.
 */
export function namedIn(every: readonly TopicLine[], wiki: string | null, name: string): Found {
  if (isTopicId(name)) return ofThese(every.filter((line) => line.id === name));
  const number = pageNumberIn(name);
  const numbered = number === null ? null : ofThese(every.filter((line) => line.id === `@-topics-${number}`));
  if (numbered) return numbered;
  // A library's page is named by its file's address, never by its title (`shelf.ts`).
  const lines = every.filter((line) => line.kind === undefined);
  const key = titleKey(name);
  if (wiki !== null) {
    const tree = treeOfLines(lines);
    const wikis = besideOf(tree, null)
      .map((top) => lines.find((one) => one.id === top.id)!)
      .filter((top) => top.id === wiki || titleKey(top.title) === titleKey(wiki));
    const pages = wikis.flatMap((top) => subtreeOf(tree, top.id)).map((page) => lines.find((one) => one.id === page)!);
    const there = ofThese(pages.filter((page) => called(page, key)));
    if (there) return there;
  }
  const anywhere = ofThese(lines.filter((line) => called(line, key)));
  if (anywhere) return anywhere;
  // A library's page by its id, and, where no page of a wiki is called so, a library's document by its title: the
  // address a document opened as a page was once given (`/page/12-13-2026`, card 1383), still in a browser's history,
  // its Recents and its bookmarks, opens it, and two called so are said as several are.
  const shelved = ofThese(every.filter((line) => line.kind !== undefined && line.id === name));
  return shelved ?? ofThese(every.filter((line) => line.kind === 'document' && called(line, key)));
}

/** A page's path in words, its wiki first: what the inbox says it by, and what says which of several a page is. */
export function pathSaid(above: readonly string[], title: string): string {
  return [...above, title].join(' › ');
}

/** The pages above a page as they are drawn over its title: its wiki and the last two, the rest folded into `…`. */
export function crumbsOf<T>(path: readonly T[]): {
  shown: (T | 'fold')[];
  folded: T[];
} {
  if (path.length <= 3) return { shown: [...path], folded: [] };
  return {
    shown: [path[0]!, 'fold', ...path.slice(-2)],
    folded: path.slice(1, -2),
  };
}

/** The pages directly under `id`, in the order they stand, as the list the page read says them: what tells it that one was made, moved or taken away. */
export function underOf(lines: readonly TopicLine[], id: string): string[] {
  return besideOf(treeOfLines(lines), id).map((line) => line.id);
}

/** Whether something said of the topics is of this page's place in its wiki: a page moved to it or from it. */
export function movedHereOrAway(event: { topic: string; data?: unknown }, id: string): boolean {
  if (event.topic !== 'topic.moved') return false;
  const data = (event.data ?? {}) as {
    parent?: unknown;
    was?: { parent?: unknown };
  };
  return data.parent === id || data.was?.parent === id;
}
