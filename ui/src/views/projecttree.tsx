// A project in the side panel, with what it has under it: drawn as its
// outline says where somebody arranged it (`outline.ts`, read by
// `outlined.ts`), in folders of the outline's own, and as it always was
// where nobody did. A thing is drawn the same wherever it stands: its
// line, what folds under it and what it opens are as they always were.

import type { ComponentChildren } from 'preact';
import { useContext } from 'preact/hooks';
import type { Collection, Entry, Project } from '../api.ts';
import { openedByName, outlineFold, projectFold } from '../folds.ts';
import { FILE, FILES_FOLDER, NOTHING_INSIDE, OUTLINE_FOLDER, PROJECT, tableOfThing, thingFold, thingLine } from '../linemarks.ts';
import { isLink, keysOf, laidOut, usualOf } from '../outline.ts';
import type { Laid } from '../outline.ts';
import { outlineOf, thingShown } from '../outlined.ts';
import { drawnFirst, filesBounded, holds, moreSaid, ofProject, shows } from '../panelsought.ts';
import { channels, collections, listedOf, lookAt, trees, turned, turnedTo } from '../store.ts';
import { treeCalled, underOf } from '../related.ts';
import { RelatedTree } from './relatedtree.tsx';
import type { Tab } from '../store.ts';
import { tableCalled } from '../called.ts';
import { titled } from '../table.ts';
import { parentOf } from '../util.ts';
import { forChannel, More } from './grouped.tsx';
import { droppedInLibrary } from './bringing.tsx';
import { Line } from './navtree.tsx';
import { ThingRows } from './thingrows.tsx';
import { TableViews } from './viewrows.tsx';
import { LibraryPages, LinkedPages } from './wikitree.tsx';
import { linkedBy } from '../outlinelinks.ts';
import { Inside } from './inside.tsx';
import { hiddenNow } from '../arrangedkept.ts';
import { drawMore, filesMost, Sought, typedIn } from './panelseek.tsx';
import { makeLines, mayMake } from './repomade.tsx';
import { projectMenu } from './spaces.tsx';
import { documentAt, folderLines, hideLine, listingOf, mayArrange, removalLines, thingLines } from './outline.tsx';
import { useCarried } from './outlinedrag.tsx';
import { TrustMark } from './trusted.tsx';
import { linkCalled, LinkLine } from './outlinelinks.tsx';
import { asOpened } from '../tab.ts';
import { refreshCollections, tablesUnread } from '../tablesread.ts';
import { dragProject, dropProject, mayPlace } from './projectplaced.tsx';

/**
 * A project in the sidebar: its name, which opens its own page, and under
 * it what the project has. Its board, once a blueprint has made it one,
 * and whatever else a blueprint keeps for it (tables, libraries,
 * mockups); its environments; its pipelines; the blueprints it runs;
 * its Git page and its files where its folder is one whoever added it
 * said. Each is directly under the project, or in a folder of its
 * outline where somebody put it there. The arrow beside the name folds
 * all of it away.
 */
export function ProjectTree({ project, more, inside }: { project: Project; more?: ComponentChildren; inside?: ComponentChildren }) {
  const { id, name } = project;
  const found = useContext(Sought);
  // Its lines carried to another place, by whoever may arrange it (`outlinedrag.tsx`).
  const carried = useCarried(project);
  // What was typed in the box holds it open where something under it was found, whatever its fold was left as.
  const hold = holds(found, ofProject.project(id));
  const home: Tab = { kind: 'project', id };
  // What it lists today, in the order it always did, and those laid out as its outline says.
  const listing = listingOf(project);
  // Less what its reader hid from it, which is theirs alone (`arranged.ts`).
  const hidden = hiddenNow(id);
  const laid = laidOut(keysOf(listing).filter((thing) => !hidden.has(thing)), outlineOf(id));
  // Whether its tables could not be read (`tablesread.ts`): said under it, with a way to ask again, until they are.
  const unread = id in tablesUnread.value;
  // Whether anything is listed under it: one added alone, in a folder of the factory's making, has nothing yet, and says so unfolded.
  const any = laid.length > 0 || unread || !!inside;
  // Dragged onto another project's row, or onto a group's, it is put there; dropped on, what was dragged is put under it (card 1476).
  const may = mayPlace();
  // Its name opens its page and unfolds it, so that what it has is in view under it: the row stays where it is and
  // what it has comes below it. Its toggle is what folds it again. One with nothing under it is only opened.
  const opened = () => {
    const next = any ? openedByName(turned.value, projectFold(id), hold) : null;
    if (next) turnedTo(next);
  };
  return (
    <Line
      own={{ 'data-project': id }}
      at={projectFold(id)}
      mark={PROJECT.mark}
      label={name}
      strong
      tab={home}
      onName={opened}
      held={hold}
      empty={!any && !found}
      beside={<TrustMark project={id} />}
      more={more}
      onContextMenu={projectMenu(project)}
      under={carried}
      row={{ ...dragProject(id, may), ...dropProject({ under: id }, may) }}
    >
      {/* Nothing here is gathered under a word for what the project is: one may be a shop's code or the research
          for a book, and its board is of its work whichever it is. */}
      <Laids project={project} laid={laid} />
      {unread && <TablesUnread project={id} />}
      {/* The projects put under it, each a project of its own drawn as one always is. */}
      {inside}
    </Line>
  );
}

