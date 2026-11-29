// Files brought into a project's library from somewhere else, pasted or
// dropped, and how they are found and shown again. Nothing of the page is
// in it, so that its tests can read it; `views/bringing.tsx` sends and
// says, `views/gallery.tsx` and `views/shownfile.tsx` show.
//
// **Where a document's files go.** A picture or a file pasted or dropped
// into a document is kept beside it, in a folder named as the document is
// without its ending: what `guides/install.md` is given goes in
// `guides/install/`, as a page keeps what is put on it (`besideOf`). The
// document names it from there, as Markdown names a file beside it:
// `![](install/map.png)` for a picture, `[notes.pdf](install/notes.pdf)`
// for anything else (`writtenAs`), so that the served pages, the pages
// written out and any other program that reads Markdown find it too. A
// file dropped on a folder goes in that folder. The daemon names it
// (`POST /api/projects/{id}/files`, `kernel::brought`): the name it came
// with made safe, and numbered where that is taken.
//
// Being in the library's folder, what is brought is read by whoever reads
// the library and nobody else: a library kept private keeps its files so.

/** How a file is shown by what its name says: drawn, played, opened in the browser's own viewer, turned about in three dimensions, read, or by its name to be saved. */
export type Shown = 'picture' | 'video' | 'sound' | 'pdf' | 'model' | 'text' | 'file';

/** A file brought in, as the daemon hands it back. */
export interface Brought {
  /** From the top of the project. */
  path: string;
  name: string;
  size: number;
  media: string;
  /** How the daemon says a page shows it: an SVG that holds script is only a file. */
  shown: 'picture' | 'video' | 'sound' | 'pdf' | 'file';
}

const ending = (path: string) => {
  const name = path.split('/').pop() ?? path;
  return name.includes('.') ? name.slice(name.lastIndexOf('.') + 1).toLowerCase() : '';
};

const PICTURE_ENDINGS = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'svg', 'bmp', 'ico'];
const VIDEO_ENDINGS = ['mp4', 'm4v', 'webm', 'ogv'];
const SOUND_ENDINGS = ['mp3', 'm4a', 'ogg', 'oga', 'opus', 'wav', 'flac'];
/** A 3D model: glTF (binary, or as JSON with its files beside it), Wavefront OBJ and STL (`models.ts`). */
const MODEL_ENDINGS = ['glb', 'gltf', 'obj', 'stl'];
const TEXT_ENDINGS = ['md', 'markdown', 'txt', 'log', 'csv', 'tsv', 'json', 'toml', 'yaml', 'yml'];
/** What is never text, and is not opened as text to find so. */
const KEPT_ENDINGS = ['zip', 'gz', 'tgz', 'tar', '7z', 'rar', 'psd', 'kra', 'xcf', 'tif', 'tiff', 'heic', 'raw', 'cr2', 'nef', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'odt', 'ods', 'epub', 'mov', 'avi', 'mkv', 'exe', 'dmg', 'iso', 'ttf', 'otf', 'woff', 'woff2', 'blend', 'aif', 'aiff'];

/** How a file is shown, by the end of its name; `null` where that does not say (it may be text, and is opened to find out). */
export function shownOf(path: string): Shown | null {
  const end = ending(path);
  if (PICTURE_ENDINGS.includes(end)) return 'picture';
  if (VIDEO_ENDINGS.includes(end)) return 'video';
  if (SOUND_ENDINGS.includes(end)) return 'sound';
  if (end === 'pdf') return 'pdf';
  if (MODEL_ENDINGS.includes(end)) return 'model';
  if (TEXT_ENDINGS.includes(end)) return 'text';
  if (KEPT_ENDINGS.includes(end)) return 'file';
  return null;
}

/** Whether a file is a picture the page draws. */
export const isPictureFile = (path: string) => shownOf(path) === 'picture';

/** Whether a file is a 3D model the page draws. */
export const isModelFile = (path: string) => shownOf(path) === 'model';

/** Whether a file is in a gallery: a picture, or a model (a tile with its name, never a thumbnail drawn). */
export const isGalleryFile = (path: string) => isPictureFile(path) || isModelFile(path);

/** The folder a path is in, from the top of the project: nothing for one at the top. */
export function folderOfPath(path: string): string {
  return path.includes('/') ? path.slice(0, path.lastIndexOf('/')) : '';
}

/** The folder a document's files go in: beside it, named as it is without its ending. */
export function besideOf(document: string): string {
  return document.replace(/\.(md|markdown)$/i, '');
}

