// Projects as their folders are arranged on the disk. The factory follows
// how a person arranges their files: projects whose folders were put
// together in a folder of the factory's place for projects
// (`<data>/projects/black-friday/<project>`, by `mw project move` or Move
// folder…) are listed in the side panel under a line named after that
// folder, and a folder in a folder is a line in a line, as on the disk. A
// project directly in that place, or anywhere else on the device, is
// listed at the top as it always was.
//
// Where the place is comes with the projects (`projects_folder` of `GET
// /api/projects`), in the form the factory writes its own projects' paths
// in. A folder with one project in it is still a folder, as a file
// manager and Notion show one: a person who made it meant something by
// it, and a second project moved in does not then make the first jump.
//
// And a project's place of its own, which wins over where its folder is
// (card 1476): one put under another project is a line in that project's
// line, wherever its files are, and one put in a group with a name is
// under a line called so, as a folder is. One under a project that is not
// listed (forgotten, not this workspace's, not the reader's to open) is
// at the top. A project under another stays a project of its own.
//
// Holds nothing of the page, so that its test can read it.

import type { Item } from './panelsought.ts';

/** A path written one way to be compared: forward slashes, no long-form prefix, no slash at its end. */
interface Plain {
  path: string;
  /** Whether it is a Windows path, whose names are the same in any case. */
  windows: boolean;
}

