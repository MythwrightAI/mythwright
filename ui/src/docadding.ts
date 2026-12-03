// What Add a document offers in a channel's Docs (card 835): a menu under
// the button, nothing else opened. Before anything is typed, the six
// documents the person opened most recently (what Recent in the side panel
// reads, `latelykept.ts`) that are there still and that the channel does
// not keep already; as words are typed, the documents the search finds for
// them (`/api/search`, as Search everything does); then always a line that
// makes a new document of that title in a library and keeps it here. Both
// are held to the projects of the channel's workspace, as pins are, or of
// the person's workspaces where the channel is of none. Pure functions with their
// cases (`docadding.test.ts`); the menu is `views/docadd.tsx`.

import type { Entry, Hit } from './api.ts';
import { documentAt } from './library.ts';
import type { Tab } from './tab.ts';

/** How many of what was lately opened are offered. */
export const RECENT = 6;

/** A line of the menu that adds a document already there. */
export interface Offer {
  doc: string;
  title: string;
  where: string;
}

/** A library, as the page has it of a project's tables. */
interface Shelved {
  name: string;
  store: string;
  at?: string | null;
}

/** What a file of a project is kept as: a library's document by its record, else the file as `<project>/<path>`. */
function offerOf(project: string, path: string, title: string | null, libraries: Record<string, Shelved[] | undefined>): Offer {
  const document = documentAt(libraries[project] ?? [], project, path);
  const name = path.split('/').at(-1) ?? path;
  return { doc: document ? document.record : `${project}/${path}`, title: title ?? (document ? name.replace(/\.md$/, '') : name), where: `${project}/${path}` };
}

/**
 * The documents lately opened, the latest first, that the channel does not keep: files of `within` (the projects of the
 * channel's workspace) that are there still, as `trees` (each project's files, as read when the menu opened) say, each
 * once, `RECENT` at most.
 */
export function recentOffers(recent: Tab[], libraries: Record<string, Shelved[] | undefined>, kept: string[], within: string[], trees: Record<string, Entry[] | undefined>): Offer[] {
  const has = new Set(kept);
  const offers: Offer[] = [];
  for (const tab of recent) {
    if (tab.kind !== 'file' || !within.includes(tab.project)) continue;
    if (!(trees[tab.project] ?? []).some((entry) => !entry.dir && entry.path === tab.path)) continue;
    const offer = offerOf(tab.project, tab.path, null, libraries);
    if (has.has(offer.doc) || offers.some((one) => one.doc === offer.doc)) continue;
    offers.push(offer);
    if (offers.length === RECENT) break;
  }
  return offers;
}

/**
 * The documents and files the search found in `within` (the projects of the channel's workspace, as pins are held to it),
 * as lines that add them: where it says where they are, less what is kept, each once.
 */
export function foundOffers(hits: Hit[], libraries: Record<string, Shelved[] | undefined>, kept: string[], within: string[]): Offer[] {
  const has = new Set(kept);
  const offers: Offer[] = [];
  for (const hit of hits) {
    if ((hit.kind !== 'document' && hit.kind !== 'file') || !hit.project || !hit.link.path || !within.includes(hit.project)) continue;
    const offer = offerOf(hit.project, hit.link.path, hit.title || null, libraries);
    if (has.has(offer.doc) || offers.some((one) => one.doc === offer.doc)) continue;
    offers.push({ ...offer, where: hit.place ? `${hit.place} · ${offer.where}` : offer.where });
  }
  return offers;
}

/** Where a new document may be made: the libraries of the channel's project, or, where it has none, of the projects offered. */
export function placesFor(channelProject: string | null, projects: string[], libraries: Record<string, Shelved[] | undefined>): { project: string; library: string }[] {
  const of = (project: string) => (libraries[project] ?? []).filter((one) => one.store === 'documents').map((one) => ({ project, library: one.name }));
  const own = channelProject ? of(channelProject) : [];
  return own.length > 0 ? own : projects.flatMap(of);
}
