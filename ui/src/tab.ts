// What can be shown in a tab, and the key each is known by.
//
// Holds nothing of the page, so that what is worked out from tabs (which
// were lately opened, which are pinned) can be tested without one.

import { isSlug } from './contents.ts';
import { pageNumberOf, pageWords } from './pageaddress.ts';
import { isSettingsSection } from './settingsparts.ts';

export type Tab =
  /**
   * The start page. `n` is said of a new tab (`blanktab.ts`): a start page of its own, known as `home:<n>`, which what is
   * opened from it takes the place of, as a browser's new tab is. The start page there always was has none.
   */
  | { kind: 'home'; n?: number }
  | { kind: 'channel'; id: string }
  | { kind: 'file'; project: string; path: string }
  /**
   * A page of a project's files run as the page it is: an `.html` file, with what it uses from anywhere in the project,
   * served through a way in and held apart from the client (`views/livepage.tsx`). Its file is the `file` of the same path.
   */
  | { kind: 'livepage'; project: string; path: string }
  | { kind: 'board'; project: string }
  /** A library of a project: the collection called `name`, whose records are documents. */
  | { kind: 'library'; project: string; name: string }
  /** The mockups of a project: the collection called `name`, whose records are folders that each hold a page. */
  | { kind: 'mockups'; project: string; name: string }
  /** Any other table of a project: the collection called `name`, as its rows. */
  | { kind: 'table'; project: string; name: string }
  /** A table's Analytics (`views/analytics.tsx`): everything that happened to its records, who looked at it, and who did what. A board's is of its table `board`. */
  | ({ kind: 'analytics'; project: string; name: string } & ShownFrom)
  /** A project's own page. */
  | { kind: 'project'; id: string }
  | ({ kind: 'instance'; id: string } & ShownFrom)
  /** One run of any blueprint, as a pipeline run: its stages, each step's status, time and whole output. By the run's id. */
  | ({ kind: 'run'; id: string } & ShownFrom)
  | ({ kind: 'activity' } & ShownFrom)
  | ({ kind: 'metrics' } & ShownFrom)
  /** Every route of the factory's own HTTP API, by area, each tried from there (`views/apipage.tsx`): the factory's page, under Resources. */
  | { kind: 'api' }
  /**
   * Everybody in the factory, a tab each for the people, the agents and the bots: the factory's page, under Resources. `at`
   * is the tab it shows (`membersshown.ts`: `people`, `agents`, `bots`), said where it was opened at the agents (a tab kept
   * from when they were a page of their own) or by an address of the bots, and no part of what the tab is known by.
   */
  | { kind: 'members'; at?: string }
  | { kind: 'extension'; name: string }
  /**
   * A resource type the factory keeps (card 865, G4, `views/typepage.tsx`): what it declares, what keeps it, and Use in a
   * project. Its address is the resource's (`/resource/type:<name>`, `resourced.ts`).
   */
  | { kind: 'type'; name: string }
  /** A project's files. Kept under the word open tabs were first kept by, which a browser may still hold. */
  | { kind: 'repo'; project: string }
  /**
   * A project's repository, where its folder is a git repository of its own: what git says of it, and what installed
   * packages show of it, a tab each. `at` is the tab that shows (`gittabs.ts` says how one is known: `pulls`), said
   * to whoever asks for the page's address and no part of what the tab is known by; the page keeps which shows.
   */
  | { kind: 'git'; project: string; at?: string }
  /** A project's environments (`dev`, `staging`, `prod`), each with its variables and secrets. */
  | { kind: 'environments'; project: string }
  /** A project's Insights: a short guide to tables its own scripts fill, and adding one (card 864, `views/insights.tsx`). */
  | { kind: 'insights'; project: string }
  /**
   * A project's pipelines (its own blueprints under `pipelines/`, and those that fill a table), each with its latest runs
   * and Run, and what else runs there. `at` is the pipeline it is opened at, brought into view and marked
   * (`pipelinesheld.ts`), said after the `#` of its address and no part of what the tab is known by. Shown in a table's
   * place from the table's Fed by (card 805).
   */
  | ({ kind: 'pipelines'; project: string; at?: string } & ShownFrom)
  /** A project's design library: its tokens and its components, each drawn in every variant in light and dark (`designlib.ts`). */
  | { kind: 'design'; project: string }
  /** The blueprints a project runs, each with its version, what it is written in, its settings and its runs. */
  | { kind: 'blueprints'; project: string }
  /** Settings, at the section the address says after `/settings/` (`settingsshown.ts`): no part of what the tab is known by. */
  | { kind: 'settings'; at?: string }
  /**
   * What was deleted, kept to be given back: the factory's page, under Resources. Opened from Settings it says so
   * (`came`), its head a breadcrumb back (card 1059); its address is the same, and a page opened anew is the plain one.
   */
  | { kind: 'trash'; came?: 'settings' }
  /** The factory's secrets: the owner's page, reached from Settings. */
  | { kind: 'secrets' }
  | { kind: 'profile' }
  /** The notes of each release, which came with the program: opened from Help, at the panel's foot. */
  | { kind: 'releases' }
  /**
   * What the program is for, its guides and what is technical of it, opened
   * from its mark on the rail. One page, whatever it
   * is opened at: `at` is the tab it shows (`about.ts`: `docs`,
   * `docs/<guide>`, `technical`), said in its address after the `#`, and no
   * part of what the tab is known by.
   */
  | { kind: 'about'; at?: string }
  /**
   * One line of the inbox of whoever is signed in, as a page of its own:
   * what a blueprint told them, who told it and when, its words whole and
   * what it is about. By the line's id, which only its owner may read.
   * It has an address and is no thing kept to hand (`lately.ts`): it is
   * a message, and no thing of the factory's work.
   */
  | { kind: 'inbox'; id: string }
  /**
   * The workspace's things and what links them, drawn as a graph in 2D or 3D (`views/graph.tsx`): of the workspace the
   * side panel is of, opened from the Topics panel's head and from the palette (`graph.open`).
   */
  | { kind: 'graph' }
  /**
   * A forum's topic, a page of a wiki, by its id
   * (`@-topics-3`), which says nothing: `title` is what it was called as
   * it was opened, said in its address with its number
   * (`/page/<title's words>-3`), and `wiki` what its wiki was called, said
   * only by an address of before, until it is found; no part of what the
   * tab is known by.
   */
  | { kind: 'topic'; id: string; title?: string; wiki?: string }
  /**
   * A file of this machine outside every project, by where it is, whole (`/home/…/run.log`): read from the folders the
   * factory was told whose files are read, its last part first, searched and followed as it grows
   * (`views/machinefile.tsx`). Its address is said as one before addresses were paths (`/#/machine/<path>`), so that no
   * word is kept from projects for it.
   */
  | { kind: 'machine'; path: string }
  /**
   * A form to be filled in (card 926, F7), by its project, table and id: at `/form/<project>/<table>/<id>`, under no
   * table, since whoever sends it may read no table of that name (`views/formpage.tsx`).
   */
  | { kind: 'form'; project: string; table: string; form: string }
  /**
   * A pin of the newest row of a table by one of its dates (card 1017): no page of its own, but whichever row of `name`
   * says the latest in `by` as it is read now, drawn by that row's title and opened as that row opens (`newestread.ts`).
   * Kept to hand as `/newest/<project>/<table>/<field>`, and moves to a later row as one is added, with nothing kept again.
   */
  | { kind: 'newest'; project: string; name: string; by: string }
  /**
   * A row of a table as a page of its own (card 1114): its properties at the top and its page under them, as Notion
   * opens a database's row as a full page (`views/rowpage.tsx`). At `/<project>/<table>/<id>`; `title` is what it was
   * called as it was opened.
   */
  | { kind: 'row'; project: string; name: string; id: string; title?: string };

