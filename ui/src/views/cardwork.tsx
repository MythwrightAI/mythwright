// A card in review read as a pull request is read (card 921; the owner,
// 2026-12-04: "i don't know exactly what im supposed to respond to here,
// did the agent actually do anything?"), at the top of its Details, over its
// own fields: where it waits on a person, a line that says so with Approve
// beside Send back and how much its work changed; what its worker handed
// back, in its three parts where it has them, with the pictures its worker
// attached first; and what its work changed on its branch, each file with
// the lines it adds and takes away and its change folded under it, unified
// or side by side, the commits and the branch on the project's Git page.
// What is read is the daemon's (`GET /api/board/items/{id}/diff?whole=true`,
// what `mw board diff` reads; the review route's `pass` and `person`); how
// it is cut up is `worked.ts`.
//
// A document among them (card 983; the owner, 2026-12-05, of a new note of 885
// lines: "we need a way for me to view it in the card") reads Rendered or as
// its Changes: Rendered is the file as it stands at the tip of the card's
// branch (`GET /api/board/items/{id}/file`), drawn through what draws a page
// (`Prose`) with its headings in an outline; a new one opens Rendered.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { HistoryLine } from '../api.ts';
import type { CardReview } from '../cardreview.ts';
import { showGit } from '../gitshown.ts';
import { shownAs } from '../recordfiles.ts';
import { Prose, useEvents } from '../ui.tsx';
import { ago, classes } from '../util.ts';
import { PARTS, filesOf, handedBack, headingsOf, isDocument, partsOf, sideBySide, statSaid } from '../worked.ts';
import type { FileChange, Line } from '../worked.ts';
import { useKept } from './returned.tsx';
import { fileOf, useAttached } from './recordfiles.tsx';

/** What a card's branch has, as the daemon reads it. */
export interface Worked {
  branch: string;
  commits: { commit: string; subject: string }[];
  stat: string;
  patch: string;
  cut: boolean;
}

/** What the card's work changed on its branch, read as the card is opened and again as it moves or is merged: `undefined` until read, nothing where it has no branch. */
export function useWorked(card: string): Worked | null | undefined {
  const [worked, setWorked] = useState<Worked | null | undefined>(undefined);
  const asked = useRef(0);
  const read = useMemo(
    () => () => {
      const mine = ++asked.current;
      void call<{ worked: Worked | null }>('GET', `/board/items/${encodeURIComponent(card)}/diff?whole=true`).then(
        (got) => mine === asked.current && setWorked(got.worked),
        () => mine === asked.current && setWorked(null),
      );
    },
    [card],
  );
  useEffect(read, [read]);
  useEvents(['board.item.moved', 'card.merged'], (event) => (event.data?.id === card || event.data?.card === card) && read(), [card, read]);
  return worked;
}

/**
 * Where the card waits on a person: in the column its stage reviews from, with nobody of the stage's role to look at
 * it (`person`), or left there for a person by its round. Its Approve moves it where its stage hands what passes, which
 * merges its branch where the stage says so; `sendBack` is the card's Send back, which Approve stands beside.
 */
export function WaitingOnYou({ review, worked, approve, sendBack }: { review: CardReview; worked: Worked | null | undefined; approve: () => void; sendBack: (beside: ComponentChildren) => ComponentChildren }) {
  const stat = worked ? statSaid(worked.stat) : null;
  const pass = review.pass ?? 'its next column';
  const button = (
    <button type="button" class="card-approve" onClick={approve} title={`Moves it to ${pass}${review.by_hand === 'merge' ? ', merging its branch into the project’s' : ''}`}>
      Approve
    </button>
  );
  const back = sendBack(button);
  return (
    <section class="card-waiting" aria-label="Waiting on you">
      <div class="card-waiting-head">
        <strong>Waiting on you to review</strong>
        {stat && <span class="faint">{stat}</span>}
      </div>
      <span class="faint">
        Approve moves it to {pass}
        {review.by_hand === 'merge' && worked ? ' and merges its branch' : ''}; not right yet, say what is wrong and send it back.
      </span>
      {back ?? <div class="row">{button}</div>}
    </section>
  );
}

