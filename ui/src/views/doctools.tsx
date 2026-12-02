// The drawer of a document, opened from the gear at the end of its top row
// (`docpage.tsx`), as a topic's is from its own (`topicdrawer.tsx`): what is
// of the document beside what it says, a tab each (`doctools.ts`).
//
// - **Details**: what it is (where, of which library, how big, when it was
//   changed and by whom, whether it is public, how many comments), the way
//   to its history, and what can be done with it: seen as the page it
//   would be published as, a copy made beside it, a copy saved from the
//   browser, its path and its address copied, its project's activity and
//   measurements, and, for whoever may write the project's files, the file
//   taken off the disk behind a question.
// - **Comments**, where it is a document of a library: every comment on it,
//   on the whole of it and on a few of its words, oldest first, each on
//   words saying what it is on and whether those words are still there,
//   with the line one is added by; and, where a mark of the text was opened
//   with no room for its card beside the column, that mark's comments at
//   its head.
// - **History**, the same: everything that happened to it.
//
// A document of a library is a page (card 734): its Details have its
// discussion's switch first, off until it is switched on, and while it is
// off its Comments take nothing said on it as a whole (the daemon refuses
// it, `typed::documents::quiet`), only what is said on a few of its words,
// as a page's do. What was said on it as a whole before is drawn as it was.
//
// The page says what it has to its drawer as it is drawn (`sayDoc`), and
// the drawer draws what its page said last. Nothing here is read on a
// timer: what was said is the document's history, read once by the page
// and again when a line is written to it.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { api } from '../api.ts';
import type { Collection, HistoryLine } from '../api.ts';
import type { Thread } from '../anchored.ts';
import type { Anchor } from '../anchors.ts';
import { tableCalled } from '../called.ts';
import { DOC_TABS, detailsOf, docTabs, gearSaid } from '../doctools.ts';
import type { DocTab } from '../doctools.ts';
import { saidOf } from '../edited.ts';
import { comments } from '../journey.ts';
import { narrowTo, openTab, projectName, trees } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { ThreadCard } from './anchored.tsx';
import { AddComment, CommentList } from './comments.tsx';
import { useFileEdited } from './filehead.tsx';
import { Lines } from './journey.tsx';
import { copy, copyLinkTo } from './pagehead.tsx';
import { DrawerTabs, saidTo } from './pagetop.tsx';
import { OfRecord } from './pathlink.tsx';
import { marksPublic } from './shared.tsx';
import { signs } from './signs.tsx';

/** What a document's page says of it to its drawer, as it is drawn. */
export interface DocLive {
  project: string;
  path: string;
  /** The document it is, and the library it is of, where it is one. */
  of: { library: Collection; record: string } | null;
  /** Its history as the page read it, and how many lines its text has. */
  lines: HistoryLine[] | null;
  textLines: number;
  /** The tab last chosen, kept by the page's tab. */
  pane: DocTab;
  choose: (pane: DocTab) => void;
  /** How many times its comments were asked for by name: the line one is added by has the keyboard each time. */
  asked: number;
  /** A mark's comments opened here, with how many times one was asked for, and what puts them away. */
  thread: Thread | null;
  threadAsked: number;
  onCloseThread: () => void;
  /** Whether the words a comment is on are in the text as it is. */
  isFound: (anchor: Anchor) => boolean;
  /** Whether it is seen as the page it would be published as, and what turns that on or off. */
  previewing: boolean;
  onPreview: () => void;
  /** What can be done with the file through the daemon (`useFileDoings` in `filehead.tsx`); each is there where it may be done. */
  duplicate?: () => void;
  saveCopy: () => void;
  remove?: () => void;
}

/** What each document's page said last of its document, by its tab. */
const { said: live, say } = saidTo<DocLive>();

/**
 * Says what a document's page has of its document now, for its drawer to draw. A page drawn again (its tab shown
 * again, its drawer brought back with it) reads the document's history afresh: until it has, its drawer goes on
 * showing what it was last told rather than Reading.
 */
export function sayDoc(of: string, now: DocLive): void {
  const was = live.peek()[of]?.lines ?? null;
  say(of, now.lines === null && was !== null ? { ...now, lines: was } : now);
}