/**
 * What a thing shown in a table's place says it was opened from (card 799): the table, or what was itself shown in its
 * place (a blueprint, from whose page one of its runs was opened). It is shown with a way back along them
 * (`views/sametab.tsx`), and it is part of what the tab is known by, so that the same thing opened in a tab of its own is
 * another tab, and the table it took the place of is kept by its own key as it was left.
 */
export interface ShownFrom {
  from?: Tab;
}

/** How a tab is known, and what is kept for it by: what it shows, and after ` ‹ ` what it was shown in the place of. */
export function tabKey(tab: Tab): string {
  const from = 'from' in tab ? tab.from : undefined;
  return from ? `${keyOf(tab)} \u2039 ${tabKey(from)}` : keyOf(tab);
}

/** The kinds of thing shown in a table's place, from one of its lines (card 799): its blueprint and its runs, its Analytics, Activity and Measurements, and the Pipelines page of a pipeline that fills it. */
export const WITHIN = ['instance', 'run', 'analytics', 'activity', 'metrics', 'pipelines'] as const;

/** One of the kinds shown in a table's place. */
export type Placed = Extract<Tab, { kind: (typeof WITHIN)[number] }>;

/** Whether a thing is of a kind shown in a table's place. */
export const isPlaced = (tab: Tab): tab is Placed => (WITHIN as readonly string[]).includes(tab.kind);

/** What a thing was shown in the place of: nothing where it was opened as itself. */
export const fromOf = (tab: Tab): Tab | undefined => ('from' in tab ? tab.from : undefined);

/** A thing shown in the place of `from`: one of a kind that is never shown so is itself. */
export const placed = (tab: Tab, from: Tab): Tab => (isPlaced(tab) ? { ...tab, from } : tab);

/** A thing as itself, as it is opened in a tab of its own: without what it was shown in the place of. */
export function bare(tab: Tab): Tab {
  if (!('from' in tab)) return tab;
  const { from: _, ...rest } = tab;
  return rest as Tab;
}

/** Where a thing shown in a table's place is: the table first, then each thing shown in its place, the thing itself last. */
export function trailOf(tab: Tab): Tab[] {
  const from = fromOf(tab);
  return from ? [...trailOf(from), tab] : [tab];
}

