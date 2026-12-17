// The Topics panel as one tree of wikis: each
// wiki a line at the top in the order it stands, the pages under it to any
// depth, every page that holds pages a fold of the panel's (`TOPICS.page`,
// folded as it starts), a closed page faint where it is and a closed wiki
// under Closed at the panel's end. Beside the wikis, after them, each
// project's libraries are a line of the panel's own (card 1167; they were
// one fold, Project documents, card 787), called by the project's name with
// the project's mark, so that none reads as an unnamed Docs: it is its
// library's line where it has one, and holds a line for each where it has
// several. What is listed, and what the panel's
// box finds, is `topics.tsx`; the plain values are `wikis.ts`. Each page
// has its icon where a line has its glyph (`pageicon.tsx`), after the box
// that folds it where it holds pages, as every line of a project's tree
// has its toggle and its mark, each in a column of its own (`marked` in
// `folding.css`): a page that holds none keeps the box's room. Where its
// reader chose chevrons (`folds` of their appearance), a page that holds
// pages has its icon in its fold's square instead, turned into the fold's
// chevron while the line is pointed at, as Notion's does. For whoever may
// change a page its icon is a button of its own that opens the icon's
// picker (`treeicon.tsx`).
//
// Each line has, for whoever may write records, a `+` that makes a page
// under it at once, called Untitled, unfolds the line and opens the page,
// with its title in a field in the line, selected, to be written (saved on
// Enter and as it is left, Escape keeping Untitled; on a phone, where the
// panel is put away as a page is opened, the page is opened once its title
// is written); and a menu: New page,
// Rename…, Move to… (`wikimoved.tsx`), Open in a new tab in a browser, and
// Move to Trash. New topic at the panel's head makes a wiki the same way, the
// own of the workspace the panel is of: it asks no place.
//
// A line is carried to another place in the tree by the general carry
// (`treedrag.tsx`): every page says what it is (`data-place`) and, since
// any page can hold pages, that it can hold lines (`data-outline`), on its
// own element with what is under it drawn inside it. Where it lands is one
// move (`topicsApi.move`), and only where the daemon would take it
// (`landing` in `wikis.ts`): never under itself, and never into a wiki of
// another workspace. A page carried to the top is a wiki of its own.
//
// Nothing is drawn ahead of what the daemon answers: a move may be refused,
// and what is drawn is the reading after it (`topicsread.ts`).

