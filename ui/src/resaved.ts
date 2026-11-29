// A file shown as itself (a picture, a 3D model, a PDF, a video, a sound)
// followed as other programs save over it: someone exports a model from a
// 3D program over the one in a library's folder, or a picture from a
// drawing program, and the one open here is read and drawn again, with
// nothing reloaded. Nothing of the page is in it, so that its tests can
// read it; `views/resaved.ts` follows, and each view draws.
//
// **What is followed.** The file itself, and for a glTF the files it names
// beside it (its buffers and pictures, `model/known.ts`): a change to any
// of them is a change to what is drawn.
//
// **What the page knows of a file** is what the daemon last said of it
// (`project.file.changed`, which says how large it is and when it was
// written, or that it was removed), or else what the project's listing
// says. From that comes a key (`followed`): it is the same for as long as
// nothing it is made of changed, and is put in the file's address, so a
// browser asked for a file that changed never answers with what it kept.
//
// **A save that comes in pieces.** A program writing a large file is heard
// of as it writes, each time with how large the file is then; the last
// change is said once the writing is done. So what is read is drawn only
// where it is as large as the daemon last said (`whole`): where it is not,
// the file changed again while it was read, and the change that follows is
// what is drawn. No change follows a file the daemon is not told of (one
// outside a library's folder), whose size is known only from the listing:
// what is read of such a file is drawn as it is.

/** What the daemon said of a file the last time it changed: how large it is and when it was written, or that it is gone. */
export type Heard = { size: number | null; modified: number | null; seq: number } | 'removed';

/** What is known of a file now, from what was heard of it or its listing. */
export interface Stamp {
  /** Whether it is there; `null` where nothing is known of it yet. */
  there: boolean | null;
  /** How large it is, in bytes, where that is known. */
  size: number | null;
  /** Whether `size` was said as it changed (and so a change follows any other size), not only listed. */
  told: boolean;
  /** Different for each version of it that is known. */
  key: string;
}

/** A file as the project's listing has it. */
export interface Listed {
  path: string;
  size: number;
  modified: number;
}

/** What a `project.file.changed` says of its file, or nothing where it says nothing of one. */
export function heardOf(data: { path?: unknown; change?: unknown; size?: unknown; modified?: unknown } | null | undefined, seq: number): Heard | null {
  if (!data || typeof data.path !== 'string') return null;
  if (data.change === 'removed') return 'removed';
  return { size: typeof data.size === 'number' ? data.size : null, modified: typeof data.modified === 'number' ? data.modified : null, seq };
}

/** What is known of a file: what was last heard of it, else its listing, where the listing has been read. */
export function stampOf(heard: Heard | undefined, listed: Listed | undefined, listing: boolean): Stamp {
  if (heard === 'removed') return { there: false, size: null, told: true, key: 'gone' };
  if (heard) {
    // Said by the daemon as it is on the disk, so the same version has the same key wherever it is read.
    const key = heard.modified !== null && heard.size !== null ? `${heard.modified}.${heard.size}` : `heard.${heard.seq}`;
    return { there: true, size: heard.size, told: heard.size !== null, key };
  }
  if (listed) return { there: true, size: listed.size, told: false, key: `${listed.modified}.${listed.size}` };
  return listing ? { there: false, size: null, told: false, key: 'gone' } : { there: null, size: null, told: false, key: '' };
}

/** The files a view of `path` follows: itself, and the files beside it that it reads (a glTF's), each once. */
export function followedFiles(path: string, beside: readonly string[] = []): string[] {
  return [path, ...beside.filter((file, at) => file !== path && beside.indexOf(file) === at)];
}

/**
 * What is known of each of `files` of `project`, and the key of them all
 * together: it changes when, and only when, a change to one of them is
 * heard or listed.
 */
export function followed(project: string, files: readonly string[], heard: Record<string, Heard>, listing: Listed[] | undefined): Followed {
  const stamps = files.map((file) =>
    stampOf(
      heard[`${project}:${file}`],
      listing?.find((one) => one.path === file),
      listing !== undefined,
    ),
  );
  return { key: stamps.map((stamp) => stamp.key).join('~'), stamps, own: stamps[0] ?? stampOf(undefined, undefined, false) };
}

/** What is known of the files a view follows: each, the first (the file it shows) by itself, and the key of them all. */
export interface Followed {
  key: string;
  stamps: Stamp[];
  own: Stamp;
}

/** Whether `read` bytes of a file are the whole of what is known of it: a reading cut short by a change is not drawn. */
export const whole = (read: number, stamp: Stamp): boolean => !stamp.told || stamp.size === null || read === stamp.size;

/** The address a version of a file is read from: told which version, so that nothing kept of another is handed back. */
export const versioned = (address: string, key: string): string => (key ? `${address}&v=${encodeURIComponent(key)}` : address);

const nameOf = (path: string) => path.split('/').pop() ?? path;

/** What is said in place of a file that was open and is not there any more. */
export const goneSaid = (path: string): string =>
  `${nameOf(path)} is not there any more: it was deleted, or moved or renamed. Put it back where it was, or restore it from the Trash if it was deleted here, and it is shown here again.`;

/** What is said over what was drawn of a file that was saved again and cannot be read as it is now. */
export const unreadNowSaid = (why: string): string => `${why} It is shown as it was until it is saved again.`;