/** Said under a project whose tables could not be read: what it lists may lack them, and they can be asked for again. */
function TablesUnread({ project }: { project: string }) {
  return (
    <span class="nav-note inside tables-unread" role="status" data-tables-unread={project}>
      Tables could not be read.{' '}
      <button type="button" class="link" onClick={() => void refreshCollections(project)}>
        Try again
      </button>
    </span>
  );
}

/** The lines of a project as they are laid out: each thing, and each folder of its outline with what is in it. */
function Laids({ project, laid }: { project: Project; laid: Laid[] }) {
  const found = useContext(Sought);
  const { id } = project;
  return (
    <>
      {laid.map((one) =>
        'folder' in one ? (
          shows(found, ofProject.folder(id, one.folder)) && (
            <div key={`folder:${one.folder}`} data-outline={one.folder} data-place={one.folder}>
              <Line
                at={outlineFold(id, one.folder)}
                mark={OUTLINE_FOLDER.mark}
                label={one.name}
                held={holds(found, ofProject.folder(id, one.folder))}
                empty={one.items.length === 0 && !found}
                more={mayArrange() && <More label={`${one.name}: more`} items={() => folderLines(project, { id: one.folder, name: one.name })} />}
              >
                <Laids project={project} laid={one.items} />
              </Line>
            </div>
          )
        ) : (
          <Thing key={one.thing} project={project} thing={one.thing} />
        ),
      )}
    </>
  );
}

/** One thing of a project, by its key, drawn as it always was, with what can be done with it at its line's end for whoever may arrange the project. */
function Thing({ project, thing }: { project: Project; thing: string }) {
  const found = useContext(Sought);
  if (!shows(found, ofProject.thing(project.id, thing))) return null;
  // A channel or a page that belongs elsewhere, shown here too (`outlinelinks.tsx`): called what it is called there.
  if (isLink(thing)) {
    const called = linkCalled(project.id, thing);
    const page = linkedBy(thing);
    // A channel's link has its channel's menu first, as its line in the Channels panel has it (card 1477), then the link's own.
    const channel = page?.kind === 'channel' ? channels.value.find((one) => one.id === page.id) : undefined;
    const items = () => [...(channel ? forChannel(channel) : []), ...thingLines(project, thing), hideLine(project, thing, mayArrange())];
    return (
      <LinkLine project={project.id} thing={thing} more={<More label={`${called}: more`} items={items} />}>
        {/* A linked page unfolds into the pages under it, as the Pages panel draws them (card 1035). */}
        {page?.kind === 'page' && !found && <LinkedPages page={page.id} />}
      </LinkLine>
    );
  }
  // A document of its library shown in a folder (card 1110): its line opens its file, called by its title.
  if (thing.startsWith('entry:')) {
    const path = thing.slice('entry:'.length);
    const called = thingShown(project.id, thing) ?? documentAt(project.id, path)?.title ?? path.slice(path.lastIndexOf('/') + 1);
    return <Line place={thing} mark={FILE.mark} label={called} tab={asOpened({ kind: 'file', project: project.id, path })} more={<More label={`${called}: more`} items={() => [...thingLines(project, thing), hideLine(project, thing, mayArrange())]} />} />;
  }
  // The line of a tree of tables has its menu in its own row, over what it unfolds.
  const tree = treeAt(project, thing);
  // Hiding it from the tree is anybody's own, and so its menu is anybody's.
  const more = <More label={`${thingCalled(project, thing)}: more`} items={() => [...thingLines(project, thing), hideLine(project, thing, mayArrange()), ...removalLines(project, thing)]} />;
  if (tree) return <Tree project={project} thing={thing} tree={tree} more={more} />;
  // The Repo's menu is its own, with what can be made in it.
  if (thing === 'repo') return <Repo project={project} />;
  return <ThingLine project={project} thing={thing} more={more} />;
}