import { effect, signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { held } from '../chosen.ts';
import { TOPICS, topicFoldsGone } from '../folds.ts';
import { names, inPlace } from '../inplace.ts';
import { phone } from '../phone.ts';
import { holds, ofTopics, shows } from '../panelsought.ts';
import type { Found } from '../panelsought.ts';
import { api, call } from '../api.ts';
import type { Project } from '../api.ts';
import { projectNamed } from '../called.ts';
import { isCurrent } from '../panelcurrent.ts';
import { attempt, openTab, projects, tabKey, toast, turn, turned, turnedTo } from '../store.ts';
import type { Tab } from '../store.ts';
import { lineOf, statusSaid, titled, whereSaid } from '../topicpage.ts';
import type { TopicLine } from '../topicpage.ts';
import { readTopics, topics, topicsApi, topicsRead, wantTopics } from '../topicsread.ts';
import { calledInProject, documentLands, isShelved, landsBefore, libraryLands, libraryPageOf, tabOfPage } from '../shelf.ts';
import type { ProjectDocuments } from '../shelf.ts';
import { Twist } from '../ui.tsx';
import { classes } from '../util.ts';
import { MARKS, PROJECT } from '../linemarks.ts';
import { landing, pagesUnder, UNTITLED } from '../wikis.ts';
import type { Drawn } from '../wikis.ts';
import { More } from './grouped.tsx';
import { RowActs } from './rowacts.tsx';
import { TreeIcon } from './treeicon.tsx';
import { showInProject } from './outlinelinks.tsx';
import { linkedPages } from '../linksheld.ts';
import { appearance } from '../appearancekept.ts';
import { Fold, MarkOf } from './navtree.tsx';
import type { Offered } from './grouped.tsx';
import { newTabLines } from './newtab.tsx';
import { mayArrange, Named, unfolded } from './outline.tsx';
import { NothingFound } from './panelseek.tsx';
import { signs } from './signs.tsx';
import { removeLine } from './tableremoved.tsx';
import { FieldIcon } from './pageicon.tsx';
import { mayArrangeTopic, mayMakeTopic, topicsListedNow } from './topics.tsx';
import { saidDeleted } from './trash.tsx';
import { useTreeCarry } from './treedrag.tsx';
import { followMoved, WikiMoved } from './wikimoved.tsx';
import { offer } from './rowmenu.tsx';

/** What the daemon said, as a page says it: its own sentence, without the marks a terminal reads commands by. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

/** The page just made whose title is being written in its line, until it is saved or let be. */
const writing = signal<string | null>(null);

/** The project whose name is being written in its library's line (Rename…, card 1475), until it is saved or let be. */
const naming = signal<string | null>(null);

/** What is being asked of a page, until it is answered or put away: a library's page asks a new page's title first (`new`). */
const asking = signal<{ kind: 'rename' | 'move' | 'new'; id: string; discussion?: boolean } | null>(null);

// The fold of a page that is not there is dropped once the topics are read: nothing else would take it away.
effect(() => {
  if (!topicsRead.value) return;
  const libraries = topics.value.flatMap((one) => (one.kind === 'library' && one.project ? [one.project] : []));
  const gone = topicFoldsGone(turned.value, topics.value.map((one) => one.id), libraries);
  if (gone.length > 0) turnedTo([...turned.value].filter((one) => !gone.includes(one)));
});

/**
 * Makes a page under `under`, or a wiki of the workspace the panel is of
 * where nothing, called Untitled, with its discussion on where it is made
 * as one (New discussion) and off otherwise (New page): read, unfolded
 * where it is, opened, and its title in its line to be written. What the
 * daemon refuses is said.
 */
async function makePage(under: TopicLine | null, discussion = false): Promise<void> {
  try {
    const now = held.value;
    const made = under
      ? await topicsApi.makeUnder(UNTITLED, under.id, discussion)
      : await topicsApi.make(UNTITLED, now.kind === 'space' ? { workspace: now.id } : {}, '', discussion);
    await readTopics();
    if (under) unfolded(TOPICS.page(under.id));
    // On a phone the panel is put away as a page is opened, and the title is written in it first: the page is
    // opened once it is.
    if (!phone.value) openTab({ kind: 'topic', id: made.id, title: UNTITLED });
    writing.value = made.id;
  } catch (refused) {
    toast(said(refused), true);
  }
}

/** Moves `page` under `under` (the top where nothing), before `before` (the end where nothing): whether it came there; a refusal is said. */
async function movePage(page: string, under: string | null, before: string | null): Promise<boolean> {
  const was = topics.value.find((one) => one.id === page);
  const folds = turned.peek();
  try {
    const moved = lineOf(await topicsApi.move(page, under, before));
    await readTopics();
    followMoved(was, moved, folds);
    return true;
  } catch (refused) {
    toast(said(refused), true);
    return false;
  }
}

/**
 * What a library's page's menu offers (`shelf.ts`): a page under it, which is a document of the library named by the
 * title asked for first, since its file is named by it; and a document's, it called something else and moved to the
 * Trash, or moved under another page of its library, which moves its file (`topics::carried`).
 */
function shelfLines(line: TopicLine, ofProject: boolean): Offered[] {
  const tab = tabOfPage(line);
  // The library itself, removed into the Trash with its documents behind a question, for whoever may (`tableremoved.tsx`).
  const removal = line.kind === 'library' && line.project && line.library ? removeLine(line.project, line.library) : [];
  // A project's one library is called by the project: renaming it renames the project, its id and folder as they are,
  // for whoever may as `mw project rename` may (card 1475).
  const project = ofProject && line.kind === 'library' ? line.project : null;
  const rename: Offered[] = project && mayArrange() ? [{ label: 'Rename…', mark: signs.pencil(), act: () => (naming.value = project) }] : [];
  // A library is placed among the pages, and put back with the libraries, by whoever may arrange pages (card 1474).
  const placing: Offered[] = line.kind === 'library' && mayArrangeTopic() ? [{ label: 'Move to…', mark: signs.move(), act: () => (asking.value = { kind: 'move', id: line.id }) }] : [];
  if (!mayMakeTopic()) return [...newTabLines(tab), ...rename, ...placing, ...removal];
  const trash = async () => {
    const gone = await attempt(() => api.removeRecord(line.id));
    if (gone === undefined) return;
    saidDeleted(gone as { trash?: string; kept?: number | null }, line.title);
    await readTopics();
  };
  const document = line.kind === 'document';
  return [
    { label: 'New page', mark: signs.plus(), act: () => (asking.value = { kind: 'new', id: line.id }) },
    { label: 'New discussion', mark: signs.chat(), act: () => (asking.value = { kind: 'new', id: line.id, discussion: true }) },
    ...rename,
    ...placing,
    ...(document ? [{ label: 'Rename…', mark: signs.pencil(), act: () => (asking.value = { kind: 'rename', id: line.id }) }] : []),
    ...(document ? [{ label: 'Move to…', mark: signs.move(), act: () => (asking.value = { kind: 'move', id: line.id }) }] : []),
    ...newTabLines(tab),
    ...(document ? [{ label: 'Move to Trash', mark: signs.bin(), look: 'grave' as const, apart: true, act: () => void trash() }] : []),
    ...removal,
  ];
}

/** Makes a document called `title` under a library's page, its discussion on where asked: read, unfolded where it is, and opened as its file. */
async function makeShelved(under: string, title: string, discussion: boolean): Promise<void> {
  const made = await topicsApi.makeUnder(title, under, discussion);
  await readTopics();
  unfolded(TOPICS.page(under));
  openTab(tabOfPage(lineOf(made)));
}

/** Whether any of the pages named is a library's, which nothing is carried to or from but as `libraryLands` says. */
const shelvedAmong = (ids: (string | null | undefined)[]): boolean => ids.some((id) => id && topics.value.some((one) => one.id === id && isShelved(one)));

/** What a page's menu offers: for whoever may write records, a page under it, it called something else, moved and moved to the Trash; and in a browser, it opened in a tab of its own. */
function pageLines(line: TopicLine, ofProject = false): Offered[] {
  if (isShelved(line)) return shelfLines(line, ofProject);
  const tab: Tab = { kind: 'topic', id: line.id, title: line.title };
  // Shown under a project too, staying in its wiki, by whoever may arrange projects (`outlinelinks.tsx`).
  const shown = showInProject({ kind: 'page', id: line.id }, line.title || 'Untitled');
  // Whoever may arrange pages and not write them is offered Move to… alone, which offers no other owner (card 905, B1b).
  const moving: Offered[] = mayArrangeTopic() ? [{ label: 'Move to…', mark: signs.move(), act: () => (asking.value = { kind: 'move', id: line.id }) }] : [];
  if (!mayMakeTopic()) return [...moving, ...shown, ...newTabLines(tab)];
  const trash = async () => {
    const gone = await attempt(() => api.removeRecord(line.id));
    if (gone === undefined) return;
    // Into the Trash, with Undo, which gives it back where it was.
    saidDeleted(gone as { trash?: string; kept?: number | null }, line.title);
    await readTopics();
  };
  return [
    { label: 'New page', mark: signs.plus(), act: () => void makePage(line) },
    { label: 'New discussion', mark: signs.chat(), act: () => void makePage(line, true) },
    { label: 'Rename…', mark: signs.pencil(), act: () => (asking.value = { kind: 'rename', id: line.id }) },
    { label: 'Move to…', mark: signs.move(), act: () => (asking.value = { kind: 'move', id: line.id }) },
    ...shown,
    ...newTabLines(tab),
    { label: 'Move to Trash', mark: signs.bin(), look: 'grave', apart: true, act: () => void trash() },
  ];
}

/**
 * New, at the panel's head, for whoever may make one: a wiki of the workspace the panel is of, made at once as a page
 * (New page) or with its discussion on (New discussion), chosen from a menu.
 */
export function NewWikiButton() {
  if (!mayMakeTopic()) return null;
  const choose = (event: MouseEvent) => {
    const from = event.currentTarget as HTMLElement;
    const box = from.getBoundingClientRect();
    const items = [
      { label: 'New page', mark: signs.page(), act: () => void makePage(null) },
      { label: 'New discussion', mark: signs.chat(), act: () => void makePage(null, true) },
    ];
    offer({ x: box.left, y: box.bottom + 2 }, items, { from, label: 'New' });
  };
  return (
    <button class="ghost icon brand-act pages-new" aria-label="New page or discussion" aria-haspopup="menu" title="New page or discussion" onClick={choose}>
      +
    </button>
  );
}

/**
 * A page's title written in its line as it is made: selected, saved on
 * Enter and as it is left, and let be (Untitled) by Escape.
 */
function TitleField({ line }: { line: TopicLine }) {
  const [typed, setTyped] = useState(line.title);
  const input = useRef<HTMLInputElement>(null);
  const done = useRef(false);
  useEffect(() => {
    const at = requestAnimationFrame(() => {
      input.current?.focus();
      input.current?.select();
      input.current?.scrollIntoView({ block: 'nearest' });
    });
    return () => cancelAnimationFrame(at);
  }, []);
  const finish = async (save: boolean) => {
    if (done.current) return;
    done.current = true;
    writing.value = null;
    const { title, refused } = titled(typed);
    const named = save && refused === null && title !== line.title;
    if (phone.value) openTab({ kind: 'topic', id: line.id, title: named ? title : line.title });
    if (named) await attempt(() => api.setRecord(line.id, { title }));
  };
  return (
    // Its icon is beside it, for whoever writes it may change the page (`TreeIcon`), or in the fold's square.
    <span class="nav-item wiki-writing">
      <input
        ref={input}
        class="wiki-title-field"
        aria-label="Page title"
        value={typed}
        onInput={(event) => setTyped(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            void finish(true);
          } else if (event.key === 'Escape') {
            // Escape is the field's: it lets the page be, called what it was made, and puts nothing else away.
            event.preventDefault();
            event.stopPropagation();
            void finish(false);
          }
        }}
        onFocusOut={() => void finish(true)}
      />
    </span>
  );
}

