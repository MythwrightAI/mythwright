// What a card's work changed on its branch, read as a pull request is read
// (card 921): the change git gives (`GET /api/board/items/{id}/diff?whole=true`,
// what `mw board diff` reads) cut into its files, each with the lines it
// adds and takes away, its lines for a unified view and paired for one side
// by side; and git's summary said short ("5 files, +57 lines"). What a
// card's worker handed back is read here too: its three parts, where it
// has them. Nothing of the page is here (`worked.test.ts`).

/** One line of a file's change. */
export interface Line {
  kind: 'add' | 'del' | 'same' | 'hunk';
  text: string;
  /** Its number before and after the change, where it has one there. */
  old: number | null;
  new: number | null;
}

/** One file the change touches. */
export interface FileChange {
  /** Where it is now; where it was, for one moved or taken away. */
  path: string;
  was: string | null;
  added: number;
  removed: number;
  /** Made by the change, so shown whole; taken away by it. */
  made: boolean;
  gone: boolean;
  /** A file git does not show as lines. */
  binary: boolean;
  lines: Line[];
}

const unquoted = (path: string): string => (path.startsWith('"') && path.endsWith('"') ? path.slice(1, -1) : path);
const side = (path: string, mark: 'a/' | 'b/'): string | null => (path === '/dev/null' ? null : unquoted(path).replace(new RegExp(`^${mark}`), ''));

/** The change git gives (`git diff`), cut into its files, in its order. */
export function filesOf(patch: string): FileChange[] {
  const files: FileChange[] = [];
  let file: FileChange | null = null;
  let old = 0;
  let now = 0;
  for (const text of patch.split('\n')) {
    const begins = /^diff --git (\S+|"[^"]+") (\S+|"[^"]+")$/.exec(text);
    if (begins) {
      file = { path: side(begins[2]!, 'b/') ?? '', was: side(begins[1]!, 'a/'), added: 0, removed: 0, made: false, gone: false, binary: false, lines: [] };
      files.push(file);
      continue;
    }
    if (!file) continue;
    if (text.startsWith('new file mode')) file.made = true;
    else if (text.startsWith('deleted file mode')) file.gone = true;
    else if (text.startsWith('Binary files ')) file.binary = true;
    else if (text.startsWith('--- ') && file.lines.length === 0) {
      const was = side(text.slice(4), 'a/');
      if (was === null) file.made = true;
    } else if (text.startsWith('+++ ') && file.lines.length === 0) {
      const is = side(text.slice(4), 'b/');
      if (is === null) file.gone = true;
      else file.path = is;
    } else {
      const hunk = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(text);
      if (hunk) {
        old = Number(hunk[1]);
        now = Number(hunk[2]);
        file.lines.push({ kind: 'hunk', text, old: null, new: null });
      } else if (file.lines.length > 0 && text.startsWith('+')) {
        file.lines.push({ kind: 'add', text: text.slice(1), old: null, new: now++ });
        file.added++;
      } else if (file.lines.length > 0 && text.startsWith('-')) {
        file.lines.push({ kind: 'del', text: text.slice(1), old: old++, new: null });
        file.removed++;
      } else if (file.lines.length > 0 && text.startsWith(' ')) {
        file.lines.push({ kind: 'same', text: text.slice(1), old: old++, new: now++ });
      }
    }
  }
  for (const one of files) if (one.was === one.path || one.made) one.was = null;
  return files;
}

/** One row of a change side by side: what was on the left, what is on the right, either missing. */
export interface Paired {
  left: Line | null;
  right: Line | null;
  hunk?: string;
}

/** A file's lines side by side: what is the same on both sides, each run taken away beside the run added after it. */
export function sideBySide(lines: Line[]): Paired[] {
  const rows: Paired[] = [];
  let at = 0;
  while (at < lines.length) {
    const line = lines[at]!;
    if (line.kind === 'hunk') {
      rows.push({ left: null, right: null, hunk: line.text });
      at++;
    } else if (line.kind === 'same') {
      rows.push({ left: line, right: line });
      at++;
    } else {
      const gone: Line[] = [];
      const came: Line[] = [];
      while (lines[at]?.kind === 'del') gone.push(lines[at++]!);
      while (lines[at]?.kind === 'add') came.push(lines[at++]!);
      for (let n = 0; n < Math.max(gone.length, came.length); n++) rows.push({ left: gone[n] ?? null, right: came[n] ?? null });
    }
  }
  return rows;
}

