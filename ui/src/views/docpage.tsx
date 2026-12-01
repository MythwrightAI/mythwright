// A document of a project (a Markdown file, of one of its libraries or not)
// as a page of its own, with the interface a page of a wiki has
// (`topicpage.tsx`, through `pagetop.tsx`):
//
// - Its top row: where it is at the left (its project, each folder, and its
//   name, the page's heading), and how saving stands beside that; at the
//   right what the page offers, words after words (Pictures where it has
//   any, Share where its library marks documents public, Source) and icons
//   after icons (Aa, its address, its pin), ending in the gear.
// - The gear opens the drawer with Details, Comments and History
//   (`doctools.tsx`); a document of no library has Details alone.
// - It is written in place, always, in the block editor (`Writer`), with no
//   mode to choose and nothing to press to keep it: what is typed is saved
//   a second after typing stops (`SAVE_AFTER_MS`, as a topic's documents
//   are), at once on Ctrl or Cmd and S, and as the page is left (another
//   tab shown, the window hidden or closed). The file is saved as any file
//   of a project is (`api.writeFile`): a document has no revisions or
//   sittings of a topic, and what another program wrote meanwhile is said,
//   not put together.
// - Its source, the Markdown as the file says it, is an explicit choice: the
//   quiet Source at its top row, pressed again to go back. Seen as the page
//   it would be published as is a line of Details (Preview as published),
//   and Preview at the top row while it is so.
// - What was said on a few of its words is marked where they are, its card
//   in the margin beside them where there is room (`useThreads`), and in
//   the drawer's Comments where there is not.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { picturesUsed } from '../brought.ts';
import { fileFrom } from '../brought.ts';
import { CodeEditor, languageOf } from '../editor/editor.tsx';
import { documentAt } from '../library.ts';
import { asOpened } from '../tab.ts';
import { active, collections, drawer, hints, openTab, select, takeHint } from '../store.ts';
import { goneBy } from '../drawerkept.ts';
import { api } from '../api.ts';
import { cannotKeep } from '../write/blocks.ts';
import { Writer } from '../write/writer.tsx';
import { savedSaid, SAVE_AFTER_MS } from '../topicsaving.ts';
import type { SaveState } from '../topicsaving.ts';
import { gearSaid, tabOf } from '../doctools.ts';
import type { DocTab } from '../doctools.ts';
import { Empty } from '../ui.tsx';
import type { Thread } from '../anchored.ts';
import { useThreads } from './anchored.tsx';
import { commentBegun } from './comments.tsx';
import { Appearance } from './appearance.tsx';
import { DocProps } from './docprops.tsx';
import { besideDocument, sourceTaking } from './bringing.tsx';
import { GalleryDialog } from './gallery.tsx';
import { KeptFile } from './shownfile.tsx';
import { DocDrawer, sayDoc } from './doctools.tsx';
import { useFileDoings } from './filehead.tsx';
import { useFileText } from './filetext.tsx';
import { LinkButton, PinButton, ShareButton } from './pagehead.tsx';
import { DrawerGear, openPageDrawer, pageOfDrawer, PageTop, useDrawerGoesWith } from './pagetop.tsx';
import { documentShare, marksPublic } from './shared.tsx';
import { useKept } from './returned.tsx';
import { SavedMark } from './topicheld.tsx';
import { Crumbs, PagePreview } from './file.tsx';

/** How a document is shown: written in place, as its source, or as the page it would be published as. */
type Shown = 'write' | 'source' | 'page';

/**
 * A link in a document to another file of its project, written from where
 * the document is (`../web/index.html`), pressed: it opens that file, a
 * page as the page it is, run. Where the page's own address would have
 * the browser resolve it from somewhere else, it is resolved here from the
 * document. Pressed with a key held it is the browser's.
 */
function followed(event: MouseEvent, project: string, path: string): void {
  if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  const link = (event.target as Element | null)?.closest?.('a[href]');
  if (!link || link.closest('.live-among')) return;
  const file = fileFrom(path, link.getAttribute('href') ?? '');
  if (!file) return;
  event.preventDefault();
  event.stopPropagation();
  openTab(asOpened({ kind: 'file', project, path: file }));
}

/**
 * Saving a document as it is written: `save` sends what is written now. What the top row says of it (`said`), what is
 * to be told of each key (`typed`), and what saves at once (`now`). Left, it saves what was typed: as its tab gives
 * way to another (the page is let go of), and as the window is hidden or closed, then as the page goes.
 */
