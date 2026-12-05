// What a document's file is, and what can be done with it, in a drawer's
// Details (`doctools.ts`): after a library's document's page's own Details
// (`topicdrawer.tsx`, card 735: its comments and history are a page's), and
// alone in the drawer of a Markdown file of no library (`docpage.tsx`).
//
// - **Details**: what it is (where, of which library, how big, when it was
//   changed and by whom, whether it is public), the way to its history
//   where it has one, and what can be done with it: seen as the page it
//   would be published as, a copy made beside it, a copy saved from the
//   browser, its path and its address copied, its project's activity and
//   measurements, and, for whoever may write the project's files, the file
//   taken off the disk behind a question.
//
// The page says what it has to its drawer as it is drawn (`sayDoc`), and
// the drawer draws what its page said last.

import { useEffect, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { tableCalled } from '../called.ts';
import { detailsOf } from '../doctools.ts';
import { saidOf } from '../edited.ts';
import { narrowTo, openTab, projectName, trees } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { useFileEdited } from './filehead.tsx';
import { copy, copyLinkTo } from './pagehead.tsx';
import { DrawerTabs, saidTo } from './pagetop.tsx';
import { marksPublic } from './shared.tsx';
import { signs } from './signs.tsx';

/** What a document's page says of it to its drawer, as it is drawn. */
export interface DocLive {
  project: string;
  path: string;
  /** The document it is, and the library it is of, where it is one. */
  of: { library: Collection; record: string } | null;
  /** How many lines its text has. */
  textLines: number;
  /** Its history, where it has one: a library's document's page's History. */
  onHistory?: () => void;
  /** Whether it is seen as the page it would be published as, and what turns that on or off. */
  previewing: boolean;
  onPreview: () => void;
  /** What can be done with the file through the daemon (`useFileDoings` in `filehead.tsx`); each is there where it may be done. */
  duplicate?: () => void;
  saveCopy: () => void;
  remove?: () => void;
}

/** What each document's page said last of its document, by its tab. */
const { said: live, say, forget } = saidTo<DocLive>();

/** Lets go of what a document's page said, as the page goes. */
export const forgetDoc = forget;

/** Says what a document's page has of its document now, for its drawer to draw. */
export function sayDoc(of: string, now: DocLive): void {
  say(of, now);
}

/** The drawer of the Markdown file of no library its tab `of` shows: its Details. */
export function DocDrawer({ of }: { of: string }) {
  const now = live.value[of];
  if (!now) return <p class="faint">Reading the document</p>;
  return (
    <div class="record-tabs topic-drawer doc-drawer" data-doc={of} data-pane="details">
      <DrawerTabs panes={[{ id: 'details', name: 'Details', count: null }]} shown="details" label="Details" kind="doc" of={of} onChoose={() => {}} />
      <div class="doc-drawer-body" role="tabpanel" id={`doc-details-${of}`} aria-labelledby={`doc-pane-details-${of}`} aria-label="Details">
        <Details now={now} />
      </div>
    </div>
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
 * way to its history where it has one; and what can be done with it. Whether it is public is left to its properties
 * where they are above it (`publicAbove`).
 */
export function Details({ now, publicAbove = false }: { now: DocLive; publicAbove?: boolean }) {
  const { project, path, of, textLines } = now;
  const edited = useFileEdited(project, path, of?.record ?? null);
  // Said already, as a switch among its properties above (card 840): not said twice.
  const marks = of !== null && marksPublic(of.library) && !publicAbove;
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
        {rows.map(([what, says]) => (
          <div key={what} class="doc-detail">
            <dt class="faint" title={what}>{what}</dt>
            <dd>{what === 'Path' ? <code>{says}</code> : says}</dd>
          </div>
        ))}
      </dl>
      {now.onHistory && (
        <button type="button" class="ghost link doc-history" onClick={now.onHistory}>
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