/**
 * A project's name written in its library's line, from the line's Rename…: selected, saved as the project's name on
 * Enter and as it is left (`PATCH /projects/<id>`, as `mw project rename` does: its id and folder stay), and let be by
 * Escape. A name refused (empty, too long, another project's) is said in a sentence; on Enter the field stays to be
 * written again, and as it is left the name stays as it was.
 */
function ProjectNameField({ project }: { project: Project }) {
  const [typed, setTyped] = useState(project.name);
  const input = useRef<HTMLInputElement>(null);
  const done = useRef(false);
  useEffect(() => {
    const at = requestAnimationFrame(() => {
      input.current?.focus();
      input.current?.select();
      input.current?.scrollIntoView({ block: 'nearest' });
    });
    return () => cancelAnimationFrame(at);
  }, []);
  const finish = async (save: boolean, leaving: boolean) => {
    if (done.current) return;
    const named = projectNamed(typed, project.id, projects.peek());
    if (save && 'wrong' in named && typed.trim() !== project.name) {
      toast(named.wrong, true);
      if (!leaving) return;
    }
    done.current = true;
    naming.value = null;
    if (!save || !('name' in named) || named.name === project.name) return;
    const answer = await attempt(() => call<Project>('PATCH', `/projects/${encodeURIComponent(project.id)}`, { name: named.name }));
    if (answer) projects.value = projects.value.map((one) => (one.id === answer.id ? { ...one, name: answer.name } : one));
  };
  return (
    <span class="nav-item wiki-writing">
      <span class="glyph">
        <ProjectIcon />
      </span>
      <input
        ref={input}
        class="wiki-title-field"
        aria-label="Project name"
        value={typed}
        onInput={(event) => setTyped(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            void finish(true, false);
          } else if (event.key === 'Escape') {
            event.preventDefault();
            event.stopPropagation();
            void finish(false, false);
          }
        }}
        onFocusOut={() => void finish(true, true)}
      />
    </span>
  );
}