/** The table at the top of a tree of tables (`related.ts`) that the thing `thing` is the line of, where it is one. */
function treeAt(project: Project, thing: string): Collection | null {
  if (!thing.startsWith('table:') && !thing.startsWith('library:')) return null;
  const name = thing.slice(thing.indexOf(':') + 1);
  const listed = listedOf(project.id);
  const top = listed.find((one) => one.name === name);
  return top && underOf(name, listed).length > 0 ? top : null;
}

/** A table or library that others hang under, by what their records name: the line of their one tree, called by what keeps them together where something does. */
function Tree({ project, thing, tree, more }: { project: Project; thing: string; tree: Collection; more: ComponentChildren }) {
  const found = useContext(Sought);
  if (!shows(found, ofProject.thing(project.id, thing))) return null;
  const kind = thing.startsWith('table:') ? 'table' : 'library';
  const label = thingShown(project.id, thing) ?? treeCalled(tree.name, listedOf(project.id)) ?? (kind === 'table' ? tableOf(project.id, tree.name) : said(project.id, thing));
  return <RelatedTree project={project} top={tree} label={label} tab={{ kind, project: project.id, name: tree.name }} place={thing} more={more} />;
}

/** What a thing's line says, for what its menu is called: what somebody named it, else what it always said. */
function thingCalled(project: Project, thing: string): string {
  const tree = treeAt(project, thing);
  if (tree) return thingShown(project.id, thing) ?? treeCalled(tree.name, listedOf(project.id)) ?? said(project.id, thing);
  if (thing.startsWith('table:')) return tableOf(project.id, thing.slice('table:'.length));
  return said(project.id, thing);
}

/** What a thing's line says that is not a table's: what somebody named it for everybody, else what it always said. */
const said = (project: string, thing: string): string => thingShown(project, thing) ?? usualOf(thing);

/** What a table of a project is called for people (`called.ts`). */
function tableOf(project: string, name: string): string {
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  return table ? tableCalled(table) : titled(name);
}

/** The page a thing of a project opens, by its key: none for one that is not a page here. */
function pageOf(id: string, thing: string): Tab | null {
  const [kind, called] = [thing.slice(0, thing.indexOf(':')), thing.slice(thing.indexOf(':') + 1)];
  if (thing === 'board') return { kind: 'board', project: id };
  // Whatever else a blueprint keeps for it as a table. One that says it sits beside another is not listed: it is reached from that one's page (`sits.ts`).
  if (kind === 'table') return { kind: 'table', project: id, name: called };
  // What is written about it, where a blueprint has made its documents a library.
  if (kind === 'library') return { kind: 'library', project: id, name: called };
  // Pages to try an idea with, where a blueprint has made a folder of them its mockups.
  if (kind === 'mockups') return { kind: 'mockups', project: id, name: called };
  // Its design library, where it has one: tokens and components drawn in each variant, light and dark.
  if (thing === 'design') return { kind: 'design', project: id };
  // Its environments, where it says any: one it has none of is made from its own page.
  if (thing === 'environments') return { kind: 'environments', project: id };
  if (thing === 'insights') return { kind: 'insights', project: id };
  // Its pipelines, where it has any of its own: one with none is offered them from its own page's gear.
  if (thing === 'pipelines') return { kind: 'pipelines', project: id };
  // What runs in it: each blueprint, its settings and its runs (`blueprints.tsx`).
  if (thing === 'blueprints') return { kind: 'blueprints', project: id };
  // Its repository, where its folder is a git repository of its own: what git says of it and what the packages installed show of it.
  if (thing === 'git') return { kind: 'git', project: id };
  return null;
}

/**
 * A thing's line: its toggle, its mark, its name, which opens its page,
 * and its menu. A board and a table unfold into their views and those into
 * their rows (`viewrows.tsx`), a library into its pages and mockups into
 * their first rows, read as they are unfolded; Environments, Blueprints and Git
 * into the project's environments, what it runs and its branches, read
 * the same (`inside.tsx`); anything else is a page and nothing more, and
 * unfolded says that nothing is inside.
 */