/** What the card's worker handed back last, in its three parts where it has them, the pictures its worker attached first. */
export function HandedBack({ card, lines }: { card: string; lines: HistoryLine[] | null }) {
  const line = lines ? handedBack(lines) : null;
  const [attached] = useAttached(card);
  if (!line) return null;
  const words = String(line.data?.body ?? '');
  const parts = partsOf(words);
  // The worker's own pictures: a screenshot of what was made, which is read before the words where the work is something seen.
  const pictures = (attached ?? []).filter((one) => shownAs(one.media) === 'picture' && one.by === line.actor);
  return (
    <section class="card-handback" aria-label="Handed back">
      <div class="card-waiting-head">
        <strong>Handed back by {line.who}</strong>
        <span class="faint">{ago(line.ts)}</span>
      </div>
      {pictures.length > 0 && (
        <div class="card-handback-pictures">
          {pictures.map((one) => (
            <a key={one.id} href={fileOf(one.id)} target="_blank" rel="noopener noreferrer" title={one.name}>
              <img src={fileOf(one.id)} alt={one.name} loading="lazy" />
            </a>
          ))}
        </div>
      )}
      {parts ? (
        PARTS.map((name, at) => (
          <div key={name} class="card-handback-part">
            <span class="faint">{name}</span>
            <Prose text={parts[at] || 'Nothing said.'} />
          </div>
        ))
      ) : (
        <Prose text={words} />
      )}
    </section>
  );
}

