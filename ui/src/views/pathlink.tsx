// A file of a project named in what somebody wrote, drawn as a link on
// the words that name it (what is a path and which
// file it names is `pathlinked.ts`, what the page knows of it
// `pathsknown.ts`). Pressed, it opens the file as a tab, as the Repo page
// does; its address is the file's, so that it is opened in a page of its
// own as any address of the factory is.
//
// Which project words are of is said by what draws them (`WordsOf`: a
// channel's, a record's), and a path is looked for in no other unless
// the words name one before it (`shop:docs/x.md`).

import { createContext } from 'preact';
import type { ComponentChildren } from 'preact';
import { useContext, useEffect } from 'preact/hooks';
import { commitKey, commitPieces, commitsAsked, shortId } from '../commitlinked.ts';
import { askCommits, commitsKnownFor } from '../commitsknown.ts';
import { showDoc } from '../docshown.ts';
import { showGit } from '../gitshown.ts';
import { asked, pathPieces, projectOfId } from '../pathlinked.ts';
import type { File } from '../pathlinked.ts';
import { ask, knownFor } from '../pathsknown.ts';
import { usePeople } from '../peopleknown.ts';
import { openTab, projects } from '../store.ts';
import { addressOf, asOpened } from '../tab.ts';
import { withOwnEmoji } from './ownemoji.tsx';
import { withMentions } from './mentioned.tsx';

/** The project the words drawn under it are of; none where they are of no project. */
export const WordsOf = createContext<string | null>(null);

/** The channel the words drawn under it were said in: a file named there opens in its Tools panel's Docs tab. */
export const SaidIn = createContext<string | null>(null);

/** A file named in the words, pressed to open it as a tab. */
export function PathLink({ file, children }: { file: File; children: ComponentChildren }) {
  // A page opens as the page it is, run; its source is a press away there.
  const tab = asOpened({ kind: 'file', project: file.project, path: file.path });
  const channel = useContext(SaidIn);
  return (
    <a
      class="path-link"
      href={addressOf(tab) ?? undefined}
      title={`Open ${file.path}`}
      data-path={file.path}
      onClick={(event) => {
        // Pressed as a link is pressed to open it elsewhere, it is the browser's.
        if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        // Named in a channel, a document is read beside it, in the Docs tab (the owner, 2026-12-01); a page, which runs, is
        // its own tab still, as is anything named elsewhere.
        if (channel && tab.kind === 'file') return showDoc({ channel, project: file.project, path: file.path, title: file.path.split('/').pop() ?? file.path });
        openTab(tab);
      }}
    >
      {children}
    </a>
  );
}

/** A commit of a project named in the words, pressed to see it on the project's Git page. */
export function CommitLink({ project, commit, children }: { project: string; commit: string; children: ComponentChildren }) {
  const at = commitKey(commit);
  return (
    <a
      class="commit-link"
      href={addressOf({ kind: 'git', project }, undefined, { part: at }) ?? undefined}
      title={`Show commit ${shortId(commit)}`}
      data-commit={commit}
      onClick={(event) => {
        if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        showGit(project, at);
      }}
    >
      {children}
    </a>
  );
}

/** Words with each commit of the project they are of a link, and the rest as `rest` draws it. */
export function withCommits(words: string, own: string | null, rest: (text: string) => ComponentChildren = (text) => text): ComponentChildren[] {
  return commitPieces(words, commitsKnownFor(own)).map((piece) =>
    piece.commit ? (
      <CommitLink project={piece.commit.project} commit={piece.commit.commit}>
        {piece.text}
      </CommitLink>
    ) : (
      rest(piece.text)
    ),
  );
}

/**
 * Words with each file they name a link, and each commit of the project
 * they are of, and the rest as `rest` draws it (as they are, unless
 * said). Reads what the page knows as it is drawn, so a path the daemon
 * has since said is a file, or a word it said is a commit, is drawn as one.
 */
export function withPaths(words: string, own: string | null, rest: (text: string) => ComponentChildren = (text) => text): ComponentChildren[] {
  return pathPieces(words, knownFor(own)).flatMap((piece) =>
    piece.file ? [<PathLink file={piece.file}>{piece.text}</PathLink>] : withCommits(piece.text, own, rest),
  );
}

/** Words as they are, with each file they name a link; and, where somebody wrote them (`named`), each person or agent named with `@` a mention. */
export function PathsIn({ text, named }: { text: string; named?: boolean }) {
  // Who a name is, read once for the page.
  usePeople();
  useAskedCommits(text);
  // One of the factory's own emoji written by its name is its picture where somebody's words are (card 1253).
  return <>{withPaths(text, useContext(WordsOf), named ? (words) => withOwnEmoji(words, (rest) => withMentions(rest)) : undefined)}</>;
}

/**
 * Asks the daemon about the paths of something somebody wrote that the
 * page knows nothing of yet, once as it is drawn: a few at most
 * (`asked`), each once for the page.
 */
export function useAskedPaths(text: string): void {
  const own = useContext(WordsOf);
  useEffect(() => ask(asked(text, knownFor(own))), [text, own]);
  useAskedCommits(text);
}

/** Asks the daemon which words of something somebody wrote are commits of the project it is of, with every other drawn in the same moment. */
export function useAskedCommits(text: string): void {
  const own = useContext(WordsOf);
  useEffect(() => {
    if (own !== null) askCommits(own, commitsAsked(text, commitsKnownFor(own)));
  }, [text, own]);
}

/** What somebody wrote, as it is, with each file it names a link and each person or agent it names a mention: the paths the page knows nothing of are asked about as it is drawn. */
export function Written({ text }: { text: string }) {
  useAskedPaths(text);
  return <PathsIn text={text} named />;
}

/** The words under it as of the project a record or a channel is of, by its id: the project its id begins with. */
export function OfRecord({ record, children }: { record: string; children: ComponentChildren }) {
  return <WordsOf.Provider value={projectOfId(record, projects.value.map((project) => project.id))}>{children}</WordsOf.Provider>;
}