function useSavingItself(save: () => Promise<boolean>, kept: () => boolean, leaving: () => void) {
  const [state, setState] = useState<SaveState>('saved');
  const [ever, setEver] = useState(false);
  const timer = useRef(0);
  const now = async (): Promise<boolean> => {
    window.clearTimeout(timer.current);
    if (kept()) {
      setState('saved');
      return true;
    }
    setState('saving');
    setEver(true);
    const done = await save();
    setState(!done ? 'failed' : kept() ? 'saved' : 'waiting');
    return done;
  };
  const typed = () => {
    setState('waiting');
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => void now(), SAVE_AFTER_MS);
  };
  const latest = useRef({ now, leaving, kept });
  latest.current = { now, leaving, kept };
  useEffect(() => {
    const hidden = () => document.visibilityState === 'hidden' && !latest.current.kept() && void latest.current.now();
    const gone = () => !latest.current.kept() && latest.current.leaving();
    document.addEventListener('visibilitychange', hidden);
    window.addEventListener('pagehide', gone);
    return () => {
      document.removeEventListener('visibilitychange', hidden);
      window.removeEventListener('pagehide', gone);
      window.clearTimeout(timer.current);
      if (!latest.current.kept()) void latest.current.now();
    };
  }, []);
  return { said: savedSaid([state], ever), state, typed, now };
}