function keyOf(tab: Tab): string {
  switch (tab.kind) {
    case 'home':
      return tab.n === undefined ? 'home' : `home:${tab.n}`;
    case 'channel':
      return `channel:${tab.id}`;
    case 'file':
      return `file:${tab.project}:${tab.path}`;
    case 'livepage':
      return `livepage:${tab.project}:${tab.path}`;
    case 'board':
      return `board:${tab.project}`;
    case 'library':
      return `library:${tab.project}:${tab.name}`;
    case 'mockups':
      return `mockups:${tab.project}:${tab.name}`;
    case 'table':
      return `table:${tab.project}:${tab.name}`;
    case 'analytics':
      return `analytics:${tab.project}:${tab.name}`;
    case 'project':
      return `project:${tab.id}`;
    case 'instance':
      return `instance:${tab.id}`;
    case 'run':
      return `run:${tab.id}`;
    case 'inbox':
      return `inbox:${tab.id}`;
    case 'topic':
      return `topic:${tab.id}`;
    case 'extension':
      return `extension:${tab.name}`;
    case 'type':
      return `type:${tab.name}`;
    case 'repo':
      return `repo:${tab.project}`;
    case 'git':
      return `git:${tab.project}`;
    case 'environments':
      return `environments:${tab.project}`;
    case 'insights':
      return `insights:${tab.project}`;
    case 'pipelines':
      return `pipelines:${tab.project}`;
    case 'design':
      return `design:${tab.project}`;
    case 'blueprints':
      return `blueprints:${tab.project}`;
    case 'machine':
      return `machine:${tab.path}`;
    case 'form':
      return `form:${tab.project}:${tab.table}:${tab.form}`;
    case 'newest':
      return `newest:${tab.project}:${tab.name}:${tab.by}`;
    case 'row':
      return `row:${tab.project}:${tab.name}:${tab.id}`;
    default:
      return tab.kind;
  }
}

/** Whether a tab's key is a new tab's (`home:<n>`): a start page that what is opened from it takes the place of. */
export const isNewTab = (key: string): boolean => key.startsWith('home:');

const part = (text: string) => text.split('/').map(encodeURIComponent).join('/');

/**
 * How a thing is kept where it is written down for the page alone (what is
 * pinned in Resources, with the account), and what an address written
 * before addresses were paths said after its `#`: `/table/shop/tickets`.
 * Nothing for what no address opens: what is always listed, a channel,
 * settings. A file's path keeps its `/`. A line of the inbox is
 * `/inbox/<line>`: it opens only for the line's owner. A run is
 * `/run/<run>`, and a project's pipelines `/pipelines/<project>`.
 */
export function keptAs(tab: Tab): string | null {
  switch (tab.kind) {
    case 'project':
    case 'instance':
    case 'run':
    case 'inbox':
      return `/${tab.kind}/${part(tab.id)}`;
    case 'pipelines':
      return `/pipelines/${part(tab.project)}`;
    case 'design':
      return `/design/${part(tab.project)}`;
    case 'blueprints':
      return `/blueprints/${part(tab.project)}`;
    case 'board':
      return `/board/${part(tab.project)}`;
    case 'repo':
      return `/files/${part(tab.project)}`;
    case 'git':
      return `/git/${part(tab.project)}`;
    case 'environments':
      return `/environments/${part(tab.project)}`;
    case 'insights':
      return `/insights/${part(tab.project)}`;
    case 'library':
    case 'mockups':
    case 'table':
      return `/${tab.kind}/${part(tab.project)}/${part(tab.name)}`;
    case 'file':
    case 'livepage':
      return `/${tab.kind}/${part(tab.project)}/${part(tab.path)}`;
    case 'topic':
      return `/topic/${encodeURIComponent(tab.id)}`;
    case 'machine':
      return `/machine/${encodeURIComponent(tab.path)}`;
    case 'newest':
      return `/newest/${[tab.project, tab.name, tab.by].map(encodeURIComponent).join('/')}`;
    case 'row':
      return `/row/${[tab.project, tab.name, tab.id].map(encodeURIComponent).join('/')}`;
    default:
      return null;
  }
}