/** A project's mark, in the square a page's icon is drawn in. */
const ProjectIcon = () => (
  <span class="page-icon plain" style="width:14px;height:14px" aria-hidden="true">
    <MarkOf mark={PROJECT.mark} />
  </span>
);

/** A library's mark, in the square a page's icon is drawn in. */
const LibraryIcon = () => (
  <span class="page-icon plain" style="width:14px;height:14px" aria-hidden="true">
    <MarkOf mark={MARKS.library} />
  </span>
);

/** What a line's fold is, as its button says it. */
interface Folding {
  'aria-label': string;
  'aria-expanded': boolean;
  'aria-disabled': boolean | undefined;
  onClick: () => void;
}

/** The fold kept as `fold` of the line called `label`: one that is held open by what is typed is not turned. */
function foldingOf(label: string, fold: string, open: boolean, hold: boolean): Folding {
  return { 'aria-label': open ? `Fold ${label}` : `Unfold ${label}`, 'aria-expanded': open, 'aria-disabled': hold || undefined, onClick: () => !hold && turn(fold) };
}

/**
 * A line's row: what folds it where anything is under it, its icon and its
 * name, as its reader chose their folds. Boxes are a column of their own
 * before the icons; of chevrons, a line that folds has its icon in its
 * fold's square, which turns into the arrow where the line is pointed at,
 * as Notion's does (`pageicons.css`). `own` is an icon that is a button of
 * its own, drawn before the name; any other is part of the name.
 */
