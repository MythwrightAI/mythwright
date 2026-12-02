// One commit of a project's repository as the Commit view of its Git page
// shows it (`places::commit`, `GET /api/projects/{id}/git/commits/{commit}`):
// what is read, and what it comes to in words and lines, as functions of
// plain values. What reads and draws is `views/gitcommit.tsx`.

import { call } from './api.ts';

export interface Who {
  name: string;
  email: string;
  at: number;
}
export interface Holder {
  name: string;
  remote?: string;
}
export interface Hosted {
  remote: string;
  host: string;
  link: string;
}
export interface Filed {
  path: string;
  was?: string;
  how: string;
  added: number;
  removed: number;
  patch: string;
}
export interface Shown {
  project: string;
  commit: string;
  author: Who;
  committer: Who;
  parents: string[];
  message: string;
  branches: Holder[];
  hosted: Hosted[];
  files: Filed[];
  more: number;
  cut: boolean;
}

/** One commit, by its id or the first letters of it. */
export function readCommit(project: string, commit: string): Promise<Shown> {
  return call<Shown>('GET', `/projects/${encodeURIComponent(project)}/git/commits/${encodeURIComponent(commit)}`);
}

/** A message as its view shows it: its first line as the heading, and the rest as words under it. */
export function messageParts(message: string): { subject: string; body: string } {
  const [subject = '', ...rest] = message.split('\n');
  return { subject: subject.trim(), body: rest.join('\n').trim() };
}

/** Whether who committed it says anything apart from who wrote it: another person, or another time. */
export const committedApart = (shown: Pick<Shown, 'author' | 'committer'>) =>
  shown.author.name !== shown.committer.name || shown.author.email !== shown.committer.email || shown.author.at !== shown.committer.at;

/** A line of a file's change as it is drawn: what kind it is, and its words without the letter that said so. */
export interface PatchLine {
  kind: 'hunk' | 'added' | 'removed' | 'same' | 'said';
  text: string;
}

/**
 * A file's piece of a patch, as lines to draw: from its first `@@` on,
 * each by the letter it begins with, and what git says of a file it shows
 * no lines of (`Binary files … differ`, a mode changed) as said. What
 * names the file before that (`diff --git`, `index`, `---`, `+++`) is the
 * file's heading's to say, and is left out.
 */
export function patchLines(patch: string): PatchLine[] {
  const lines = patch.replace(/\n$/, '').split('\n');
  const first = lines.findIndex((line) => line.startsWith('@@'));
  if (first < 0) {
    const said = lines.filter((line) => /^(Binary files|old mode|new mode|deleted file mode|new file mode|similarity index)/.test(line));
    return said.map((text) => ({ kind: 'said', text }));
  }
  return lines.slice(first).map((line): PatchLine => {
    if (line.startsWith('@@')) return { kind: 'hunk', text: line };
    if (line.startsWith('+')) return { kind: 'added', text: line.slice(1) };
    if (line.startsWith('-')) return { kind: 'removed', text: line.slice(1) };
    if (line.startsWith('\\')) return { kind: 'said', text: line.slice(1).trim() };
    return { kind: 'same', text: line.slice(1) };
  });
}

/** What a file's line says of it beside its path: how, and what was added and taken away. */
export const fileSaid = (file: Pick<Filed, 'how' | 'added' | 'removed'>) => `${file.how}, +${file.added} −${file.removed}`;

/** What the branches that hold it come to in words: its own, then each remote's. */
export function branchesSaid(branches: Holder[]): string {
  if (branches.length === 0) return 'on no branch';
  return `on ${branches.map((one) => one.name).join(', ')}`;
}

/** Where a remote shows it, as a link a person may press: only an address a browser opens as a page. */
export const hostedLinks = (hosted: Hosted[]) => hosted.filter((one) => /^https?:\/\//.test(one.link));