/** What the card's work changed on its branch: each file with what it adds and takes away, its change folded under it; the commits; the branch on the Git page. */
export function WorkChanges({ project, card, worked }: { project: string; card: string; worked: Worked | null | undefined }) {
  const [paired, setPaired] = useKept<boolean>('card-changes:paired', false);
  const files = useMemo(() => (worked ? filesOf(worked.patch) : []), [worked?.patch]);
  if (!worked) return null;
  const stat = statSaid(worked.stat);
  return (
    <section class="card-changes" aria-label="Changes">
      <div class="card-waiting-head">
        <strong>Changes</strong>
        {stat && <span class="faint">{stat}</span>}
        <span class="grow" />
        <span class="card-changes-way" role="group" aria-label="How a change is shown">
          <button type="button" class={classes('ghost', !paired && 'on')} aria-pressed={!paired} onClick={() => setPaired(false)}>
            Unified
          </button>
          <button type="button" class={classes('ghost', paired && 'on')} aria-pressed={paired} onClick={() => setPaired(true)}>
            Side by side
          </button>
        </span>
      </div>
      <ul class="card-files">
        {files.map((file) => (
          <li key={file.path}>
            <details class="card-file" open={isDocument(file) && file.made}>
              <summary>
                <span class="card-file-path">{file.was ? `${file.was} → ${file.path}` : file.path}</span>
                {file.made && <span class="card-file-is">new</span>}
                {file.gone && <span class="card-file-is">taken away</span>}
                <span class="grow" />
                <span class="card-file-added">+{file.added}</span>
                <span class="card-file-removed">−{file.removed}</span>
              </summary>
              {isDocument(file) ? <DocumentChange card={card} file={file} paired={paired} /> : <FileDiff file={file} paired={paired} />}
            </details>
          </li>
        ))}
      </ul>
      {worked.cut && <p class="faint">The change is longer than is shown here: the whole of it is on the branch.</p>}
      <div class="card-commits">
        <span class="faint">
          {worked.commits.length === 1 ? '1 commit' : `${worked.commits.length} commits`} on{' '}
          <button type="button" class="link" onClick={() => showGit(project, 'commits', `refs/heads/${worked.branch}`)} title="Its commits on the project's Git page">
            {worked.branch}
          </button>
        </span>
        <ul>
          {worked.commits.map((one) => (
            <li key={one.commit}>
              <code>{one.commit.slice(0, 8)}</code> {one.subject}
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}

const number = (at: number | null) => (at === null ? '' : String(at));
/** A document the card's work made or changed: Rendered, as it stands on the branch, or its Changes; a new one opens Rendered. */
function DocumentChange({ card, file, paired }: { card: string; file: FileChange; paired: boolean }) {
  const [rendered, setRendered] = useState(file.made);
  return (
    <div class="card-document">
      <span class="card-changes-way card-document-way" role="group" aria-label={`How ${file.path} is shown`}>
        <button type="button" class={classes('ghost', rendered && 'on')} aria-pressed={rendered} onClick={() => setRendered(true)}>
          Rendered
        </button>
        <button type="button" class={classes('ghost', !rendered && 'on')} aria-pressed={!rendered} onClick={() => setRendered(false)}>
          Changes
        </button>
      </span>
      {rendered ? <Rendered card={card} path={file.path} /> : <FileDiff file={file} paired={paired} />}
    </div>
  );
}

/** The document at `path` as it stands at the tip of the card's branch, drawn as a page draws one, its headings in an outline. */
function Rendered({ card, path }: { card: string; path: string }) {
  const [read, setRead] = useState<{ text: string; cut: boolean } | null | 'missing'>(null);
  const drawn = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let gone = false;
    setRead(null);
    call<{ text: string; cut: boolean }>('GET', `/board/items/${encodeURIComponent(card)}/file?path=${encodeURIComponent(path)}`).then(
      (got) => !gone && setRead(got),
      () => !gone && setRead('missing'),
    );
    return () => {
      gone = true;
    };
  }, [card, path]);
  const headings = useMemo(() => (read && read !== 'missing' ? headingsOf(read.text) : []), [read]);
  if (read === null) return <p class="faint card-document-said">Reading {path}…</p>;
  if (read === 'missing') return <p class="faint card-document-said">{path} is not on the branch as it stands now.</p>;
  // A heading of the outline brings its heading in the drawn words into view, by its words: the same words a second
  // time are the second heading that says them, however the page draws its levels.
  const bring = (nth: number) => {
    const words = headings[nth]!.words;
    const before = headings.slice(0, nth).filter((one) => one.words === words).length;
    const said = [...(drawn.current?.querySelectorAll('[role="heading"]') ?? [])].filter((one) => one.textContent?.trim() === words);
    said[before]?.scrollIntoView({ block: 'start', behavior: 'smooth' });
  };
  return (
    <div class="card-document-read">
      {headings.length > 1 && (
        <nav class="card-document-outline" aria-label={`Outline of ${path}`}>
          {headings.map((one, nth) => (
            <button key={nth} type="button" class={`link card-document-h${one.level}`} onClick={() => bring(nth)}>
              {one.words}
            </button>
          ))}
        </nav>
      )}
      <div class="card-document-words" ref={drawn}>
        <Prose text={read.text} />
        {read.cut && <p class="faint">It is longer than is shown here: the whole of it is on the branch.</p>}
      </div>
    </div>
  );
}

const kindOf = (line: Line | null) => (line ? `diff-${line.kind}` : 'diff-none');

/** One file's change, drawn as it is asked: unified, or side by side. */
function FileDiff({ file, paired }: { file: FileChange; paired: boolean }) {
  if (file.binary) return <p class="faint card-file-binary">A file git does not show as lines.</p>;
  if (paired) {
    return (
      <table class="card-diff paired">
        <tbody>
          {sideBySide(file.lines).map((row, at) =>
            row.hunk ? (
              <tr key={at} class="diff-hunk">
                <td colSpan={4}>{row.hunk}</td>
              </tr>
            ) : (
              <tr key={at}>
                <td class="diff-at">{number(row.left?.old ?? null)}</td>
                <td class={kindOf(row.left)}>{row.left?.text ?? ''}</td>
                <td class="diff-at">{number(row.right?.new ?? null)}</td>
                <td class={kindOf(row.right)}>{row.right?.text ?? ''}</td>
              </tr>
            ),
          )}
        </tbody>
      </table>
    );
  }
  return (
    <table class="card-diff">
      <tbody>
        {file.lines.map((line, at) =>
          line.kind === 'hunk' ? (
            <tr key={at} class="diff-hunk">
              <td colSpan={3}>{line.text}</td>
            </tr>
          ) : (
            <tr key={at} class={`diff-${line.kind}`}>
              <td class="diff-at">{number(line.old)}</td>
              <td class="diff-at">{number(line.new)}</td>
              <td>
                <span class="diff-sign" aria-hidden="true">
                  {line.kind === 'add' ? '+' : line.kind === 'del' ? '−' : ' '}
                </span>
                {line.text}
              </td>
            </tr>
          ),
        )}
      </tbody>
    </table>
  );
}
