// What each line of the Resources panel's projects is, as the panel draws
// it: whether it folds, what is under it when it is unfolded, and the mark
// it is drawn with where it has none of its own.
//
// Every line that can hold anything folds, as every page in Notion's
// sidebar does, whether or not anything is in it now: a project, a folder
// of its outline or of the disk, each thing a project lists, a folder of
// its files. What a thing holds is read the first time it is unfolded
// where reading it asks the daemon (a table's rows, a library's
// documents, a repo's files, a project's environments, its pipelines,
// the blueprints it runs, its branches), and one that holds nothing says so
// ("Nothing inside"). A line that can never hold anything (a file, a row
// nothing names) keeps the toggle's room, so that its mark and its name
// stand where those of the lines beside it do.
//
// Holds nothing of the page, so that its test can read it.

/** What is under a line when it is unfolded. */
export type Under =
  /** What a project or a folder of its outline holds, listed already. */
  | 'things'
  /** A table's rows (a board's cards, a library's documents), read when it is unfolded. */
  | 'rows'
  /** What a project holds of a kind that is no table (its environments, its pipelines, the blueprints it runs, its branches), read when it is unfolded. */
  | 'held'
  /** A project's files, read when it is unfolded. */
  | 'files'
  /** The projects and folders a folder on the disk holds, listed already. */
  | 'projects'
  /** Nothing: a page of its own, which is all it is, and says so unfolded. */
  | 'nothing';

/**
 * The marks of the kinds of things the client draws (`kindSign` in `views/signs.tsx`), wherever a thing is named: the
 * side panel, the tabs, a workspace's tree, the lists of a page's Tools. Each is a drawing, never a letter from the
 * corners of Unicode a font may lack, which was drawn as an empty box where it did (card 1014).
 */
export type Drawn =
  | 'mark'
  | 'folder'
  | 'person'
  | 'bin'
  | 'pipeline'
  | 'bars'
  | 'page'
  | 'sheet'
  | 'board'
  | 'table'
  | 'library'
  | 'mockups'
  | 'environments'
  | 'design'
  | 'metrics'
  | 'analytics'
  | 'blueprint'
  | 'diamond'
  | 'solidDiamond'
  | 'git'
  | 'repo'
  | 'record'
  | 'activity'
  | 'api'
  | 'package'
  | 'plug'
  | 'type'
  | 'secret'
  | 'news'
  | 'form'
  | 'home'
  | 'run'
  | 'gear'
  | 'envelope'
  | 'graph'
  | 'robot'
  | 'seek'
  | 'frame'
  | 'dot'
  | 'more'
  | 'council'
  | 'picture'
  | 'sound'
  | 'keys'
  | 'slot'
  | 'enter'
  | 'choice'
  | 'link'
  | 'clock'
  | 'bell'
  | 'eye'
  | 'shield'
  | 'key'
  | 'code'
  | 'flask'
  | 'device';

/** What a line is drawn with: one of the client's drawings, or a letter every font has (a channel's `#`), or none. */
export type Mark = { sign: Drawn } | { glyph: string };

/** A line of the panel's projects as it is drawn. */
export interface Lined {
  /** Whether it has a toggle: everything that can hold anything, whether or not it holds anything now. */
  folds: boolean;
  under: Under;
  /** Whether what is under it is read from the daemon when it is first unfolded, so that Expand all leaves it as it is until it was. */
  read: boolean;
  mark: Mark;
}

/** The marks of what has no mark of its own, by what it is: each the same drawing its tab is drawn with. */
export const MARKS = {
  /** A project: the product's own mark, as the project's page is drawn with, since a project has no picture of its own. */
  project: { sign: 'mark' },
  /** A folder of a project's outline, of its files, or of the disk the projects are in. */
  folder: { sign: 'folder' },
  board: { sign: 'board' },
  table: { sign: 'table' },
  library: { sign: 'library' },
  mockups: { sign: 'mockups' },
  environments: { sign: 'environments' },
  insights: { sign: 'bars' },
  pipelines: { sign: 'pipeline' },
  design: { sign: 'design' },
  blueprints: { sign: 'blueprint' },
  git: { sign: 'git' },
  repo: { sign: 'repo' },
  /** A file of a project's folder, and a document of a library. */
  file: { sign: 'page' },
  /** A row of a table, a card of a board. */
  row: { sign: 'record' },
  /** The line after a thing's first rows, which opens the rest. */
  more: { sign: 'more' },
} as const satisfies Record<string, Mark>;