function ThingLine({ project, thing, more }: { project: Project; thing: string; more?: ComponentChildren }) {
  const { id } = project;
  const found = useContext(Sought);
  const tab = pageOf(id, thing);
  if (!tab) return null;
  const lined = thingLine(thing);
  const table = tableOfThing(thing);
  const label = tab.kind === 'table' ? tableOf(id, tab.name) : said(id, thing);
  // Files dropped on a library's line go in its own folder.
  const onFiles = tab.kind === 'library' ? (files: File[]) => void droppedInLibrary(id, tab.name, files) : undefined;
  return (
    <Line at={thingFold(id, thing)} place={thing} mark={lined.mark} label={label} tab={tab} more={more} onFiles={onFiles} empty={lined.under === 'nothing'}>
      {/* While something is typed the panel draws what its box found, which no row of these is among. */}
      {/* A library unfolds into its pages, as the Pages panel draws them (`shelf.ts`); mockups into their first rows; any
          other table into its views, each into its rows, or into its rows where it has one view (card 929). */}
      {tab.kind === 'library' && !found && <LibraryPages project={id} library={tab.name} />}
      {table && tab.kind === 'mockups' && !found && <ThingRows project={id} name={table} page={tab} />}
      {table && tab.kind !== 'library' && tab.kind !== 'mockups' && !found && <TableViews project={id} name={table} thing={thing} page={tab} />}
      {lined.under === 'held' && !found && <Inside project={id} thing={thing} page={tab} />}
    </Line>
  );
}

/**
 * Its folder, whatever is in it, where whoever added it said a folder: one
 * the factory made for it is no line here, since nobody asked for files,
 * and is reached from the project's own page. The fold is remembered under
 * the word it was first kept by (`folds.ts`).
 */
function Repo({ project }: { project: Project }) {
  const { id, name } = project;
  const found = useContext(Sought);
  const key = `project:${id}`;
  // While something is typed, the files found are drawn so many at a time.
  const text = typedIn('resources');
  // What can be made in its repo, by whoever may write its files: offered on the Repo line and on each folder's.
  const making = mayMake().length > 0;
  const bounded = filesBounded(id, trees.value[id] ?? [], found, filesMost(id, text), drawnFirst);
  return (
    <Line
      at={thingFold(id, 'repo')}
      place="repo"
      mark={thingLine('repo').mark}
      label={said(id, 'repo')}
      tab={{ kind: 'repo', project: id }}
      called={`${name} repo`}
      held={holds(found, ofProject.files(id))}
      onOpen={() => lookAt(id)}
      more={
        <More
          label={`More for ${name} repo`}
          items={() => [
            ...makeLines(id, '', `${key}:repo`),
            ...[...thingLines(project, 'repo'), hideLine(project, 'repo', making || mayArrange())].map((line, at) => (at === 0 && making ? { ...line, apart: true } : line)),
          ]}
        />
      }
    >
      <Entries project={id} entries={trees.value[id] ?? []} under="" kept={bounded?.kept ?? null} />
      {/* A search that finds a great many files draws so many of them, and says how many more there are. */}
      {bounded && bounded.more > 0 && (
        <Line mark={{ sign: 'more' }} label={moreSaid(bounded.more)} press={() => drawMore(id, text)} named={{ class: 'nav-item nav-more' }} />
      )}
    </Line>
  );
}

function Entries({ project, entries, under, kept }: { project: string; entries: Entry[]; under: string; kept: Set<string> | null }) {
  const found = useContext(Sought);
  const making = mayMake().length > 0;
  // While something is typed, only what was found and is within the bound is drawn (`filesBounded`).
  const here = entries.filter((entry) => parentOf(entry.path) === under && (kept ? kept.has(ofProject.entry(project, entry.path)) : shows(found, ofProject.entry(project, entry.path))));
  // Blueprints first: they are what runs the project.
  here.sort(drawnFirst);
  return (
    <>
      {here.map((entry) =>
        entry.dir ? (
          <Line
            key={entry.path}
            at={`project:${project}:folder:${entry.path}`}
            mark={FILES_FOLDER.mark}
            label={entry.name}
            held={holds(found, ofProject.entry(project, entry.path))}
            more={making && <More label={`More for ${entry.name}`} items={() => makeLines(project, entry.path, `project:${project}:folder:${entry.path}`)} />}
          >
            <Entries project={project} entries={entries} under={entry.path} kept={kept} />
          </Line>
        ) : (
          <Line key={entry.path} mark={FILE.mark} tab={asOpened({ kind: 'file', project, path: entry.path })} label={entry.name} />
        ),
      )}
      {here.length === 0 && !found && <span class="nav-note inside">{NOTHING_INSIDE}</span>}
    </>
  );
}