function TreeRow(props: { any: boolean; open: boolean; current: boolean; icon: ComponentChildren; own: ComponentChildren; folding: Folding; named: (glyph: ComponentChildren) => ComponentChildren; acts?: ComponentChildren }) {
  const { any, open, current, icon, own, folding, named, acts } = props;
  const glyph = own ? null : <span class="glyph">{icon}</span>;
  if (appearance.value.folds === 'chevrons') {
    if (any)
      return (
        <div class={classes('nav-row', 'inner', current && 'current')}>
          <button class="nav-twist page-fold" {...folding}>
            <span class="page-fold-mark">
              {icon}
              <Twist open={open} />
            </span>
          </button>
          {named(null)}
          {acts}
        </div>
      );
    return (
      <div class={classes('nav-row', 'nav-line', 'wiki-leaf', current && 'current')}>
        {own}
        {named(glyph)}
        {acts}
      </div>
    );
  }
  return (
    <div class={classes('nav-row', 'nav-line', 'marked', 'inner', current && 'current')}>
      {any ? (
        <button class="nav-twist" {...folding}>
          <Twist open={open} />
        </button>
      ) : (
        <span class="nav-twist" aria-hidden="true" />
      )}
      {own}
      {named(glyph)}
      {acts}
    </div>
  );
}

/**
 * A page's line, and the pages under it where it holds any: its title,
 * which opens it, faintly how it stands where it is not open (a wiki's project said
 * where it is pointed at); the menu at its end, whose New page makes one under it. A page with
 * pages folds them by its arrow, and is held open while something under it
 * is found by the panel's box. A library's line is called `called`: its
 * project's name, with the project's mark (`ofProject`), where it is the
 * project's one library, and its own name under its project's line.
 */