const folding = (under: Under, mark: Mark, read = false): Lined => ({ folds: true, under, read, mark });

/** A project's own line: it folds what it lists, and says it holds nothing where it lists nothing yet. */
export const PROJECT: Lined = folding('things', MARKS.project);
/** A folder of a project's outline. */
export const OUTLINE_FOLDER: Lined = folding('things', MARKS.folder);
/** A folder on the disk the projects are in (`foldered.ts`). */
export const PROJECTS_FOLDER: Lined = folding('projects', MARKS.folder);
/** A folder of a project's files, read with them. */
export const FILES_FOLDER: Lined = folding('files', MARKS.folder);
/** A file of a project's folder: nothing can be in it, and it keeps the toggle's room. */
export const FILE: Lined = { folds: false, under: 'nothing', read: false, mark: MARKS.file };

/** The kind of thing a project lists, by its key in the outline (`board`, `table:runs`, `library:docs`). */
function kindOf(thing: string): string {
  return thing.includes(':') ? thing.slice(0, thing.indexOf(':')) : thing;
}

/**
 * What one thing a project lists is, by its outline key: a board, a table,
 * a library and mockups fold their rows, read when unfolded; the Repo its
 * files; Environments the project's environments, Pipelines its
 * pipelines, Blueprints what it runs and Git its branches, each read when
 * unfolded. A thing of a kind this does not know is drawn as a page with
 * nothing under it, which it says unfolded.
 */
export function thingLine(thing: string): Lined {
  switch (kindOf(thing)) {
    case 'board':
      return folding('rows', MARKS.board, true);
    case 'table':
      return folding('rows', MARKS.table, true);
    case 'library':
      return folding('rows', MARKS.library, true);
    case 'mockups':
      return folding('rows', MARKS.mockups, true);
    case 'repo':
      return folding('files', MARKS.repo, true);
    case 'environments':
      return folding('held', MARKS.environments, true);
    case 'insights':
      return folding('nothing', MARKS.insights);
    case 'pipelines':
      return folding('held', MARKS.pipelines, true);
    case 'design':
      return folding('nothing', MARKS.design);
    case 'blueprints':
      return folding('held', MARKS.blueprints, true);
    case 'git':
      return folding('held', MARKS.git, true);
    case 'entry':
      return FILE;
    default:
      return folding('nothing', MARKS.file);
  }
}

/** The mark of one row of a table, by how the table keeps its rows: a document is a file, any other row a row. */
export function rowMark(store: string | undefined): Mark {
  if (store === 'documents') return MARKS.file;
  if (store === 'mockups') return MARKS.mockups;
  return MARKS.row;
}

/**
 * What a thing's fold is kept as, by its outline key: it starts folded,
 * as everything of the panel does. A project's Repo keeps the name its
 * fold always had (`project:<id>:repo`), so that one left open is open.
 */
export function thingFold(project: string, thing: string): string {
  return thing === 'repo' ? `project:${project}:repo` : `project:${project}:thing:${thing}`;
}

/**
 * The folds Expand all unfolds of a project's things: each whose rows
 * (or environments, pipelines, blueprints, branches) were read on this page and are
 * not none (`read`, by key), so that it asks the daemon for nothing and
 * draws nothing that says only that nothing is there. A page that holds
 * nothing stays folded, and so does a line hidden from the tree, which
 * is not among `things`; Collapse all folds every one. The Repo is the
 * files' (`resourcesFolds`).
 */
export function thingsUnfolded(project: string, things: string[], read: (thing: string) => number | null): string[] {
  const holds = (thing: string) => ['rows', 'held'].includes(thingLine(thing).under);
  return things.filter((thing) => thing !== 'repo' && holds(thing) && (read(thing) ?? 0) > 0).map((thing) => thingFold(project, thing));
}

/** How many rows a thing's line draws at most: the rest are reached on its page, which the last line opens. */
export const FIRST_ROWS = 25;

/** What the line after a thing's first rows says, where it has more than are drawn: it opens the thing's page, where all of them are. */
export const MORE_ROWS = 'More…';

/** The table a thing's rows are read from, by its key: the board's own, or the one it names; none for a thing that holds no rows. */
export function tableOfThing(thing: string): string | null {
  if (thing === 'board') return 'board';
  const kind = kindOf(thing);
  return kind === 'table' || kind === 'library' || kind === 'mockups' ? thing.slice(kind.length + 1) : null;
}

/** What a line unfolded with nothing in it says, in the panel's quiet words. */
export const NOTHING_INSIDE = 'Nothing inside';