/** A part of an address as Markdown takes it: what would end it, or be read as something else, written as `%xx`. */
const part = (text: string) => text.replace(/[%\s()<>[\]#?"\\]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase().padStart(2, '0')}`);

/** The address in `document` of `file`, both from the top of the project: from the document's own folder. */
export function addressFrom(document: string, file: string): string {
  const from = folderOfPath(document).split('/').filter(Boolean);
  const to = file.split('/');
  let same = 0;
  while (same < from.length && same < to.length - 1 && from[same] === to[same]) same += 1;
  return [...from.slice(same).map(() => '..'), ...to.slice(same)].map((one) => (one === '..' ? one : part(one))).join('/');
}

/**
 * The file of the project an address in `document` leads to, from the top
 * of the project; `null` for one that is somewhere else (`https:`,
 * `attachment:`, from the top of an address, only a part of the page) or
 * would lead out of the project.
 */
export function fileFrom(document: string, address: string): string | null {
  const said = address.trim().replace(/^<(.*)>$/, '$1');
  if (said === '' || said.startsWith('/') || said.startsWith('#') || /^[a-z][a-z0-9+.-]*:/i.test(said)) return null;
  const path = said.split(/[?#]/)[0]!;
  let parts: string[];
  try {
    parts = path.split('/').map(decodeURIComponent);
  } catch {
    return null;
  }
  const at = folderOfPath(document).split('/').filter(Boolean);
  for (const one of parts) {
    if (one === '' || one === '.') continue;
    if (one === '..') {
      if (at.length === 0) return null;
      at.pop();
    } else at.push(one);
  }
  return at.length > 0 ? at.join('/') : null;
}

/** What a file brought into `document` is written as there: a picture drawn, anything else a link by its name. */
export function writtenAs(brought: Pick<Brought, 'path' | 'name' | 'shown'>, document: string): string {
  const to = addressFrom(document, brought.path);
  if (brought.shown === 'picture') return `![](${to})`;
  return `[${brought.name.replace(/[\\[\]]/g, '\\$&')}](${to})`;
}

/**
 * Text with lines put in where the caret is (`at`), each on a line of its
 * own: the line the caret is in is ended before them where it has words,
 * and they are ended after. Where the caret is then, after them.
 */
export function withLines(text: string, at: number, lines: string[]): { text: string; caret: number } {
  const where = Math.max(0, Math.min(at, text.length));
  const before = text.slice(0, where);
  const after = text.slice(where);
  const put = `${before === '' || before.endsWith('\n') ? '' : '\n'}${lines.join('\n')}\n`;
  const rest = after.startsWith('\n') ? after.slice(1) : after;
  return { text: before + put + rest, caret: before.length + put.length };
}

/** A file of a project as its tree lists it. */
export interface Listed {
  path: string;
  dir: boolean;
  size: number;
}

/** Names in the order a person reads them: `2` before `10`, small and large letters alike. */
const byName = (a: string, b: string) => a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' });

/** The files directly in `folder` (from the top of the project) that are not folders, by name. */
export function filesIn<E extends Listed>(entries: E[], folder: string): E[] {
  return entries.filter((entry) => !entry.dir && folderOfPath(entry.path) === folder).sort((a, b) => byName(a.path, b.path));
}

/** The pictures directly in `folder`, by name. */
export function picturesIn<E extends Listed>(entries: E[], folder: string): E[] {
  return filesIn(entries, folder).filter((entry) => isPictureFile(entry.path));
}

/** What a gallery of `folder` shows, by name: its pictures and its models. */
export function galleryIn<E extends Listed>(entries: E[], folder: string): E[] {
  return filesIn(entries, folder).filter((entry) => isGalleryFile(entry.path));
}

/** The one before (`-1`) or after (`1`) `path` in `list`, going round; `null` where there is no other. */
export function stepped(list: string[], path: string, by: 1 | -1): string | null {
  const at = list.indexOf(path);
  if (list.length < 2 || at < 0) return list.length > 0 && at < 0 ? list[0]! : null;
  return list[(at + by + list.length) % list.length]!;
}

/** The files the pictures of a document lead to, from the top of the project, in the order they are written, each once. */
export function picturesUsed(markdown: string, document: string): string[] {
  const found: string[] = [];
  for (const one of markdown.matchAll(/!\[(?:\\.|[^\]\\\n])*\]\(\s*(<[^>\n]*>|[^)\s]+)(?:\s+"[^"\n]*")?\s*\)/g)) {
    const file = fileFrom(document, one[1]!);
    if (file && isPictureFile(file) && !found.includes(file)) found.push(file);
  }
  return found;
}

/** What is said of a file before it is sent, where it would be refused: nothing in it, or more than the daemon takes. */
export function refusedBefore(file: { name: string; size: number }, most: number): string | null {
  const name = file.name || 'That file';
  if (file.size === 0) return `There is nothing in ${name} to put in.`;
  if (file.size > most) return `${name} is too large to put in: it is ${megabytes(file.size)}, and the most a file can be here is ${megabytes(most)}.`;
  return null;
}

const megabytes = (bytes: number) => `${Math.ceil((bytes / (1024 * 1024)) * 10) / 10} MB`;

/** How far a file being sent has come, in words: `3.2 of 12 MB`. */
export function progressSaid(sent: number, total: number): string {
  const mb = (bytes: number) => (bytes / (1024 * 1024)).toFixed(bytes >= 10 * 1024 * 1024 ? 0 : 1);
  if (total < 1024 * 1024) return `${Math.round((sent / Math.max(total, 1)) * 100)}%`;
  return `${mb(sent)} of ${mb(total)} MB`;
}

/** Whether a drag carries files from outside the page, which is what a folder takes. */
export const carriesFiles = (types: readonly string[] | undefined | null) => Boolean(types?.includes('Files'));

/** How large a picture is drawn: fitted to where it is, or at so many times its own size. */
export type Zoom = 'fit' | number;

const ZOOMS = [0.1, 0.25, 0.5, 0.75, 1, 1.5, 2, 3, 4, 6, 8];

/** The next size up (`1`) or down (`-1`) from `now`, where the fitted picture is drawn at `fitted` times its own. */
export function zoomed(now: Zoom, by: 1 | -1, fitted: number): number {
  const at = now === 'fit' ? fitted : now;
  if (by > 0) return ZOOMS.find((one) => one > at + 1e-6) ?? ZOOMS.at(-1)!;
  return [...ZOOMS].reverse().find((one) => one < at - 1e-6) ?? ZOOMS[0]!;
}