function PageLine({ page, found, may, apart, inProject, called, ofProject }: { page: Drawn<TopicLine>; found: Found | null; may: boolean; apart?: boolean; inProject?: boolean; called?: string; ofProject?: boolean }) {
  const { line } = page;
  if (!shows(found, ofTopics.topic(line.id))) return null;
  const fold = TOPICS.page(line.id);
  const hold = holds(found, ofTopics.topic(line.id));
  const any = page.pages.length > 0;
  const open = any && (hold || turned.value.has(fold));
  const tab = tabOfPage(line);
  const current = isCurrent(tabKey(tab)) && line.kind !== 'folder';
  // A library's page is where its file is, and is no place a line is carried to or from (`shelf.ts`).
  const shelved = isShelved(line);
  // A wiki under Closed is not said to be closed again: the branch it is under says it. The project a wiki is of is
  // said where its line is pointed at, and not in the line, where it read as the title again (the owner, 2026-11-30).
  const hint = (apart ? null : statusSaid(line.status)) ?? undefined;
  const where = line.parent ? null : whereSaid(line, projects.value);
  // A library's title says its project already.
  const title = called ? line.title : line.summary || where ? `${line.summary ? `${line.title}: ${line.summary}` : line.title}${where ? ` (${where})` : ''}` : undefined;
  const label = called ?? line.title;
  const acts = (
    <RowActs>
      {(may || inPlace || ((!shelved || line.kind === 'library') && mayArrangeTopic()) || (ofProject && mayArrange())) && <More label={`${label}: more`} items={() => pageLines(line, ofProject)} />}
    </RowActs>
  );
  // For whoever may change the page its icon is a button of its own; for anybody else it is part of the name's.
  // Under a project in Resources its icon is its mark, as every line of a project's tree has one (`linemarks.ts`).
  const ownIcon = may && !inProject && line.kind !== 'library' && line.kind !== 'folder';
  // A library placed among the pages has the library's mark: its title says its project (card 1474).
  const icon = ofProject ? <ProjectIcon /> : line.kind === 'library' ? <LibraryIcon /> : <FieldIcon said={line.icon} size={14} />;
  const renaming = ofProject && line.project && naming.value === line.project ? projects.value.find((one) => one.id === line.project) : undefined;
  const named = (glyph: ComponentChildren) =>
    renaming ? (
      <ProjectNameField project={renaming} />
    ) : writing.value === line.id ? (
      <TitleField line={line} />
    ) : (
      <button class="nav-item" aria-current={current} data-names={names(tab)} title={title} onClick={() => openTab(tab)}>
        {glyph}
        <span class="truncate">{label}</span>
        {hint && <span class="nav-hint">{hint}</span>}
      </button>
    );
  const folding = foldingOf(label, fold, open, hold);
  return (
    <div
      class={classes('topic-line', 'wiki-page', line.status === 'closed' && 'closed', shelved && `shelf-${line.kind}`)}
      data-topic={line.id}
      data-place={line.kind === 'folder' ? undefined : line.id}
      data-outline={line.id}
    >
      <TreeRow any={any} open={open} current={current} icon={icon} own={ownIcon ? <TreeIcon line={line} /> : null} folding={folding} named={named} acts={acts} />
      {open && (
        <div class="tree">
          {page.pages.map((one) => (
            <PageLine key={one.line.id} page={one} found={found} may={may} inProject={inProject} />
          ))}
        </div>
      )}
    </div>
  );
}

/**
 * A project's line beside the wikis: its library's, called by
 * the project, where it has one; and where it has several a line that
 * folds them, each called by its own name under it.
 */
function ProjectLine({ of, found, may }: { of: ProjectDocuments<TopicLine>; found: Found | null; may: boolean }) {
  if (of.libraries.length === 1) return <PageLine page={of.libraries[0]!} found={found} may={may} called={of.name} ofProject />;
  if (!shows(found, ofTopics.project(of.project))) return null;
  const fold = TOPICS.project(of.project);
  const hold = holds(found, ofTopics.project(of.project));
  const open = hold || turned.value.has(fold);
  const folding = foldingOf(of.name, fold, open, hold);
  return (
    <div class="documents-project" data-documents={of.project}>
      <TreeRow
        any
        open={open}
        current={false}
        icon={<ProjectIcon />}
        own={null}
        folding={folding}
        named={(glyph) => (
          <button class="nav-item" aria-expanded={open} aria-disabled={hold || undefined} onClick={folding.onClick}>
            {glyph}
            <span class="truncate">{of.name}</span>
          </button>
        )}
      />
      {open && (
        <div class="tree">
          {of.libraries.map((one) => (
            <PageLine key={one.line.id} page={one} found={found} may={may} called={calledInProject(one.line.library ?? '')} />
          ))}
        </div>
      )}
    </div>
  );
}

/**
 * The wikis of the workspace the panel is of, directly in the panel's list
 * as the channels are in theirs, each project's documents a line beside
 * them, and the closed wikis under Closed. What is
 * typed in the panel's box (`found`) leaves out what does not say it, and
 * holds open what something found is under; nothing more is read for it.
 */
