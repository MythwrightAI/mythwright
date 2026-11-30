// One commit of a project's repository, as the Commit tab of its Git page
// shows it (`commitshown.ts`, read from `places::commit`): its message as
// Markdown, who wrote and committed it and when, its parents (each a link
// to its own view), the branches that hold it, where a remote shows it (a
// plain link out, nothing fetched), Copy id, and each file it changed
// with the lines it changed.
//
// It is read once for each commit opened, and again by the page's
// Refresh; a commit does not change once made.

import { useEffect } from 'preact/hooks';
import { ApiError } from '../api.ts';
import { commitKey, shortId } from '../commitlinked.ts';
import {
  type Filed,
  type Shown,
  type Who,
  branchesSaid,
  committedApart,
  fileSaid,
  hostedLinks,
  messageParts,
  patchLines,
  readCommit,
} from '../commitshown.ts';
import { toast } from '../store.ts';
import { addressOf } from '../tab.ts';
import { Prose } from '../ui.tsx';
import { ago, when } from '../util.ts';
import { onClipboard } from './codeblock.tsx';
import { WordsOf } from './pathlink.tsx';
import { useKept } from './returned.tsx';

/** What reading one commit came to. */
type Read = { reading: true } | { shown: Shown } | { failed: string };

const why = (err: unknown) => (err instanceof ApiError || err instanceof Error ? err.message : String(err));

/** The commit `commit` of `project`, read once and again where `again` changes (the page's Refresh); `open` opens another. */
export function CommitView({ project, commit, again, open }: { project: string; commit: string; again: number; open: (commit: string) => void }) {
  const [read, setRead] = useKept<Read | null>(`git-commit-read:${project}:${commit}:${again}`, null);
  useEffect(() => {
    if (read) return;
    setRead({ reading: true });
    readCommit(project, commit).then(
      (shown) => setRead({ shown }),
      (err) => setRead({ failed: why(err) }),
    );
  }, [project, commit, again]);
  if (!read || 'reading' in read) return <p class="muted git-pad">Reading commit {shortId(commit)}…</p>;
  if ('failed' in read) return <p class="error git-pad git-why">{read.failed}</p>;
  const shown = read.shown;
  const { subject, body } = messageParts(shown.message);
  const parentLink = (parent: string) => (
    <a
      key={parent}
      class="git-parent"
      href={addressOf({ kind: 'git', project }, undefined, { part: commitKey(parent) }) ?? undefined}
      data-commit={parent}
      title={`Show the parent ${shortId(parent)}`}
      onClick={(event) => {
        if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        open(parent);
      }}
    >
      <code>{shortId(parent)}</code>
    </a>
  );
  const copy = () =>
    onClipboard(shown.commit).then(
      () => toast('Copied the commit id.'),
      () => toast(`It could not be copied: ${shown.commit}`, true),
    );
  return (
    <section class="panel git-panel git-commit-view" data-part="commit" data-commit={shown.commit}>
      <div class="panel-head git-commit-head">
        <h2 class="git-commit-subject">{subject || 'No message'}</h2>
        <span class="grow" />
        {hostedLinks(shown.hosted).map((one) => (
          <a key={one.remote} class="button ghost git-hosted" href={one.link} target="_blank" rel="noopener noreferrer" title={`${one.remote} at ${one.host}`}>
            Open on {one.host}
          </a>
        ))}
        <button type="button" class="git-copy" onClick={() => void copy()}>
          Copy id
        </button>
      </div>
      <dl class="git-facts">
        <dt>Commit</dt>
        <dd>
          <code class="git-whole">{shown.commit}</code>
        </dd>
        <dt>Author</dt>
        <dd>
          <WhoSaid who={shown.author} />
        </dd>
        {committedApart(shown) && (
          <>
            <dt>Committer</dt>
            <dd>
              <WhoSaid who={shown.committer} />
            </dd>
          </>
        )}
        <dt>{shown.parents.length > 1 ? 'Parents' : 'Parent'}</dt>
        <dd class="git-parents">{shown.parents.length === 0 ? <span class="muted">none: the first commit</span> : shown.parents.map(parentLink)}</dd>
        <dt>Branches</dt>
        <dd class="git-holders">
          {shown.branches.length === 0 ? (
            <span class="muted">{branchesSaid([])}</span>
          ) : (
            shown.branches.map((one) => (
              <span key={one.name} class="badge plain" data-branch={one.name}>
                {one.name}
              </span>
            ))
          )}
        </dd>
      </dl>
      {body && (
        <div class="git-message prose">
          <WordsOf.Provider value={project}>
            <Prose text={body} />
          </WordsOf.Provider>
        </div>
      )}
      <div class="git-files">
        <h3 class="muted git-files-head">
          {shown.files.length + shown.more === 1 ? '1 file changed' : `${shown.files.length + shown.more} files changed`}
        </h3>
        {shown.files.map((file) => (
          <FileChanged key={file.path} file={file} />
        ))}
        {shown.more > 0 && <p class="muted git-pad">and {shown.more} more files</p>}
        {shown.cut && <p class="muted git-pad">The change is longer than is shown here: the last files are listed without it.</p>}
      </div>
    </section>
  );
}

function WhoSaid({ who }: { who: Who }) {
  return (
    <span title={who.email}>
      {who.name} <span class="muted">· {ago(who.at)}</span> <span class="faint">{when(who.at)}</span>
    </span>
  );
}

function FileChanged({ file }: { file: Filed }) {
  const lines = patchLines(file.patch);
  return (
    <details class="git-file" open data-path={file.path}>
      <summary class="git-file-head">
        <code class="git-path">{file.was ? `${file.was} → ${file.path}` : file.path}</code>
        <span class="muted">{fileSaid(file)}</span>
      </summary>
      {lines.length > 0 && (
        <div class="git-diff" role="table" aria-label={`What changed in ${file.path}`}>
          {lines.map((line, at) => (
            <div key={at} role="row" class={`git-diff-line git-diff-${line.kind}`}>
              <span class="git-diff-mark" aria-hidden="true">
                {line.kind === 'added' ? '+' : line.kind === 'removed' ? '−' : ''}
              </span>
              <span role="cell" class="git-diff-text">
                {line.text}
              </span>
            </div>
          ))}
        </div>
      )}
    </details>
  );
}
