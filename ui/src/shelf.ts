// A project's library as pages (card 734): the library a wiki of the one tree
// of pages, its folders and documents the pages under it, each as the daemon
// lists it among the pages (`topics::shelf`). What opens one, and what may be
// done to one in the tree, are here; the tree is `views/wikitree.tsx`.
//
// A document opens as its file does (`docpage.tsx`), the library and a folder
// of it as the library's page. Where each is, is its file's: it is not carried
// in the tree, nor is anything carried into it; a page made under one is a
// document of the library, named by its title in the folder that page holds
// its pages in.

import type { Tab } from './tab.ts';
import type { TopicLine } from './topicpage.ts';

/** Whether a page is one of a project's library: the library, a folder of it or a document. */
export function isShelved(line: { id: string; kind?: TopicLine['kind'] }): boolean {
  return line.kind !== undefined;
}

/** What pressing a page opens: a document as its file, a library or a folder of it as the library's page, and any other page as itself. */
export function tabOfPage(line: Pick<TopicLine, 'id' | 'title' | 'kind' | 'project' | 'library' | 'file'>): Tab {
  if (line.kind === 'document' && line.project && line.file) return { kind: 'file', project: line.project, path: line.file };
  if (line.kind && line.project && line.library) return { kind: 'library', project: line.project, name: line.library };
  return { kind: 'topic', id: line.id, title: line.title };
}

/** The page of a project's library, among the pages read: what its line in the project's tree unfolds into. */
export function libraryPageOf(lines: Pick<TopicLine, 'id' | 'kind' | 'project' | 'library'>[], project: string, library: string): string | null {
  return lines.find((one) => one.kind === 'library' && one.project === project && one.library === library)?.id ?? null;
}
