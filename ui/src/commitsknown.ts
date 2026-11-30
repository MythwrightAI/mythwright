// What the page knows of the words that may be commits in what somebody
// wrote (`commitlinked.ts`): what the daemon said of each word of each
// project, asked as the words are drawn, every word asked while one
// moment's words are drawn in one batch for each project (`POST
// /api/projects/{id}/git/commits/known`). What it was told is kept for the
// page's life: a commit, once made, is one for good, and a word that was
// none is asked again only when the page is read again.

import { signal } from '@preact/signals';
import { call, ApiError } from './api.ts';
import type { Knowing, Known } from './commitlinked.ts';
import { MOST_ASKED } from './commitlinked.ts';

/** What the daemon said of each word asked, by project and word; one being asked is `unknown` until it answers. */
const told = signal<ReadonlyMap<string, Knowing>>(new Map());
const keyOf = (project: string, word: string) => `${project}\n${word}`;

/** What the page knows of a word of a project. */
export function knowingCommit(project: string, word: string): Knowing {
  return told.value.get(keyOf(project, word)) ?? 'unknown';
}

/** What is handed to `commitlinked.ts` for words of a project, or of none. */
export const commitsKnownFor = (own: string | null): Known => ({ own, knows: knowingCommit });

/** Words asked and not yet answered, so that a word drawn twice meanwhile is asked once; and those waiting for the batch, by project. */
const asking = new Set<string>();
const waiting = new Map<string, Set<string>>();

/** Asks the daemon which of the words of a project are its commits, with every other asked in this moment, each once for the page's life. */
export function askCommits(project: string, words: string[]): void {
  let more = false;
  for (const word of words) {
    const key = keyOf(project, word);
    if (asking.has(key) || told.peek().has(key)) continue;
    asking.add(key);
    const batch = waiting.get(project) ?? new Set<string>();
    batch.add(word);
    waiting.set(project, batch);
    more = true;
  }
  if (more && waiting.size > 0) queueMicrotask(sendAll);
}

function sendAll(): void {
  const all = [...waiting.entries()];
  waiting.clear();
  for (const [project, batch] of all) {
    const words = [...batch];
    for (let at = 0; at < words.length; at += MOST_ASKED) send(project, words.slice(at, at + MOST_ASKED));
  }
}

function send(project: string, words: string[]): void {
  if (words.length === 0) return;
  call<{ known: Record<string, string> }>('POST', `/projects/${encodeURIComponent(project)}/git/commits/known`, { words }).then(
    (answer) => settle(project, words, (word) => (answer.known[word] ? { commit: answer.known[word]! } : 'not')),
    // Not the reader's to read, or no project: words, as a word that names nothing is. A daemon not answering said nothing of them.
    (err) => (err instanceof ApiError && err.status === 0 ? words.forEach((word) => asking.delete(keyOf(project, word))) : settle(project, words, () => 'not')),
  );
}

function settle(project: string, words: string[], now: (word: string) => Knowing): void {
  const next = new Map(told.peek());
  for (const word of words) {
    asking.delete(keyOf(project, word));
    next.set(keyOf(project, word), now(word));
  }
  told.value = next;
}