/** The drawer of the document its tab `of` shows. */
export function DocDrawer({ of }: { of: string }) {
  const now = live.value[of];
  if (!now) return <p class="faint">Reading the document</p>;
  const library = now.of !== null;
  const tabs = docTabs(library);
  const shown = tabs.includes(now.pane) ? now.pane : 'details';
  const said = now.lines ? comments(now.lines).length : null;
  const panes = DOC_TABS.filter((one) => tabs.includes(one.id)).map((one) => ({ ...one, count: one.id === 'comments' ? said : null }));
  const named = DOC_TABS.find((one) => one.id === shown)?.name ?? 'Details';
  return (
    <div class="record-tabs topic-drawer doc-drawer" data-doc={of} data-pane={shown}>
      <DrawerTabs panes={panes} shown={shown} label={gearSaid(library)} kind="doc" of={of} onChoose={now.choose} />
      <div class="doc-drawer-body" role="tabpanel" id={`doc-${shown}-${of}`} aria-labelledby={`doc-pane-${shown}-${of}`} aria-label={named}>
        {shown === 'details' && <Details now={now} />}
        {shown === 'comments' && now.of && <Said now={now} record={now.of.record} />}
        {shown === 'history' && (
          <Lines
            lines={now.lines}
            empty="Nothing has been kept of this document yet. What is written, changed and said through here is; what another program does to the file is not, since nobody saw who did it."
          />
        )}
      </div>
    </div>
  );
}

/**
 * Whether a document's discussion is on, as its record says, read again as it changes; nothing until it is read. And
 * what switches it, at the door any field of a record is changed by.
 */
function useDiscussion(project: string, record: string | null): [boolean | null, (on: boolean) => void] {
  const [on, setOn] = useState<boolean | null>(null);
  const read = () => {
    if (record) void api.record(record).then((row) => setOn(row.data.discussion === true), () => setOn(null));
  };
  useEffect(read, [record]);
  useEvents(['record.updated'], (event) => event.data?.project === project && event.data?.id === record && read(), [project, record]);
  const set = (now: boolean) => {
    if (record) void api.setRecord(record, { discussion: now }).then(read, read);
  };
  return [on, set];
}

/** Every comment, oldest first, the line one is added by under them, and a mark's comments over them where one was opened here. */
function Said({ now, record }: { now: DocLive; record: string }) {
  const { lines, asked, thread, threadAsked, onCloseThread, isFound } = now;
  const [discussion] = useDiscussion(now.project, record);
  const said = comments(lines ?? []);
  const box = useRef<HTMLElement>(null);
  // The newest is the last, by the line one is added by: in sight when it is added, and when the comments are asked for.
  const last = said.at(-1)?.line.seq;
  useEffect(() => {
    const body = box.current?.closest('.drawer-body');
    if (body && !thread) body.scrollTop = body.scrollHeight;
  }, [last, asked]);
  // A mark's comments are at the head, and in sight as they are opened.
  useEffect(() => {
    const body = box.current?.closest('.drawer-body');
    if (body && thread) body.scrollTop = 0;
  }, [thread, threadAsked]);
  return (
    <section class="doc-comments" aria-label="Comments" ref={box}>
      {thread && <ThreadCard key={JSON.stringify(thread.anchor)} record={record} thread={thread} asked={threadAsked} onClose={onCloseThread} aside />}
      {thread && <h3>Every comment</h3>}
      {lines === null && <p class="faint">Reading</p>}
      {lines !== null && said.length === 0 && <p class="faint">Nobody has commented on it yet. What is said here is kept with the document and seen by whoever reads it.</p>}
      {said.length > 0 && (
        <OfRecord record={record}>
          <CommentList list={said} onWords={isFound} record={record} />
        </OfRecord>
      )}
      {discussion === true ? (
        <AddComment record={record} asked={asked} />
      ) : (
        discussion === false && <p class="faint doc-no-discussion">Its discussion is off: switch it on in Details to say something on it as a whole. What is said on a few of its words is said on them.</p>
      )}
    </section>
  );
}

