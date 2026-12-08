// Page…, first of New… in a project's tree (card 1110; the owner, 2026-12-07, of a folder's New…: "here we should be
// able to create a new page"). What it makes is the project's own page (`newpage.ts`): a document of its library where
// it has one, a page of its wiki where it has pages of its own and no library, and where it has neither the page that
// begins its wiki, said before it is made. Its title is asked first, in one line, with that said under it, since a
// document's file is named by it as the library's own New page asks it; then it is made, shown in the folder the menu
// is of (a document by its file, `entry:<path>`; a wiki's page as a link to it), the folder unfolded, and opened to be
// written. Offered to whoever may arrange the project and write its pages.

import { signal } from '@preact/signals';
import { useEffect } from 'preact/hooks';
import type { Project } from '../api.ts';
import { outlineFold, projectFold } from '../folds.ts';
import { madeSaid, nodeOf, pageMade } from '../newpage.ts';
import { changeOutline } from '../outlined.ts';
import { libraryPageOf, isShelved, tabOfPage, calledInProject } from '../shelf.ts';
import { librariesOf, me, openTab } from '../store.ts';
import { lineOf, titled } from '../topicpage.ts';
import { readTopics, topics, topicsApi, topicsRead } from '../topicsread.ts';
import { Named, unfolded } from './outline.tsx';
import type { Drawn } from './outline.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';
import { covers } from '../holds.ts';

/** What Page… was asked in: the project, the folder (`null` for its top) and what that is called, and what the project lists. */
interface Asked {
  project: Project;
  into: string | null;
  where: string;
  listed: string[];
}

const asked = signal<Asked | null>(null);

/** The line of New… that makes a page where it is (`into`, called `where`): none for whoever may not write pages. */
export function pageLine(drawn: Drawn, into: string | null, where: string): Offered[] {
  // Whoever may write pages (records), whatever pages the factory has yet: this may be its first.
  if (!covers(me.value?.principal.scopes ?? [], 'records:write')) return [];
  return [{ label: 'Page…', mark: signs.page(), act: () => (asked.value = { project: drawn.project, into, where, listed: drawn.listed }) }];
}

/** The title asked for a page Page… makes, while it is asked: drawn once, by the frame. */
export function NewPageAsked() {
  const now = asked.value;
  return now ? <Asking key={`${now.project.id}:${now.into ?? ''}`} asked={now} onClose={() => (asked.value = null)} /> : null;
}

function Asking({ asked: { project, into, where, listed }, onClose }: { asked: Asked; onClose: () => void }) {
  // Which pages are the project's wiki's is read with the factory's pages, once, where they were not read yet.
  useEffect(() => {
    if (!topicsRead.peek()) void readTopics();
  }, []);
  const wiki = topics.value.filter((one) => !isShelved(one) && one.project === project.id).length;
  const made = pageMade(librariesOf(project.id), wiki);
  const library = made.kind === 'document' ? calledInProject(made.library) : '';
  const save = async (typed: string) => {
    const title = titled(typed).title;
    if (!topicsRead.peek()) await readTopics();
    let handed;
    if (made.kind === 'document') {
      const shelf = libraryPageOf(topics.peek(), project.id, made.library);
      if (!shelf) throw new Error(`${project.name}'s ${library} library could not be read: try again.`);
      handed = await topicsApi.makeUnder(title, shelf);
    } else {
      handed = await topicsApi.make(title, { project: project.id });
    }
    const page = lineOf(handed);
    await readTopics();
    await changeOutline(project.id, { op: 'put', node: nodeOf(page), into, before: null }, listed);
    unfolded(projectFold(project.id), ...(into ? [outlineFold(project.id, into)] : []));
    openTab(tabOfPage(page));
  };
  return (
    <Named
      title={`New page in ${where}`}
      label="Title"
      typed=""
      says={madeSaid(made, project.name, library, where)}
      check={(typed) => titled(typed).refused}
      same={() => false}
      save={save}
      onClose={onClose}
    />
  );
}
