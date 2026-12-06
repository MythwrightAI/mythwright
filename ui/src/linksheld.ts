// A project's links as the page draws them (`outlinelinks.ts`): from its
// outline as the daemon handed it, and the channels and pages the page has
// now, so that a channel archived or a page put in the Trash is passed over
// at once and drawn again as it comes back.
//
// The daemon hands an outline with no link to what its reader may not read
// then. A channel they come to read later (let into a private one) and a
// page given back from the Trash were left out of the outline they were
// handed, and say nothing of the projects that link them, so each project's
// outline is read again when one of those comes: a channel the page did not
// have before, or a page it had and lost. Nothing is asked otherwise.

import { effect, signal } from '@preact/signals';
import { covers } from './holds.ts';
import { readOutline, outlineOf, outlines } from './outlined.ts';
import { LINK_PAGE, thingsOf } from './outline.ts';
import { channelLinkable, drawnLinks } from './outlinelinks.ts';
import type { LinkDrawn } from './outlinelinks.ts';
import { channels, me, projects } from './store.ts';
import { topics, wantTopics } from './topicsread.ts';
import { pagesUnder } from './wikis.ts';

/** The links of `project` that are drawn, in its outline's order. */
export function linksNow(project: string): LinkDrawn[] {
  const outline = outlineOf(project);
  return outline ? drawnLinks(thingsOf(outline.items), channels.value, topics.value) : [];
}

/** The pages under a linked page `id` as the page has them (those its reader may read), each with its own. */
export const linkedPages = (id: string) => pagesUnder(topics.value, id);

/** The links of `project` that unfold into nothing: a channel, and a page with no page under it that its reader may read. */
export function linkLeaves(project: string): string[] {
  return linksNow(project)
    .filter((link) => link.linked.kind === 'channel' || linkedPages(link.linked.id).length === 0)
    .map((link) => link.key);
}

/** What is being linked to a project from its New… (`views/outlinelinks.tsx` asks it): a channel or a page, put in the folder `into` (the top, where nothing). */
export const linkAsked = signal<{ project: string; into: string | null; kind: 'channel' | 'page' } | null>(null);

// A page is drawn by its title as the pages read have it: they are read once an outline links one, for whoever may read them.
effect(() => {
  const linksPages = Object.values(outlines.value).some((outline) => outline && thingsOf(outline.items).some((key) => key.startsWith(LINK_PAGE)));
  if (linksPages && covers(me.value?.principal.scopes ?? [], 'records:read')) wantTopics();
});

const readAgain = () => {
  for (const project of projects.peek()) void readOutline(project.id);
};

let channelsHad: Set<string> | null = null;
effect(() => {
  const now = new Set(channels.value.filter(channelLinkable).map((channel) => channel.id));
  // The first reading, and none after somebody signs out, is no channel come: every outline is read as its project is listed.
  const came = channelsHad !== null && channelsHad.size > 0 && [...now].some((id) => !channelsHad!.has(id));
  channelsHad = now;
  if (came) readAgain();
});

let pagesHad = new Set<string>();
const pagesGone = new Set<string>();
effect(() => {
  const now = new Set(topics.value.map((page) => page.id));
  for (const id of pagesHad) if (!now.has(id)) pagesGone.add(id);
  const back = [...now].some((id) => pagesGone.has(id));
  for (const id of now) pagesGone.delete(id);
  pagesHad = now;
  if (back) readAgain();
});