/** git's summary (`2 files changed, 57 insertions(+), 3 deletions(-)`) said short: `2 files, +57 −3 lines`; nothing for what is no summary. */
export function statSaid(stat: string): string | null {
  const last = stat.trim().split('\n').at(-1) ?? '';
  const files = /(\d+) files? changed/.exec(last);
  if (!files) return null;
  const added = Number(/(\d+) insertions?\(\+\)/.exec(last)?.[1] ?? 0);
  const removed = Number(/(\d+) deletions?\(-\)/.exec(last)?.[1] ?? 0);
  const count = Number(files[1]);
  const lines = [added || !removed ? `+${added}` : '', removed ? `−${removed}` : ''].filter(Boolean).join(' ');
  return `${count} ${count === 1 ? 'file' : 'files'}, ${lines} ${added + removed === 1 ? 'line' : 'lines'}`;
}

/** The three parts a worker hands a card back in, as its round asks for them (`behaviours/std/prompts/lane-round.md`). */
export const PARTS = ['What I did', 'How I checked it', 'What is left / what I need from you'] as const;

/** What heads each part, written as a heading, in bold, or as a line of its own ending in a colon. */
const HEADS: RegExp[] = [/^what i did$/i, /^how i checked it$/i, /^what is left\b.*$/i];
const headOf = (line: string): number => {
  const bare = line
    .trim()
    .replace(/^#{1,6}\s*/, '')
    .replace(/^\*\*(.*)\*\*:?$/, '$1')
    .replace(/:$/, '')
    .trim();
  return HEADS.findIndex((head) => head.test(bare));
};

/** A hand-back cut into its three parts, each's words, in order; nothing where it does not have all three, and is shown as it came. */
export function partsOf(text: string): [string, string, string] | null {
  const parts: string[][] = [[], [], []];
  let at = -1;
  let seen = 0;
  for (const line of text.split('\n')) {
    const head = headOf(line);
    if (head >= 0 && head === seen) {
      at = head;
      seen++;
      continue;
    }
    if (at >= 0) parts[at]!.push(line);
    else if (line.trim() !== '') return null;
  }
  if (seen < 3) return null;
  return parts.map((one) => one.join('\n').trim()) as [string, string, string];
}

/** A line of a card's history, as much of it as says what was handed back. */
interface Said {
  seq: number;
  topic: string;
  actor: string | null;
  who: string;
  ts: number;
  data?: Record<string, unknown> | null;
}

/**
 * What a card's worker handed back last: what its round said on the card for it, as the worker's own words
 * (`std/asks`, a `report` or a card left for a person); nothing where it said none there.
 */
export function handedBack<T extends Said>(lines: readonly T[]): T | null {
  let last: T | null = null;
  for (const line of lines) {
    const through = line.data?.through;
    const body = line.data?.body;
    if (line.topic !== 'record.commented' || typeof through !== 'string' || !through.startsWith('std/asks')) continue;
    if (typeof body !== 'string' || body.trim() === '') continue;
    if (!last || line.seq > last.seq) last = line;
  }
  return last;
}

/** Whether a file is a document the client draws as a page draws one: Markdown, there at the branch's tip. */
export const isDocument = (file: FileChange) => !file.gone && !file.binary && /\.(md|markdown)$/i.test(file.path);

/** The headings of a document's words, in order, as its outline lists them: `#` to `###`, outside fences of code. */
export function headingsOf(text: string): { level: number; words: string }[] {
  const found: { level: number; words: string }[] = [];
  let fenced = false;
  for (const line of text.split('\n')) {
    if (/^\s*(```|~~~)/.test(line)) fenced = !fenced;
    const heading = fenced ? null : /^(#{1,3})\s+(.+?)\s*#*\s*$/.exec(line);
    if (heading) found.push({ level: heading[1]!.length, words: heading[2]! });
  }
  return found;
}