function plain(written: string): Plain {
  let path = written.replaceAll('\\', '/');
  // The long form says the same place as the plain one: `\\?\C:\a` is `C:\a`, `\\?\UNC\host\share` is `\\host\share`.
  if (/^\/\/\?\/UNC\//i.test(path)) path = `//${path.slice(8)}`;
  else if (path.startsWith('//?/')) path = path.slice(4);
  const share = path.startsWith('//');
  path = (share ? '/' : '') + path.replace(/\/+/g, '/');
  // A slash at the end says nothing, but where it is all there is of the top of a disk.
  if (path.length > 1 && path.endsWith('/') && !/^[A-Za-z]:\/$/.test(path)) path = path.replace(/\/+$/, '');
  const windows = /^[A-Za-z]:(\/|$)/.test(path) || share || written.includes('\\');
  return { path, windows };
}

const absolute = (one: Plain) => one.path.startsWith('/') || /^[A-Za-z]:\//.test(one.path);

/**
 * The folders between the factory's place for projects (`root`) and a
 * project's own folder (`path`), outermost first: none where it is
 * directly in that place, and nothing (`null`) where it is not in it at
 * all, or where the place is not known.
 */
export function foldersOf(path: string, root: string | null | undefined): string[] | null {
  if (!root) return null;
  const [at, place] = [plain(path), plain(root)];
  if (!absolute(place) || !absolute(at)) return null;
  const windows = at.windows || place.windows;
  const same = (text: string) => (windows ? text.toLowerCase() : text);
  const before = place.path.endsWith('/') ? place.path : `${place.path}/`;
  if (!same(at.path).startsWith(same(before))) return null;
  const parts = at.path.slice(before.length).split('/');
  if (parts.some((part) => part === '' || part === '.' || part === '..')) return null;
  return parts.slice(0, -1);
}

/** A project where it is listed, with the projects drawn under it, or a folder of projects with what is in it. */
export type Placed<P> = { project: P; inside: Placed<P>[] } | Folder<P>;

/** What a project says of its own place: the project it is under and the group it is in, each empty or not said where it is not. */
export interface Placing {
  id: string;
  path: string;
  under?: string;
  group?: string;
}

/** What a group of the panel's own is known by among the folders: no folder on the disk is called so, as a name from the top begins with `/`. */
export const ofGroup = (name: string): string => `/${name}`;

/**
 * The project each listed project is drawn under, by its id, where it is
 * under one that is listed and nothing goes round: a project under one
 * under it is at the top, as is one under itself.
 */
export function parentsOf(projects: Placing[]): Map<string, string> {
  const listed = new Map(projects.map((one) => [one.id, one]));
  const parents = new Map<string, string>();
  for (const project of projects) {
    const under = project.under;
    if (!under || !listed.has(under)) continue;
    // Up from it: where the way up comes back to it, it is drawn at the top.
    let above: string | undefined = under;
    let steps = 0;
    while (above && above !== project.id && steps <= projects.length) {
      const next: string | undefined = listed.get(above)?.under;
      above = next && listed.has(next) ? next : undefined;
      steps += 1;
    }
    if (above !== project.id) parents.set(project.id, under);
  }
  return parents;
}

/** A folder of the place for projects that holds some of those listed. */
export interface Folder<P> {
  /** The folders from the place for projects down to this one, joined by `/`: what its fold and what is found go by. */
  folder: string;
  /** What it is called on the disk. */
  name: string;
  /** The folders down to it as the first project in it writes them. */
  written: string;
  under: Placed<P>[];
  /** That it is a group of the panel's own with a name, and no folder on the disk (`ofGroup`). */
  group?: boolean;
}

/**
 * The projects listed, as their folders are arranged: each in the folder
 * it is in under the factory's place for projects, a folder standing
 * where the first project listed in it would have stood, and what is in
 * a folder in the order the projects were listed. Nothing else of their
 * order changes.
 */
export function placed<P extends Placing>(projects: P[], root: string | null | undefined): Placed<P>[] {
  const top: Placed<P>[] = [];
  const windows = !!root && plain(root).windows;
  const parents = parentsOf(projects);
  // What is drawn under each project, in the order they are listed, each with what is under it in turn.
  const children = new Map<string, P[]>();
  for (const project of projects) {
    const parent = parents.get(project.id);
    if (parent) children.set(parent, [...(children.get(parent) ?? []), project]);
  }
  const line = (project: P): Placed<P> => ({ project, inside: (children.get(project.id) ?? []).map(line) });
  // Folders are one by their path, in any case on Windows; each is called as the first project in it says.
  const known = new Map<string, Folder<P>>();
  const folderIn = (into: Placed<P>[], key: string, name: string, written: string, group: boolean): Folder<P> => {
    let one = known.get(key);
    if (!one) {
      one = { folder: key, name, written, under: [], ...(group ? { group: true } : {}) };
      known.set(key, one);
      into.push(one);
    }
    return one;
  };
  for (const project of projects) {
    if (parents.has(project.id)) continue;
    let into = top;
    if (project.group) {
      into = folderIn(top, ofGroup(project.group), project.group, project.group, true).under;
    } else {
      let above = '';
      for (const name of foldersOf(project.path, root) ?? []) {
        const folder = above ? `${above}/${name}` : name;
        into = folderIn(into, windows ? folder.toLowerCase() : folder, name, folder, false).under;
        above = folder;
      }
    }
    into.push(line(project));
  }
  return top;
}

/** The groups the projects listed are in, by their names, in the order they first come. */
export function groupsOf(projects: Placing[]): string[] {
  return [...new Set(projects.flatMap((one) => (one.group ? [one.group] : [])))];
}

/** The projects drawn under `project`, however far down: what it can be put under is none of these. */
export function belowOf(project: string, projects: Placing[]): Set<string> {
  const parents = parentsOf(projects);
  const below = new Set<string>();
  let grew = true;
  while (grew) {
    grew = false;
    for (const [child, parent] of parents) {
      if ((parent === project || below.has(parent)) && !below.has(child)) {
        below.add(child);
        grew = true;
      }
    }
  }
  return below;
}

/** Every folder of what was placed, outermost first: what Expand all unfolds. */
export function foldersIn<P>(laid: Placed<P>[]): string[] {
  return laid.flatMap((one) => ('folder' in one ? [one.folder, ...foldersIn(one.under)] : foldersIn(one.inside)));
}

/** What a folder of projects is known by in what the panel's box finds. */
export const ofFolder = (folder: string): string => `projects:folder:${folder}`;

/**
 * What the panel's box looks in, as the projects are drawn: a folder
 * carries its name to what is in it, so that `black-friday` finds every
 * project there and `black-friday opus` the one called so.
 */
export function placedItems<P>(laid: Placed<P>[], item: (project: P) => Item): Item[] {
  return laid.map((one) => {
    if ('folder' in one) return { id: ofFolder(one.folder), says: [one.name], carries: one.name, under: placedItems(one.under, item) };
    // A project under another is found under it, as what it has is.
    const made = item(one.project);
    const inside = placedItems(one.inside, item);
    return inside.length ? { ...made, under: [...(made.under ?? []), ...inside] } : made;
  });
}

/** Where a folder of projects is on the disk, said as the place for projects is written. */
export function whereIs(root: string, folder: string): string {
  const sep = root.includes('\\') ? '\\' : '/';
  return `${root.replace(/[\\/]+$/, '')}${sep}${folder.split('/').join(sep)}`;
}
