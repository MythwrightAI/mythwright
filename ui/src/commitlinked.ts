// The commits of a project's repository named in what somebody wrote, as
// links: a function of the words and of what the page knows of the
// words that may be commits, with nothing of the page in it, so that its
// tests can read it.
//
// A commit is named as people and agents write one, by its id or the
// first seven letters of it or more (`Landed at 8f340d97`), in the project
// the words are of (`WordsOf`). A word is a link only where the daemon
// said it is a commit there (`places::commit`), and is words otherwise:
// a word of hex that names nothing, or names something that is no
// commit, is never a guess. What the page does not know yet is asked of
// the daemon for each project once, in a batch (`commitsknown.ts`).

/** What the page knows of a word of a project: the commit it names, whole; that it names none; or nothing yet. */
export type Knowing = { commit: string } | 'not' | 'unknown';

/** What a page hands in: the project the words are of, where they are of one, and what it knows of a word there. */
export interface Known {
  own: string | null;
  knows: (project: string, word: string) => Knowing;
}

/** A piece of the words: what it says, and the commit it names, where it names one the page knows. */
export interface Piece {
  text: string;
  commit: { project: string; commit: string } | null;
}

// A word of seven to forty hex letters, written small as git writes them,
// standing alone: not inside a word, a path, an address (`/commit/8f340d9`),
// an anchor or a number of something (`#1234567`), or a version (`v1.2`).
const WORD = /(?<![\p{L}\p{N}_.@/:#+\-=])[0-9a-f]{7,40}(?![\p{L}\p{N}_/@#+\-=]|\.[\p{L}\p{N}])/gu;

/** Each word of the words that may be a commit, with where it begins. */
function found(words: string): { at: number; word: string }[] {
  return [...words.matchAll(WORD)].map((match) => ({ at: match.index ?? 0, word: match[0] }));
}

/**
 * The words in pieces, in order: each word the page knows is a commit of
 * the project the words are of a piece that names it, and the words
 * between pieces that name nothing. Put together the pieces are the
 * words, letter for letter.
 */
export function commitPieces(words: string, known: Known): Piece[] {
  const own = known.own;
  if (own === null) return words === '' ? [] : [{ text: words, commit: null }];
  const pieces: Piece[] = [];
  let from = 0;
  for (const one of found(words)) {
    const knowing = known.knows(own, one.word);
    if (typeof knowing !== 'object') continue;
    if (one.at > from) pieces.push({ text: words.slice(from, one.at), commit: null });
    pieces.push({ text: one.word, commit: { project: own, commit: knowing.commit } });
    from = one.at + one.word.length;
  }
  if (from < words.length) pieces.push({ text: words.slice(from), commit: null });
  return pieces;
}

/** How many words of one project the page asks the daemon about at once. */
export const MOST_ASKED = 100;

/** The words of the words that may be commits and that the page knows nothing of yet, each once: what it asks the daemon. */
export function commitsAsked(words: string, known: Known): string[] {
  const own = known.own;
  if (own === null) return [];
  const unknown: string[] = [];
  for (const one of found(words)) {
    if (known.knows(own, one.word) !== 'unknown' || unknown.includes(one.word)) continue;
    unknown.push(one.word);
    if (unknown.length === MOST_ASKED) break;
  }
  return unknown;
}

/** A commit as a person reads one in a list: its first seven letters. */
export const shortId = (commit: string) => commit.slice(0, 7);

/** What the Git page's tab of a commit is known by, and the commit a tab's key names, where it names one. */
export const commitKey = (commit: string) => `commit:${commit}`;
export const commitOfKey = (key: string | null | undefined): string | null => {
  const commit = key?.startsWith('commit:') ? key.slice('commit:'.length) : '';
  return /^[0-9a-f]{7,40}$/.test(commit) ? commit : null;
};