/** The thing what is kept says (`keptAs`), as an address written before addresses were paths said it after its `#`; nothing where it names none or makes no sense. */
export function fromKept(hash: string): Tab | null {
  const [way = ''] = hash.replace(/^#/, '').split('?');
  if (!way.startsWith('/')) return null;
  let parts: string[];
  try {
    parts = way.slice(1).split('/').map(decodeURIComponent);
  } catch {
    return null;
  }
  const [kind, first, ...rest] = parts;
  // So is the Members page, which has no word of its own a project could not take (`addressOf`). Its Agent requests are
  // Activity's since card 1461: what kept them is Activity (an address of them opens it at them, `tabAt`).
  if (kind === 'members' && first === 'requests' && rest.length === 0) return { kind: 'activity' };
  if (kind === 'members') return !first ? { kind } : first === 'bots' && rest.length === 0 ? { kind, at: first } : null;
  if (!first || rest.some((one) => one === '')) return null;
  const more = rest.join('/');
  switch (kind) {
    case 'project':
    case 'instance':
    case 'run':
    case 'inbox':
      return more ? null : { kind, id: first };
    case 'pipelines':
    case 'design':
    case 'blueprints':
      return more ? null : { kind, project: first };
    case 'topic':
      return more ? null : { kind, id: first };
    case 'board':
      return more ? null : { kind, project: first };
    case 'files':
      return more ? null : { kind: 'repo', project: first };
    case 'git':
      return more ? null : { kind, project: first };
    case 'environments':
    case 'insights':
      return more ? null : { kind, project: first };
    case 'library':
    case 'mockups':
    case 'table':
      return rest.length === 1 ? { kind, project: first, name: more } : null;
    case 'file':
    case 'livepage':
      return more ? { kind, project: first, path: more } : null;
    // A project's page run live, as it was kept before the word was a page's alone (card 734): read as what it is, and
    // kept again so (`keptAs`) the next time what is kept is written.
    case 'page':
      return more ? { kind: 'livepage', project: first, path: more } : null;
    case 'machine':
      return more ? null : { kind, path: first };
    case 'newest':
      return rest.length === 2 ? { kind, project: first, name: rest[0]!, by: rest[1]! } : null;
    case 'row':
      return rest.length === 2 ? { kind, project: first, name: rest[0]!, id: rest[1]! } : null;
    default:
      return null;
  }
}

// ---- addresses ----------------------------------------------------------------

/**
 * The first words of a path that are not a project's: the daemon's own
 * (its routes, `crates/api/src/routes/mod.rs`), the folders of the
 * client's files, the grammar's own beside projects, and those kept for
 * the factory's pages that have no address yet. The daemon refuses a
 * project whose id would be one (`kernel::paths::RESERVED`, which a test
 * holds this list to word for word), so that a path is the daemon's, the
 * client's or a thing's, and never two of them.
 */
export const RESERVED = {
  /** What the daemon answers itself: what is asked of it, a library's pages, mockups, a project's pages, what is said from outside. */
  daemon: ['api', 'library', 'mockups', 'pages', 'in'],
  /** The folders the client's own files are served from (`ui/build.mjs`). */
  client: ['assets', 'lib'],
  /** The grammar's own, for what is no project's (`addressOf`). */
  grammar: ['run', 'instance', 'inbox', 'reference', 'topic', 'page', 'resource', 'form'],
  /**
   * The factory's own pages (`settings`, `activity`, ...), a channel (`channels/<id>`) and a package's page (`packages/<name>`),
   * one taken out (`fleet`), and the agents' (`agents`), which opens the Members page at its Agents tab: kept so that no project
   * takes their word first.
   */
  pages: ['settings', 'activity', 'measurements', 'agents', 'fleet', 'trash', 'secrets', 'releases', 'about', 'profile', 'packages', 'channels', 'routes', 'graph', 'system'],
} as const;

const RESERVED_WORDS: ReadonlySet<string> = new Set(Object.values(RESERVED).flat());

/** Whether a path's first word is not a project's: a project made before the word was kept has its addresses written the old way. */
export function isReserved(word: string): boolean {
  return RESERVED_WORDS.has(word);
}

/** Whether a path is the daemon's own or one of the client's files, and so no thing the client opens. */
export function isServedApart(path: string): boolean {
  const first = path.replace(/^\/+/, '').split('/')[0] ?? '';
  return (RESERVED.daemon as readonly string[]).includes(first) || (RESERVED.client as readonly string[]).includes(first);
}

/** The words after a project that are no table's: what a project has besides its tables. */
const UNDER_A_PROJECT = ['board', 'repo', 'run', 'git', 'environments', 'insights', 'pipelines', 'design', 'blueprints', 'tables', 'analytics'] as const;

/** What the client knows of a project's tables, to say which a name is and where a library's documents are; nothing for a project whose tables it has not read. */
export type Known = (project: string) => readonly { name: string; store: string; at?: string | null }[] | undefined;
const NOTHING_KNOWN: Known = () => undefined;

/**
 * How a thing is shown, after the `#`: a view of a table by its name
 * (`#newest`); a line of a file or a blueprint (`#L12`); a document's
 * comments (`#comments`); a card of a board, at a comment of it where
 * one is said (`#shop-17`, `#shop-17/c-482`); a row of any other table
 * in its form, by its id (`#shop-test-runs-4`); a topic's drawer at its
 * comments, at a reply of it where one is said (`#comments`,
 * `#comments/r-42`, read from `#talk` as they were called before), at its
 * history, at a revision of it where one is said (`#history`, `#history/3`),
 * or at its details (`#details`), the page alone being what shows where
 * nothing is said, and its article at one of its headings by the heading's
 * slug (`#s/how-it-began`, `contents.ts`): under `s/`, so that no heading's
 * words are ever taken for a tab.
 */
export interface Shown {
  view?: string;
  /** Of a table: the row whose form is opened over it, by its id. */
  row?: string;
  line?: number;
  comments?: boolean;
  card?: string;
  /** Of a card, the comment it is opened at; of a topic's comments, the reply, by the number it was said at; of its history, the revision, by its number. */
  at?: number;
  /**
   * Of a project's Git page, and of the page about the program: the tab it shows, by what the tab is known by
   * (`gittabs.ts`, `about.ts`); of a topic, the tab its drawer is open at (`comments`, `history`, `details`); of a
   * project's Pipelines page, the pipeline it is at, by its name.
   */
  part?: string;
  /** Of a topic's article, the heading it is read at, by its slug. */
  section?: string;
  /**
   * Of the factory's Activity and Measurements: the one project they are narrowed to (`narrowing.ts`), by its id. Said
   * after the `?`, not the `#` (`/activity?project=shop`), as what is shown and not where on it.
   */
  project?: string;
}

const libraryOf = (tables: ReturnType<Known>, name: string) => tables?.find((one) => one.name === name && one.store === 'documents');
const folderOfLibrary = (library: { name: string; at?: string | null }) => (library.at === '.' ? '' : (library.at ?? library.name));

/** The path that names a thing, by the names people know it by: nothing for what no address opens. */
function pathOf(tab: Tab, known: Known): string | null {
  const project = 'project' in tab && typeof tab.project === 'string' ? tab.project : tab.kind === 'project' ? tab.id : null;
  // A project made before its word was kept is written as addresses were then, which still opens.
  if (project !== null && isReserved(project)) {
    const kept = keptAs(tab);
    return kept === null ? null : `/#${kept}`;
  }
  const at = (more: string) => `/${part(project!)}${more}`;
  switch (tab.kind) {
    case 'project':
      return at('');
    case 'board':
    case 'repo':
    case 'git':
    case 'environments':
    case 'insights':
    case 'pipelines':
    case 'design':
    case 'blueprints':
      return at(`/${tab.kind}`);
    case 'library':
    case 'mockups':
    case 'table':
      return at(UNDER_A_PROJECT.includes(tab.name as (typeof UNDER_A_PROJECT)[number]) ? `/tables/${part(tab.name)}` : `/${part(tab.name)}`);
    case 'analytics':
      return at(`/analytics/${part(tab.name)}`);
    case 'row':
      return at(`${UNDER_A_PROJECT.includes(tab.name as (typeof UNDER_A_PROJECT)[number]) ? '/tables' : ''}/${part(tab.name)}/${part(tab.id)}`);
    case 'file': {
      // A document is named by its library and where it is in it; any other file by where it is in the project.
      for (const library of (known(tab.project) ?? []).filter((one) => one.store === 'documents')) {
        if (UNDER_A_PROJECT.includes(library.name as (typeof UNDER_A_PROJECT)[number])) continue;
        const folder = folderOfLibrary(library);
        if (folder && !tab.path.startsWith(`${folder}/`)) continue;
        const rest = folder ? tab.path.slice(folder.length + 1) : tab.path;
        if (rest.endsWith('.md')) return at(`/${part(library.name)}/${part(rest)}`);
      }
      return at(`/repo/${part(tab.path)}`);
    }
    case 'livepage':
      return at(`/run/${part(tab.path)}`);
    case 'instance':
    case 'run':
    case 'inbox':
      return `/${tab.kind}/${part(tab.id)}`;
    case 'topic': {
      // By its title's words and its number (`/page/release-notes-12`, `pageaddress.ts`), whatever wiki it is under and
      // wherever in it: the number alone says which page it is, so one renamed or moved is still found by a link to it.
      const words = pageWords(tab.id, tab.title);
      if (words !== null) return `/page/${encodeURIComponent(words)}`;
      // One not yet found among the pages read keeps the address it was opened by: by its title, its wiki's before it.
      if (tab.title === tab.id && tab.wiki) return `/page/${encodeURIComponent(tab.wiki)}/${encodeURIComponent(tab.title)}`;
      // Any other is a library's page, known by its id and never by its title, which no address reads back as it
      // (`shop-docs:guides:install`, card 1383).
      return `/page/${encodeURIComponent(tab.id)}`;
    }
    case 'channel':
      return `/channels/${part(tab.id)}`;
    case 'extension':
      return `/packages/${part(tab.name)}`;
    case 'type':
      return `/resource/type:${part(tab.name)}`;
    case 'machine':
      return `/#${keptAs(tab)}`;
    case 'form':
      return `/form/${part(tab.project)}/${part(tab.table)}/${part(tab.form)}`;
    // System at a section: `/system/secrets` (card 984; `/settings/...` until card 1116, which still opens it).
    case 'settings':
      return tab.at ? `/system/${part(tab.at)}` : '/system';
    default: {
      const page = PAGES.find(([, kind]) => kind === tab.kind);
      return page ? `/${page[0]}` : null;
    }
  }
}

/**
 * The factory's own pages, by the word an address names each by: they are
 * reached from the side panel and are no project's, and a browser keeps
 * them by these as it keeps a project's things by their paths.
 */
const PAGES = [
  // System, the page the rail's gear opens (card 1116), and its word from before, which an address may still say.
  ['system', 'settings'],
  ['settings', 'settings'],
  ['activity', 'activity'],
  ['measurements', 'metrics'],
  ['trash', 'trash'],
  ['secrets', 'secrets'],
  ['releases', 'releases'],
  ['about', 'about'],
  ['profile', 'profile'],
  ['routes', 'api'],
  ['graph', 'graph'],
] as const satisfies readonly (readonly [(typeof RESERVED.pages)[number], Tab['kind']])[];

/** What goes after the `#` for how a thing is shown, without the `#`; nothing where nothing is said. */
function shownOf(tab: Tab, shown: Shown): string {
  const way = (text: string) => encodeURIComponent(text);
  if (tab.kind === 'board' && shown.card) return `${way(shown.card)}${shown.at !== undefined ? `/c-${shown.at}` : ''}`;
  if (tab.kind === 'table' && shown.row) return way(shown.row);
  if ((tab.kind === 'board' || tab.kind === 'table' || tab.kind === 'library' || tab.kind === 'mockups') && shown.view) return way(shown.view);
  // A commit's view is said as it is written (`#commit:8f340d97…`), its colon kept.
  if (tab.kind === 'git' && shown.part) return way(shown.part).replace(/^commit%3A/, 'commit:');
  // The pipeline a project's Pipelines page is at, by its name: `#Build%20times`.
  if (tab.kind === 'pipelines' && shown.part) return way(shown.part);
  // A guide is under the docs of the page about the program, with its `/` kept: `#docs/blueprints`.
  if (tab.kind === 'about' && shown.part) return part(shown.part);
  if (tab.kind === 'topic' && shown.part === 'comments') return shown.at !== undefined ? `comments/r-${shown.at}` : 'comments';
  if (tab.kind === 'topic' && shown.part === 'history') return shown.at !== undefined ? `history/${shown.at}` : 'history';
  if (tab.kind === 'topic' && shown.part === 'details') return 'details';
  if (tab.kind === 'topic' && shown.section) return `s/${encodeURIComponent(shown.section)}`;
  if (tab.kind === 'file' && shown.line) return `L${shown.line}`;
  if (tab.kind === 'file' && shown.comments) return 'comments';
  return '';
}

/**
 * The address that opens a thing, from the top of this factory's page:
 * the path names the thing (`/shop/test-runs`) and what follows the `#`
 * how it is shown (`#newest`). Nothing for the start page, which is the
 * top of the page (`/`).
 *
 * Under a project (`/<project>`, its page): `board`, `repo` (its files),
 * `repo/<path>` (one of them), `run/<path>` (a page of them, run), `git`, `environments`, `pipelines`,
 * `blueprints`, `<table>` (a table, a
 * library or mockups by its name; `tables/<table>` for one called as one
 * of those words), and `<library>/<path>` (a document, by where it is in
 * its library); a row of a table is its table's address with the row's
 * id after the `#`. Of what is no project's: `run/<id>`, `instance/<id>`,
 * `inbox/<line>`, `page/<words>-<number>` (a page, a wiki's or one under
 * it, by its title's words and its number, which alone says which: its
 * number alone where its title has no letters; `page/<title>`,
 * `page/<wiki>/<title>` and `page/<id>` still open it), `channels/<id>`, `extensions/<name>`,
 * and the factory's own pages by their words (`settings`, `activity`,
 * `measurements`, `trash`, `secrets`, `releases`, `about`, `profile`, `routes`; Activity
 * and Measurements narrowed to a project with `?project=<id>`), with
 * the Members page at `agents` (its Agents tab), `/#/members` (its People) and
 * `/#/members/bots` (its Bots):
 * a browser keeps each by its address, so that a thing is shown again by
 * Back and Forward and opened in a tab of the browser's own. A file's
 * path and an entry keep their `/`.
 */
export function addressOf(tab: Tab, known: Known = NOTHING_KNOWN, shown: Shown = {}): string | null {
  // The agents are where the Agents page was; the people have no word of the factory's own, which a project could have
  // taken, and are said as a thing is said whose word a project took (`/#/...`).
  if (tab.kind === 'members') {
    const part = shown.part ?? tab.at;
    return part === 'agents' ? '/agents' : part === 'bots' ? '/#/members/bots' : '/#/members';
  }
  // Settings at the section it shows, as a path and not after a `#`: `/settings/secrets` (card 984).
  if (tab.kind === 'settings') return pathOf({ kind: 'settings', at: shown.part ?? tab.at }, known);
  const path = pathOf(tab, known);
  if (path === null) return null;
  if (path.startsWith('/#')) return path;
  const after = shownOf(tab, shown);
  const asked = [...fromsOf(tab, known), ...narrowedOf(tab, shown)];
  const whole = asked.length > 0 ? `${path}?${asked.join('&')}` : path;
  return after ? `${whole}#${after}` : whole;
}

/** Whether a thing is one of the factory's pages that are narrowed to a project (`Shown.project`). */
const narrows = (tab: Tab): boolean => tab.kind === 'activity' || tab.kind === 'metrics';

/** What follows the `?` for the project the factory's Activity or Measurements are narrowed to: `project=shop`. */
function narrowedOf(tab: Tab, shown: Shown): string[] {
  return narrows(tab) && shown.project ? [`project=${encodeURIComponent(shown.project)}`] : [];
}

/** The project the `?project=` of an address narrows Activity or Measurements to: nothing for anything else. */
function narrowedIn(tab: Tab, query: string): Shown {
  if (!narrows(tab)) return {};
  const pair = query.split('&').find((one) => one.startsWith('project='));
  if (!pair) return {};
  try {
    const project = decodeURIComponent(pair.slice('project='.length));
    return project ? { project } : {};
  } catch {
    return {};
  }
}

/**
 * What follows the `?` of a thing shown in a table's place: `from=` and the path of each thing it was opened from,
 * the table first (`/run/r-9?from=/shop/build-times&from=/instance/in-4`), their `/` kept. Nothing where one of them
 * has no path of its own.
 */
function fromsOf(tab: Tab, known: Known): string[] {
  const ways = trailOf(tab)
    .slice(0, -1)
    .map((one) => pathOf(one, known));
  if (ways.length === 0 || ways.some((way) => way === null || way.startsWith('/#'))) return [];
  return ways.map((way) => `from=${encodeURIComponent(way!).replace(/%2F/g, '/')}`);
}

/** What the `?from=` of an address says a thing was opened from (`fromsOf`): the tables it needs read first, or nothing where it says no place, the thing then being shown as itself. */
function fromIn(query: string, known: Known): { tab: Tab } | { reads: string } | null {
  let from: Tab | null = null;
  for (const pair of query.split('&')) {
    if (!pair.startsWith('from=')) continue;
    let way: string;
    try {
      way = decodeURIComponent(pair.slice('from='.length));
    } catch {
      return null;
    }
    const got = way.includes('?') ? null : tabAt(way, known);
    if (got && 'reads' in got) return got;
    // A table, a library or a board first, and then only what is shown in the place of one: anything else is no place.
    const fits = got && (from ? isPlaced(got.tab) : got.tab.kind === 'table' || got.tab.kind === 'library' || got.tab.kind === 'board');
    if (!fits) return null;
    from = from ? placed(got.tab, from) : got.tab;
  }
  return from && { tab: from };
}

/** What an address asks for: a thing and how it is shown, or that a project's tables have to be read first to say which thing it is. */
export type Asked = { tab: Tab; shown: Shown } | { reads: string };

/** Words as they are to be found in an expression, and not what they would say there. */
const escaped = (words: string) => words.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

function shownAt(tab: Tab, after: string): Shown {
  if (!after) return {};
  let text: string;
  try {
    text = decodeURIComponent(after);
  } catch {
    return {};
  }
  if (tab.kind === 'file') {
    const line = /^L([1-9][0-9]*)$/.exec(text);
    if (line) return { line: Number(line[1]) };
    if (text === 'comments') return { comments: true };
    return {};
  }
  if (tab.kind === 'git' || tab.kind === 'about' || tab.kind === 'pipelines') return { part: text };
  if (tab.kind === 'topic') {
    // Its comments were called its talk before, and an address of then still opens them.
    const comments = /^(?:comments|talk)(?:\/r-([0-9]+))?$/.exec(text);
    if (comments) return comments[1] ? { part: 'comments', at: Number(comments[1]) } : { part: 'comments' };
    if (text === 'details') return { part: 'details' };
    const history = /^history(?:\/([1-9][0-9]*))?$/.exec(text);
    if (history) return history[1] ? { part: 'history', at: Number(history[1]) } : { part: 'history' };
    const section = /^s\/(.+)$/.exec(text);
    if (section && isSlug(section[1]!)) return { section: section[1] };
    return {};
  }
  if (tab.kind === 'board') {
    // A card of the board is known by its id, which is the project's and a number.
    const card = new RegExp(`^(${escaped(tab.project)}-[0-9]+)(?:/c-([0-9]+))?$`).exec(text);
    if (card) return card[2] ? { card: card[1], at: Number(card[2]) } : { card: card[1] };
  }
  // A row of a table is known by its id, which is the project's, the table's and a number, as a record's is (`record_id`).
  if (tab.kind === 'table' && new RegExp(`^${escaped(tab.project)}-${escaped(tab.name)}-[0-9]+$`).test(text)) return { row: text };
  if (tab.kind === 'board' || tab.kind === 'table' || tab.kind === 'library' || tab.kind === 'mockups') return { view: text };
  return {};
}

/**
 * What an address opens: the thing its path names and how it is shown,
 * from the path, what is after its `?` and what is after its `#`
 * (`/shop/test-runs#newest`). An address written before addresses were
 * paths (`/#/table/shop/tickets`) opens what it always did. Nothing where
 * it names nothing or makes no sense.
 */
export function tabAt(address: string, known: Known = NOTHING_KNOWN): Asked | null {
  const hashAt = address.indexOf('#');
  const [path, after] = hashAt < 0 ? [address, ''] : [address.slice(0, hashAt), address.slice(hashAt + 1)];
  if (after.startsWith('/')) {
    // The Agent requests' address from when they were the Members page's: Activity, at them (card 1461).
    if (after === '/members/requests') return { tab: { kind: 'activity' }, shown: { part: 'requests' } };
    const tab = fromKept(after);
    return tab ? { tab, shown: {} } : null;
  }
  const [way = '', query = ''] = path.split('?');
  if (!way.startsWith('/')) return null;
  let parts: string[];
  try {
    parts = way.slice(1).replace(/\/$/, '').split('/').map(decodeURIComponent);
  } catch {
    return null;
  }
  if (parts.some((one) => one === '')) return null;
  // What it was shown in the place of, where it says: whose tables are read first where they have to be.
  const from = fromIn(query, known);
  if (from && 'reads' in from) return from;
  const named = (tab: Tab): Asked => ({ tab: from ? placed(tab, from.tab) : tab, shown: { ...shownAt(tab, after), ...narrowedIn(tab, query) } });
  const [first, second, ...rest] = parts;
  if (!first) return null;
  const more = rest.join('/');
  switch (first) {
    case 'run':
    case 'instance':
    case 'inbox':
      return second && !more ? named({ kind: first, id: second }) : null;
    // A page's address, and what it was before topics were called pages, which a bookmark or a link may still say.
    case 'page':
    case 'topic': {
      // By its title's words and its number (`/page/release-notes-12`), as a page is said now; by its title, or its id,
      // and its wiki's before it where it is under one, as it was said before. Which page the words are, is the page's to
      // find among the topics it read (`address.ts`, `namedIn`): by the number first where they end in one.
      if (!second || rest.length > 1) return null;
      const page = rest[0];
      if (page) return named({ kind: 'topic', id: page, title: page, wiki: second });
      return named(pageNumberOf(second) === null ? { kind: 'topic', id: second, title: second } : { kind: 'topic', id: second });
    }
    case 'channels':
      return second && !more ? named({ kind: 'channel', id: second }) : null;
    // A form to fill in, by its project, table and id (F7).
    case 'form':
      return second && rest.length === 2 && rest[0] && rest[1] ? named({ kind: 'form', project: second, table: rest[0], form: rest[1] }) : null;
    case 'packages':
      return second && !more ? named({ kind: 'extension', name: second }) : null;
    // A type's page, at its address as a resource: any other resource's address is asked of the daemon (`address.ts`).
    case 'resource':
      return second?.startsWith('type:') && second.length > 5 && !more ? named({ kind: 'type', name: second.slice(5) }) : null;
  }
  // The Agents page's word, which a bookmark or a link from before may say: the Members page at its Agents tab.
  if (first === 'agents') return second === undefined ? { tab: { kind: 'members', at: 'agents' }, shown: { part: 'agents' } } : null;
  const page = PAGES.find(([word]) => word === first);
  // System at a section by its word, which the page shows (card 984), at its address from before too (card 1116).
  if ((first === 'system' || first === 'settings') && second && rest.length === 0 && isSettingsSection(second)) return { tab: { kind: 'settings' }, shown: { part: second } };
  if (page) return second === undefined ? named({ kind: page[1] } as Tab) : null;
  if (isReserved(first)) return null;
  const project = first;
  if (second === undefined) return named({ kind: 'project', id: project });
  switch (second) {
    case 'board':
    case 'git':
    case 'environments':
    case 'insights':
    case 'pipelines':
    case 'design':
    case 'blueprints':
      return more ? null : named({ kind: second, project });
    case 'repo':
      return named(more ? { kind: 'file', project, path: more } : { kind: 'repo', project });
    case 'run':
      return more ? named({ kind: 'livepage', project, path: more }) : null;
    case 'analytics':
      return rest.length === 1 ? named({ kind: 'analytics', project, name: rest[0]! }) : null;
  }
  const tables = known(project);
  const name = second === 'tables' ? rest[0] : second;
  if (second === 'tables' ? rest.length === 1 : rest.length === 0) {
    if (!tables) return { reads: project };
    const table = tables.find((one) => one.name === name);
    if (name === 'board' && table) return named({ kind: 'board', project });
    const kind = table?.store === 'documents' ? 'library' : table?.store === 'mockups' ? 'mockups' : 'table';
    return named({ kind, project, name: name! });
  }
  // A row of a table, as a page of its own (card 1114): by its table and its id.
  const rowOf = second === 'tables' ? (rest.length === 2 ? rest : null) : rest.length === 1 ? [second, rest[0]!] : null;
  const rowTable = rowOf && tables?.find((one) => one.name === rowOf[0] && one.store !== 'documents' && one.store !== 'mockups' && one.name !== 'board');
  if (rowOf && rowTable) return named({ kind: 'row', project, name: rowOf[0]!, id: rowOf[1]! });
  if (second === 'tables') return null;
  // A document, by its library and where it is in it: where the library is not known, its folder is its name, as a library's is unless it says.
  if (!tables) return { reads: project };
  const library = libraryOf(tables, second);
  const folder = library ? folderOfLibrary(library) : second;
  return named({ kind: 'file', project, path: folder ? `${folder}/${more}` : more });
}

/**
 * What a link opens where it is an address of this very factory's page
 * (`here`, its origin) that names a thing: a told line's link to a run is
 * opened as a tab beside what is open, and not as the whole client again
 * in a tab of the browser's. Nothing for any other address, and for what
 * the daemon serves itself (a library's pages, mockups).
 */
export function thingOfLink(href: string, here: { origin: string }, known: Known = NOTHING_KNOWN): Asked | null {
  let to: URL;
  try {
    to = new URL(href);
  } catch {
    return null;
  }
  if (to.origin !== here.origin) return null;
  // A page's own address, served by the daemon, is opened as the page it is.
  const served = /^\/pages\/([^/]+)\/(.+)$/.exec(to.pathname);
  if (served && served[1] !== 'in') {
    try {
      return { tab: { kind: 'livepage', project: decodeURIComponent(served[1]!), path: served[2]!.split('/').map(decodeURIComponent).join('/') }, shown: {} };
    } catch {
      return null;
    }
  }
  if (isServedApart(to.pathname)) return null;
  const asked = tabAt(`${to.pathname}${to.search}${to.hash}`, known);
  return asked && 'tab' in asked ? { tab: asOpened(asked.tab), shown: asked.shown } : asked;
}

/** Whether a project's file is a page: one whose name ends in `.html` or `.htm`. */
export function isPage(path: string): boolean {
  return /\.html?$/i.test(path);
}

/**
 * What pressing something that names a thing opens: a project's file that is a page opens as the page it is, run
 * live, and its source is a press away there; anything else is what it names.
 */
export function asOpened(tab: Tab): Tab {
  return tab.kind === 'file' && isPage(tab.path) ? { kind: 'livepage', project: tab.project, path: tab.path } : tab;
}
