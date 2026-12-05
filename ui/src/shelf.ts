// A project's library as pages (card 734): the library a wiki of the one tree
// of pages, its folders and documents the pages under it, each as the daemon
// lists it among the pages (`topics::shelf`). What opens one, and what may be
// done to one in the tree, are here; the tree is `views/wikitree.tsx`.
//
// A document opens as its file does, drawn as every page is (`topicpage.tsx`,
// card 735), the library and a folder of it as the library's page. Where each
// is, is its file's: a document is carried under another page of its own
// library, and its file is moved there with it (`topics::carried`); nothing
// else is carried out of a library or into one. The Pages panel gathers the libraries by
// project (card 787, `byProject`): every project has one called `docs`, so a
// library's page is titled by its project and its name (`Shop Docs`) wherever it
// is named, and under its project's line it is its name alone. A page made under one is a
// document of the library, named by its title in the folder that page holds
// its pages in.

import type { Tab } from './tab.ts';
import type { TopicLine } from './topicpage.ts';
import type { Drawn } from './wikis.ts';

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

/** What a library is called under its project: its name, with a capital and spaces where it has dashes (`topics::shelf::called`). */
export function calledInProject(library: string): string {
  const spaced = library.replace(/[-_]/g, ' ');
  return spaced.charAt(0).toUpperCase() + spaced.slice(1);
}

/** A project's documents as the Pages panel lists them: the project, and its libraries in the order they stand, each with its pages. */
export interface ProjectDocuments<T> {
  project: string;
  name: string;
  libraries: Drawn<T>[];
}

/**
 * The wikis as the Pages panel lists them, apart from the libraries of projects: those gathered by their project
 * (what it is called is `nameOf`), the projects by name whatever its capitals. A project none of whose libraries is
 * among `drawn` is not among them.
 */
export function byProject<T extends Pick<TopicLine, 'kind' | 'project'>>(drawn: readonly Drawn<T>[], nameOf: (project: string) => string): { wikis: Drawn<T>[]; documents: ProjectDocuments<T>[] } {
  const wikis: Drawn<T>[] = [];
  const found = new Map<string, ProjectDocuments<T>>();
  for (const one of drawn) {
    const project = one.line.kind === 'library' ? one.line.project : null;
    if (!project) wikis.push(one);
    else if (found.has(project)) found.get(project)!.libraries.push(one);
    else found.set(project, { project, name: nameOf(project), libraries: [one] });
  }
  const documents = [...found.values()].sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: 'base' }) || (a.project < b.project ? -1 : 1));
  return { wikis, documents };
}

/** What a page of a library is, as the tree reads it. */
type Placed = Pick<TopicLine, 'id' | 'kind' | 'project' | 'library' | 'file' | 'parent'>;

/**
 * Whether a document carried in the tree may land under `into`: only a document, under another page of its own
 * library (the library, a folder of it, a document), never under itself or a page under it, and not where it is
 * already. Nothing where neither is a library's, whose landing is a wiki's (`wikis.ts`).
 */
export function documentLands(lines: readonly Placed[], node: string, into: string | null): boolean | null {
  const page = lines.find((one) => one.id === node);
  const under = into === null ? null : (lines.find((one) => one.id === into) ?? null);
  if (!page?.kind && !under?.kind) return null;
  if (page?.kind !== 'document' || !under?.kind || under.project !== page.project || under.library !== page.library) return false;
  if (page.parent === under.id || !page.file || !under.file) return false;
  const stem = page.file.replace(/\.md$/, '');
  return under.file !== stem && !under.file.startsWith(`${stem}/`) && under.id !== page.id;
}