export function DocPage({ project, path }: { project: string; path: string }) {
  // Whether a save failed: only then is what is not saved said to the rest of the page (the tab's mark, what is asked before it is left).
  const failed = useRef(false);
  const file = useFileText(project, path, (unsaved) => unsaved && failed.current);
  const saving = useSavingItself(file.save, file.kept, () => void api.writeFileLeaving(project, path, file.text));
  failed.current = saving.state === 'failed';
  const { text, tab } = file;
  const [line, setLine] = useState<number | undefined>(undefined);
  // How it is shown, kept by the tab: it opens written in place.
  const [chosen, setChosen] = useKept<Shown>('doc.shown', 'write');
  // Its drawer's tab, and a mark's comments opened there: the tab's.
  const [pane, setPane] = useKept<DocTab>('doc.pane', 'details');
  const [aside, setAside] = useKept<Thread | null>('doc.thread', null);
  // Which document of which library it is, where it is one: what was said on it is that record's.
  const of = documentAt(collections.value[project] ?? [], project, path);
  const open = pageOfDrawer(drawer.value) === tab;
  useDrawerGoesWith(tab);
  const openAt = (at: DocTab) => {
    setPane(at);
    if (open) return;
    // A drawer is the tab's it is opened beside: where it is asked for from another group (the mark on the document's
    // line in a library shown beside it), the document's own tab is shown first, so that the drawer goes with it.
    if (active.peek() !== tab) select(tab);
    openPageDrawer(tab, { title: path.split('/').pop() ?? path, body: () => <DocDrawer key={tab} of={tab} />, gone: goneBy(() => api.fileThere(project, path)) });
  };
  // How many times its comments were asked for by name (the mark on a document's line in its library, a block's
  // Comment): the drawer opens on them, and the line one is added by has the keyboard. As it is opened, and again
  // while it is already showing, when the asking is taken as it is given.
  const [asked, setAsked] = useState(0);
  const askComments = () => {
    setAside(null);
    openAt('comments');
    setAsked((times) => times + 1);
  };
  // Comments are asked for once it is known to be a document of a library, which its library's being read says.
  useEffect(() => {
    const hint = hints.peek()[tab];
    setLine(hint?.line);
    setAsked(0);
    if (hint && !hint.comments) takeHint(tab);
  }, [tab]);
  const again = hints.value[tab]?.comments === true;
  useEffect(() => {
    if (again && of && takeHint(tab)) askComments();
  }, [again, of !== null]);

  const unkept = cannotKeep(text);
  const shown: Shown = chosen === 'write' && unkept ? 'source' : chosen;
  // What was said on a few of its words: marked where they are, opened from there, in the drawer where the margin has no room.
  const showing = open && tabOf(pane, of !== null) === 'comments' ? aside : null;
  const threads = useThreads(of?.record ?? null, text, shown, {
    thread: showing,
    show: (thread) => {
      setAside(thread);
      openAt('comments');
    },
  });
  // What is pasted or dropped in it is kept beside it, and written where the caret is (`brought.ts`).
  const pictures = useMemo(() => besideDocument(project, path), [project, path]);
  const taking = useMemo(() => sourceTaking(project, path), [project, path]);
  // The pictures it uses, which open as a gallery of their own.
  const used = picturesUsed(text, path);
  const [gallery, setGallery] = useState(false);
  const doings = useFileDoings(project, path, of, saving.now);
  const lines = text === '' ? 0 : text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
  const typed = (next: string) => {
    file.typed(next);
    saving.typed();
  };
  // What it has said to its drawer, as it is drawn.
  useEffect(() => {
    sayDoc(tab, {
      project,
      path,
      of,
      lines: threads.lines,
      textLines: lines,
      pane: tabOf(pane, of !== null),
      choose: (next) => {
        setPane(next);
        setAside(null);
      },
      asked,
      thread: showing,
      threadAsked: threads.asked,
      onCloseThread: () => setAside(null),
      isFound: threads.isFound,
      previewing: shown === 'page',
      onPreview: () => setChosen(shown === 'page' ? 'write' : 'page'),
      duplicate: doings.may ? () => void doings.duplicate() : undefined,
      saveCopy: () => void saving.now().then(doings.save),
      remove: doings.may ? doings.ask : undefined,
    });
  });

  // What turned out not to be text, or too large to read as text, is a file to keep a copy of.
  const { missing } = file;
  if (missing.endsWith('is not text') || missing.includes('too large to open here')) {
    const why = missing.endsWith('is not text') ? 'This file is not text, so there is nothing to read here: download it to open it.' : 'This file is too large to read here: download it to open it.';
    return <KeptFile project={project} path={path} head={<div class="view-head"><Crumbs project={project} path={path} /></div>} why={why} />;
  }
  if (missing) return <Empty title="This file cannot be opened">{missing}</Empty>;
  if (file.saved === null) return <div class="empty">Opening {path}</div>;

  // What it is shared by, as it is saved: the mark is written into the file, so what is typed is saved first.
  const share = of && marksPublic(of.library) ? async () => documentShare(project, of.library, of.record, path, !(await saving.now())) : undefined;
  const label = gearSaid(of !== null);
  return (
    <div class="split doc-page">
      <PageTop
        class="doc-top"
        where={
          <div class="doc-where">
            <Crumbs project={project} path={path} />
            <SavedMark said={saving.said} />
          </div>
        }
      >
        {used.length > 0 && (
          <button type="button" class="ghost doc-pictures" title="The pictures it uses, large, each opened as itself" onClick={() => setGallery(true)}>
            Pictures ({used.length})
          </button>
        )}
        {share && <ShareButton share={share} />}
        {shown === 'page' && (
          <button type="button" class="ghost doc-preview" aria-pressed="true" title="Seen as the page it would be published as: press to write in it again" onClick={() => setChosen('write')}>
            Preview
          </button>
        )}
        <button
          type="button"
          class="ghost doc-source"
          aria-pressed={shown === 'source'}
          disabled={Boolean(unkept) && shown === 'source'}
          title={shown === 'source' ? 'Write in it as a page again' : 'Its Markdown, as the file says it'}
          onClick={() => setChosen(shown === 'source' ? 'write' : 'source')}
        >
          Source
        </button>
        <Appearance />
        <LinkButton tab={{ kind: 'file', project, path }} />
        <PinButton tab={{ kind: 'file', project, path }} />
        <DrawerGear open={open} label={label} onPress={() => (open ? (drawer.value = null) : openAt(pane))} />
      </PageTop>
      <div class="doc-with">
        <div class="doc-body reading-column" onClickCapture={(event) => followed(event, project, path)}>
          {unkept && (
            <p class="doc-note muted">
              This document has {unkept}, which writing in blocks cannot keep as it is yet, so it is shown as its source.
            </p>
          )}
          {/* Its properties at its top, where it is a document of a library that declares any (`docprops.tsx`). */}
          {shown === 'write' && of && <DocProps project={project} library={of.library} record={of.record} dirty={!file.kept()} />}
          {shown === 'write' ? (
            <Writer
              key={`${project}:${path}:${file.loaded}`}
              markdown={text}
              onChange={typed}
              onSave={() => void saving.now()}
              elsewhere={of !== null && asked > 0}
              onComment={of ? (begun) => commentBegun(of.record, begun, askComments) : undefined}
              marked={threads.marked}
              onBegin={of ? threads.begin : undefined}
              onOpen={threads.open}
              beside={threads.beside}
              opened={threads.opened}
              onMargined={threads.setMargined}
              picturing={pictures}
              pages={{ project, document: path, where: tab }}
              running={tab}
            />
          ) : shown === 'page' ? (
            <PagePreview source={text} name={path.split('/').pop() ?? path} files={{ project, document: path }} />
          ) : (
            <CodeEditor
              value={text}
              language={languageOf(path)}
              line={line}
              onChange={typed}
              onSave={() => void saving.now()}
              marked={of ? threads.marked : undefined}
              opened={threads.opened}
              onMark={(seqs, anchor) => threads.open(seqs, anchor, { top: 0, margin: null })}
              taking={taking}
            />
          )}
        </div>
        {gallery && used.length > 0 && <GalleryDialog project={project} pictures={used} title={`The pictures of ${path.split('/').pop() ?? path}`} onClose={() => setGallery(false)} />}
      </div>
      {doings.asked}
    </div>
  );
}