export function WikiTree({ found, text }: { found: Found | null; text: string }) {
  // Read once the panel is first shown, and followed (`topicsread.ts`).
  useEffect(wantTopics, []);
  const { tree, listed, documents, closed } = topicsListedNow();
  const may = mayMakeTopic();
  // Carried by whoever may arrange pages (card 905, B1b); a library's document only by whoever may write it, since
  // moving one moves its file.
  const carried = useTreeCarry(
    mayArrangeTopic()
      ? {
          land: async (node, to, by) => {
            const came = await movePage(node, to.into ?? null, to.before ?? null);
            if (came && by === 'keys' && to.into) unfolded(TOPICS.page(to.into));
            return came;
          },
          allows: (node, to) => {
            const placed = libraryLands(topics.value, node, to.into ?? null, to.before ?? null);
            if (placed !== null) return placed;
            const shelf = documentLands(topics.value, node, to.into ?? null);
            if (shelf !== null) return may && shelf;
            const before = to.before ?? null;
            return !shelvedAmong([node, to.into]) && landsBefore(topics.value, before) && !('refused' in landing(tree, node, to.into ?? null, before));
          },
        }
      : null,
  );
  return (
    <div class="wikis" {...carried}>
      {listed.map((one) => (
        <PageLine key={one.line.id} page={one} found={found} may={may} />
      ))}
      {documents.map((one) => (
        <ProjectLine key={one.project} of={one} found={found} may={may} />
      ))}
      {!found && !topicsRead.value && <span class="nav-who faint">Reading the pages</span>}
      {!found &&
        topicsRead.value &&
        listed.length === 0 &&
        closed.length === 0 &&
        (may ? (
          <button class="nav-item topics-first" onClick={() => void makePage(null)}>
            <span class="glyph">+</span>
            <span>Start the first page</span>
          </button>
        ) : (
          <span class="nav-who faint">No wikis here yet</span>
        ))}
      {closed.length > 0 && shows(found, ofTopics.closed) && (
        <Fold at={TOPICS.closed} label="Closed" hint={String(closed.length)} held={holds(found, ofTopics.closed)} title={`The wikis of this workspace that are closed: ${closed.length}`}>
          {closed.map((one) => (
            <PageLine key={one.line.id} page={one} found={found} may={may} apart />
          ))}
        </Fold>
      )}
      {found && found.shown.size === 0 && <NothingFound text={text} />}
    </div>
  );
}

/**
 * A project's library as pages, where its line in the project's tree is unfolded: the pages under the library's own,
 * drawn as the Pages panel draws them (`shelf.ts`), read as the pages are and followed.
 */
export function LibraryPages({ project, library }: { project: string; library: string }) {
  useEffect(wantTopics, []);
  const id = libraryPageOf(topics.value, project, library);
  if (!topicsRead.value) return <span class="nav-who faint">Reading the pages</span>;
  if (!id) return null;
  // Under the library's own page, wherever it is placed among the pages (card 1474).
  const pages = pagesUnder(topics.value, id);
  const may = mayMakeTopic();
  return (
    <div class="wikis library-pages" data-library={id}>
      {pages.map((one) => (
        <PageLine key={one.line.id} page={one} found={null} may={may} inProject />
      ))}
    </div>
  );
}

/**
 * The pages under a page linked into a project, where its line there is unfolded (`outlinelinks.tsx`): drawn as the
 * Pages panel draws them, each opening as it does there, only those its reader may read.
 */
export function LinkedPages({ page }: { page: string }) {
  useEffect(wantTopics, []);
  const may = mayMakeTopic();
  return (
    <div class="wikis linked-pages" data-linked-pages={page}>
      {linkedPages(page).map((one) => (
        <PageLine key={one.line.id} page={one} found={null} may={may} inProject />
      ))}
    </div>
  );
}

/** What is asked of a page, while something is: drawn once, by the Topics panel. */
export function WikiAsked() {
  const now = asking.value;
  if (!now) return null;
  const close = () => (asking.value = null);
  const line = topics.value.find((one) => one.id === now.id);
  if (!line) return null;
  if (now.kind === 'move') return <WikiMoved key={`move-${line.id}`} page={line} onClose={close} />;
  if (now.kind === 'new')
    return (
      <Named
        key={`new-${line.id}`}
        title={`New page in ${line.title}`}
        label="Title"
        typed=""
        says="A document of the library, its file named by its title in the folder this page holds its pages in."
        check={(typed) => titled(typed).refused}
        same={() => false}
        save={(typed) => makeShelved(line.id, titled(typed).title, now.discussion === true)}
        onClose={close}
      />
    );
  return (
    <Named
      key={`rename-${line.id}`}
      title={`Rename ${line.title}`}
      label="Title"
      typed={line.title}
      says="What everybody reads it as. Its replies and the pages under it stay as they are."
      check={(typed) => titled(typed).refused}
      same={(typed) => titled(typed).title === line.title}
      save={async (typed) => {
        await api.setRecord(line.id, { title: titled(typed).title });
        await readTopics();
      }}
      onClose={close}
    />
  );
}
