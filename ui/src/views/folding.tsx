// The two buttons at the head of the Resources panel, and of the Channels
// panel, that fold, and unfold, every fold of the panel at once
// (`folds.ts`).
//
// Collapse all forgets every fold of the panel that is kept, which is
// everything folded, since all of it starts folded. Expand all unfolds
// every fold of what was read: the panel's parts, each project it lists
// and what each of those has that folds, a board's, a table's or a
// library's rows, a project's environments, blueprints and branches,
// where they were read on this page and are some; a line that holds
// nothing stays folded, and so does one its reader hid. A
// project's files whose folder was not looked at on this page stay
// folded, so that it asks the daemon for nothing: unfolded, each would
// have the daemon look at its project's folder (`lookAt`).
//
// In the Channels panel Collapse all forgets every fold of that panel,
// which folds every branch and every channel, and Expand all unfolds every
// branch it draws (what is pinned, each group, each project's channels and
// what is archived) and every channel it lists with who is in it, so that
// all of it is in view: both apply to the channels too.

import { held } from '../chosen.ts';
import { channelsUnfolded, foldedAll, ofChannels, ofTopicsPanel, resourcesFolds, topicsUnfolded, unfoldedAll } from '../folds.ts';
import { foldersOf, keysOf } from '../outline.ts';
import { tableOfThing, thingFold, thingsUnfolded } from '../linemarks.ts';
import { linkLeaves, linksNow } from '../linksheld.ts';
import { listingOf } from './outline.tsx';
import { rowsRead } from './thingrows.tsx';
import { viewsRead } from './viewrows.tsx';
import { libraryPageOf } from '../shelf.ts';
import { topics, topicsRead } from '../topicsread.ts';
import { heldRead } from './inside.tsx';
import { hiddenNow } from '../arrangedkept.ts';
import { outlineOf } from '../outlined.ts';
import { workspaces } from '../spaces.ts';
import { hasLooked, projects, projectsFolder, trees, turned, turnedTo } from '../store.ts';
import { foldersIn, placed } from '../foldered.ts';
import { listed as listedIn } from '../workspaces.ts';
import { channelsDrawn } from './grouped.tsx';
import { topicsListedNow } from './topics.tsx';
import { holding } from '../wikis.ts';
import { signs } from './signs.tsx';

/** Every page of the wikis the Topics panel lists that holds pages: what its Expand all unfolds. */
function topicsHolding(): string[] {
  const { listed, documents, closed } = topicsListedNow();
  return holding([...listed, ...documents.flatMap((one) => one.libraries), ...closed]);
}

/** Expand all of the Topics panel: every page that holds pages, the closed wikis, and the projects' documents. */
function topicsExpanded(): string[] {
  const { closed, documents } = topicsListedNow();
  return topicsUnfolded(turned.value, closed.length > 0, topicsHolding(), documents.map((one) => one.project));
}

function expandAll(): void {
  const listed = listedIn(projects.value, workspaces.value, held.value);
  const read = listed.map((project) => ({
    id: project.id,
    files: project.folder !== 'own' && hasLooked(project.id) ? (trees.value[project.id] ?? null) : null,
    folders: foldersOf(outlineOf(project.id)?.items ?? []),
    // What its reader hid from its tree is left as it is.
    things: thingsUnfolded(project.id, keysOf(listingOf(project)).filter((thing) => !hiddenNow(project.id).has(thing)), (thing) => {
      const table = tableOfThing(thing);
      // A library unfolds into its pages (`LibraryPages`): how many are directly under it, where they were read.
      if (table && thing.startsWith('library:')) return libraryRead(project.id, table);
      // Mockups by their first rows; any other table by the rows of its views (`viewrows.tsx`).
      if (table && thing.startsWith('mockups:')) return rowsRead(project.id, table);
      return table ? viewsRead(project.id, table) : heldRead(project.id, thing);
    }).concat(linksUnfolded(project.id)),
  }));
  turnedTo(unfoldedAll(turned.value, resourcesFolds(read, foldersIn(placed(listed, projectsFolder.value)))));
}

/** The folds Expand all unfolds of a project's links: each to a page that holds pages its reader may read (card 1035). */
function linksUnfolded(project: string): string[] {
  const leaves = new Set(linkLeaves(project));
  return linksNow(project)
    .filter((link) => !leaves.has(link.key) && !hiddenNow(project).has(link.key))
    .map((link) => thingFold(project, link.key));
}

/** How many pages are directly under a project's library, as the pages were read: none where they were not. */
function libraryRead(project: string, name: string): number | null {
  if (!topicsRead.peek()) return null;
  const wiki = libraryPageOf(topics.value, project, name);
  return wiki ? topics.value.filter((one) => one.parent === wiki).length : null;
}

/** Collapse all and Expand all, beside the panel's name: of the Resources panel unless it is said to be of the Channels panel or the Topics panel. */
export function FoldAll(props: { of?: 'channels' | 'topics' }) {
  const collapse = () => turnedTo(foldedAll(turned.value, props.of === 'channels' ? ofChannels : props.of === 'topics' ? ofTopicsPanel : undefined));
  const expand = () =>
    props.of === 'channels'
      ? turnedTo(channelsUnfolded(turned.value, channelsDrawn()))
      : props.of === 'topics'
        ? turnedTo(topicsExpanded())
        : expandAll();
  return (
    <>
      <button class="ghost icon brand-act" aria-label="Collapse all" title="Collapse all" onClick={collapse}>
        {signs.foldAll()}
      </button>
      <button class="ghost icon brand-act" aria-label="Expand all" title="Expand all" onClick={expand}>
        {signs.unfoldAll()}
      </button>
    </>
  );
}