/** A line of what can be done with the document: its drawing and what it is called. */
function Doing({ mark, label, onPress, grave = false, pressed }: { mark: ComponentChildren; label: string; onPress: () => void; grave?: boolean; pressed?: boolean }) {
  return (
    <button type="button" class={grave ? 'ghost doc-doing grave' : 'ghost doc-doing'} aria-pressed={pressed} onClick={onPress}>
      <span class="doc-doing-mark" aria-hidden="true">
        {mark}
      </span>
      {label}
    </button>
  );
}

/**
 * What the document is: where, of which library, how big, when it was changed and by whom, whether it is public; the
 * way to its history; and what can be done with it. In a page's drawer (`asPage`, card 735) its discussion is the
 * page's Details' own, said above it.
 */
export function Details({ now, asPage = false }: { now: DocLive; asPage?: boolean }) {
  const { project, path, of, lines, textLines } = now;
  const edited = useFileEdited(project, path, of?.record ?? null);
  const [discussion, discuss] = useDiscussion(project, of?.record ?? null);
  const marks = of !== null && marksPublic(of.library);
  const [shown, setShown] = useState<boolean | null>(null);
  // Whether it is marked public is the record's, read where its library has the mark, and again as it is changed.
  const read = () => {
    if (of && marks) void api.record(of.record).then((row) => setShown(row.data.public === true), () => setShown(null));
  };
  useEffect(read, [of?.record, marks]);
  useEvents(['record.updated', 'project.file.changed'], (event) => event.data?.project === project && read(), [project, of?.record, marks]);
  const entry = (trees.value[project] ?? []).find((one) => one.path === path);
  const size = entry ? fileSize(entry.size) : null;
  const rows = of
    ? detailsOf({
        path,
        library: tableCalled(of.library),
        size,
        lines: textLines,
        edited: edited ? saidOf(edited).whole : null,
        public: shown,
        marks,
        comments: lines === null ? null : comments(lines).length,
      })
    : ([
        ['Path', path],
        ['Size', [size, textLines === 1 ? '1 line' : `${textLines} lines`].filter(Boolean).join(' · ')],
        ...(edited ? [['Changed', saidOf(edited).whole]] : []),
      ] as [string, string][]);
  const called = projectName(project);
  const narrowed = (to: Parameters<typeof openTab>[0]) => () => {
    narrowTo(project);
    openTab(to);
  };
  return (
    <section class="doc-details" aria-label="Details">
      <dl>
        {of && !asPage && discussion !== null && (
          <div class="doc-detail">
            <dt class="faint">Discussion</dt>
            <dd class="topic-details-discussion">
              <label title={discussion ? 'What is said on it as a whole is taken' : 'Switch it on to say something on it as a whole'}>
                <input type="checkbox" role="switch" class="switch" aria-label="Discussion" checked={discussion} onChange={(event) => discuss(event.currentTarget.checked)} />
                <span>{discussion ? 'On' : 'Off'}</span>
              </label>
            </dd>
          </div>
        )}
        {rows.map(([what, says]) => (
          <div key={what} class="doc-detail">
            <dt class="faint">{what}</dt>
            <dd>{what === 'Path' ? <code>{says}</code> : says}</dd>
          </div>
        ))}
      </dl>
      {of && (
        <button type="button" class="ghost link doc-history" onClick={() => now.choose('history')}>
          Its history
        </button>
      )}
      <div class="doc-doings" role="group" aria-label="What can be done with it">
        <Doing mark={signs.openOut()} label="Preview as published" pressed={now.previewing} onPress={now.onPreview} />
        {now.duplicate && <Doing mark={signs.copy()} label="Duplicate" onPress={now.duplicate} />}
        <Doing mark={signs.down()} label={of ? 'Export as Markdown' : 'Save a copy'} onPress={now.saveCopy} />
        <Doing mark={signs.path()} label="Copy path" onPress={() => void copy(path, `Copied ${path}`)} />
        <Doing mark={signs.link()} label="Copy link" onPress={() => copyLinkTo({ kind: 'file', project, path })} />
        <Doing mark={<span class="glyph">↻</span>} label={`Activity of ${called}`} onPress={narrowed({ kind: 'activity' })} />
        <Doing mark={<span class="glyph">◔</span>} label={`Measurements of ${called}`} onPress={narrowed({ kind: 'metrics' })} />
        {now.remove && <Doing mark={signs.bin()} label="Delete this file…" grave onPress={now.remove} />}
      </div>
    </section>
  );
}
