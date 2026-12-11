// What a page has of the file it is, where it is a document of a project's
// library (card 735): one page view draws a page of a wiki and a document
// alike (`topicpage.tsx`), its head, its editor that saves itself and is
// written by several at once, its Contents, its margin, its visuals and its
// drawer; a document has besides what a file has, here:
//
// - where it is, for its editor: the pictures pasted or dropped in it are
//   kept beside its file and written where the caret is, and its links to
//   other files of its project are read from where it is (`FileOfPage`);
// - at its head, Pictures where it uses any, Share where its library marks
//   documents public, Source (the Markdown as the file says it, written in
//   as a file is) and, while it is so, Preview (the page it would be
//   published as), and its address and pin, which are its file's;
// - its properties under its title, where its library declares any;
// - in its drawer's Details, its file: where, how big, when it was changed,
//   and what can be done with it.
//
// What it says is still its file: the page writes it through the page's own
// door (`PATCH /api/pages/<id>`), which writes the file, and the file read
// again is the page read again.

import { createContext } from 'preact';
import { useContext, useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { fileFrom, picturesUsed } from '../brought.ts';
import { CodeEditor, languageOf } from '../editor/editor.tsx';
import { documentAt } from '../library.ts';
import { openApart } from '../address.ts';
import { pageOfLink } from '../livepage.ts';
import { asOpened } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { collections, openTab } from '../store.ts';
import { savedSaid, SAVE_AFTER_MS } from '../topicsaving.ts';
import type { SaveState } from '../topicsaving.ts';
import { cannotKeep } from '../write/blocks.ts';
import { sourceTaking } from './bringing.tsx';
import type { DocLive } from './doctools.tsx';
import type { Anchor } from '../anchors.ts';
import type { OnWords } from '../anchored.ts';
import { useFileDoings } from './filehead.tsx';
import { useFileText } from './filetext.tsx';
import { PagePreview } from './file.tsx';
import { GalleryDialog } from './gallery.tsx';
import { LinkButton, PinButton, ShareButton } from './pagehead.tsx';
import { documentShare, marksPublic } from './shared.tsx';
import { SavedMark } from './topicheld.tsx';

/** The file a page is, where it is a library's document: its project, and where it is from the project's top. */
export interface FileOf {
  project: string;
  path: string;
}

/** The file the page being drawn is, for what is drawn inside it (its editor): nothing for a page of a wiki. */
export const FileOfPage = createContext<FileOf | null>(null);

/** The file the page being drawn is, where it is one. */
export function useFileOfPage(): FileOf | null {
  return useContext(FileOfPage);
}

/** How a document is shown: written in place as its page, as its source, or as the page it would be published as. */
export type Shown = 'write' | 'source' | 'page';

/**
 * A link in a document to another file of its project, written from where
 * the document is (`../web/index.html`), pressed: it opens that file, a
 * page as the page it is, run. Where the page's own address would have
 * the browser resolve it from somewhere else, it is resolved here from the
 * document. Pressed with a key held it is the browser's.
 *
 * A link to a project's page by its address (`/lifeos/run/web/weather.html`),
 * which is drawn run in a frame under a line that is only that link, its
 * words the frame's caption (card 1016), opens the page run in a tab, as the
 * frame's own Open in a tab does; with Ctrl or Cmd in a tab of the browser's
 * own, as an outside link does (`linksopen.ts`). Never left to whatever else
 * hears the press on its way out of the page, so it never looks pressable
 * and does nothing.
 */
export function followed(event: MouseEvent, project: string, path: string): void {
  if (event.button !== 0 || event.shiftKey || event.altKey) return;
  const link = (event.target as Element | null)?.closest?.('a[href]');
  if (!link || link.closest('.live-among')) return;
  const href = link.getAttribute('href') ?? '';
  const named = /^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith('/') ? pageOfLink(href, { project, document: path }, location.origin) : null;
  const apart = event.metaKey || event.ctrlKey;
  if (named) {
    event.preventDefault();
    event.stopPropagation();
    const page: Tab = { kind: 'livepage', project: named.project, path: named.path };
    return apart ? openApart(page) : openTab(page);
  }
  const file = apart ? null : fileFrom(path, href);
  if (!file) return;
  event.preventDefault();
  event.stopPropagation();
  openTab(asOpened({ kind: 'file', project, path: file }));
}

/**
 * Saving a file as it is written: `save` sends what is written now. What the top row says of it (`said`), what is
 * to be told of each key (`typed`), and what saves at once (`now`). Left, it saves what was typed: as its tab gives
 * way to another (the page is let go of), and as the window is hidden or closed, then as the page goes.
 */
export function useSavingItself(save: () => Promise<boolean>, kept: () => boolean, leaving: () => void) {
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

/** The library a document of `project` at `path` is of, and its record, as the project's tables are read: nothing for any other file. */
export function libraryOf(project: string, path: string): { library: Collection; record: string } | null {
  return documentAt(collections.value[project] ?? [], project, path);
}

/**
 * What a document's page has of its file: its text as the file says it (for its source, its preview, the pictures it
 * uses), how it is shown (kept by its tab), what can be done with it, and what its head and its drawer's Details say
 * of it. `of` is its library and record.
 */
export function useDocumentFile(file: FileOf, of: { library: Collection; record: string } | null, shown: Shown) {
  const { project, path } = file;
  const failed = useRef(false);
  const text = useFileText(project, path, (unsaved) => unsaved && failed.current);
  const saving = useSavingItself(text.save, text.kept, () => void api.writeFileLeaving(project, path, text.text));
  failed.current = saving.state === 'failed';
  const doings = useFileDoings(project, path, of, saving.now);
  const used = picturesUsed(text.text, path);
  const lines = text.text === '' ? 0 : text.text.split('\n').length - (text.text.endsWith('\n') ? 1 : 0);
  const unkept = cannotKeep(text.text);
  return { text, saving, doings, used, lines, unkept, shown: (shown === 'write' && unkept ? 'source' : shown) as Shown };
}

export type DocumentFile = ReturnType<typeof useDocumentFile>;

/** What a document's page offers at its head, after a page's own: its pictures, Share, Preview while it is so, Source, and (after Aa) its address and pin. */
export function DocumentTools({ file, of, doc, onShow, shares = true }: { file: FileOf; of: { library: Collection; record: string } | null; doc: DocumentFile; onShow: (shown: Shown) => void; shares?: boolean }) {
  const [gallery, setGallery] = useState(false);
  const { used, shown, unkept, saving } = doc;
  const share = shares && of && marksPublic(of.library) ? async () => documentShare(file.project, of.library, of.record, file.path, !(await saving.now())) : undefined;
  return (
    <>
      {used.length > 0 && (
        <button type="button" class="ghost doc-pictures" title="The pictures it uses, large, each opened as itself" onClick={() => setGallery(true)}>
          Pictures ({used.length})
        </button>
      )}
      {share && <ShareButton share={share} />}
      {shown === 'page' && (
        <button type="button" class="ghost doc-preview" aria-pressed="true" title="Seen as the page it would be published as: press to write in it again" onClick={() => onShow('write')}>
          Preview
        </button>
      )}
      <button
        type="button"
        class="ghost doc-source"
        aria-pressed={shown === 'source'}
        disabled={Boolean(unkept) && shown === 'source'}
        title={shown === 'source' ? 'Write in it as a page again' : 'Its Markdown, as the file says it'}
        onClick={() => onShow(shown === 'source' ? 'write' : 'source')}
      >
        Source
      </button>
      {gallery && used.length > 0 && <GalleryDialog project={file.project} pictures={used} title={`The pictures of ${file.path.split('/').pop() ?? file.path}`} onClose={() => setGallery(false)} />}
    </>
  );
}

/** Its address and its pin, which are its file's. */
export function DocumentPlace({ file }: { file: FileOf }) {
  const tab: Tab = { kind: 'file', ...file };
  return (
    <>
      <LinkButton tab={tab} />
      <PinButton tab={tab} />
    </>
  );
}

/**
 * A document seen as what it is beside its page: its source, the Markdown as the file says it, written in as a file
 * is and saved a second after typing stops; or the page it would be published as.
 */
export function DocumentSource({ file, doc, line, marked, onMark }: { file: FileOf; doc: DocumentFile; line?: number; marked?: OnWords[]; onMark?: (seqs: number[], anchor: Anchor) => void }) {
  const { text, saving, unkept, shown } = doc;
  const taking = useMemo(() => sourceTaking(file.project, file.path), [file.project, file.path]);
  if (text.saved === null) return <div class="empty">Opening {file.path}</div>;
  return (
    <div class="doc-body reading-column doc-source-body">
      {unkept && (
        <p class="doc-note muted">
          This document has {unkept}, which writing in blocks cannot keep as it is yet, so it is shown as its source.
        </p>
      )}
      <SavedMark said={saving.said} />
      {shown === 'page' ? (
        <PagePreview source={text.text} name={file.path.split('/').pop() ?? file.path} files={{ project: file.project, document: file.path }} />
      ) : (
        <CodeEditor
          value={text.text}
          language={languageOf(file.path)}
          line={line}
          onChange={(next) => {
            text.typed(next);
            saving.typed();
          }}
          onSave={() => void saving.now()}
          // What was said on a few of its words is marked in its source too, a mark pressed opening it in the drawer.
          marked={marked}
          onMark={onMark ? (seqs, anchor) => onMark(seqs, anchor) : undefined}
          taking={taking}
        />
      )}
    </div>
  );
}

/** What a document's drawer says of its file in Details, after its page's own. */
export function documentLive(file: FileOf, of: { library: Collection; record: string } | null, doc: DocumentFile, onShow: (shown: Shown) => void, onHistory: () => void): DocLive {
  return {
    project: file.project,
    path: file.path,
    of,
    textLines: doc.lines,
    onHistory,
    previewing: doc.shown === 'page',
    onPreview: () => onShow(doc.shown === 'page' ? 'write' : 'page'),
    duplicate: doc.doings.may ? () => void doc.doings.duplicate() : undefined,
    saveCopy: () => void doc.saving.now().then(doc.doings.save),
    remove: doc.doings.may ? doc.doings.ask : undefined,
  };
}
