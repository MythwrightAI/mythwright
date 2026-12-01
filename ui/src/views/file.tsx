// A file in a project. A document opens to be written in, a picture as
// the picture it is, a 3D model as the model it is, and anything else (a text from before among it)
// to be read: coloured, numbered, and not changed until Edit is chosen.
//
// A file that is a document of one of its project's libraries has a panel
// beside its text, opened from the speech bubble at the end of its head's
// row: what was said on it, with a line to add a comment, what it is, and
// what happened to it (`doctools.tsx`). Any other file has none of it.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, projectFileUrl } from '../api.ts';
import { fileFrom, picturesUsed, shownOf } from '../brought.ts';
import type { Filed } from '../write/pictured.ts';
import { CodeEditor, languageOf } from '../editor/editor.tsx';
import { documentAt } from '../library.ts';
import { asOpened } from '../tab.ts';
import { attempt, collections, draftOf, fileVersions, hints, keepDraft, openFolder, openTab, projectName, takeHint, toast, trees } from '../store.ts';
import { Empty, Pills } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { cannotKeep } from '../write/blocks.ts';
import { Writer } from '../write/writer.tsx';
import { useThreads } from './anchored.tsx';
import type { Thread } from '../anchored.ts';
import { commentBegun } from './comments.tsx';
import { comments } from '../journey.ts';
import { tabOf, toolSaid } from '../doctools.ts';
import type { DocTab } from '../doctools.ts';
import { besideStyle, DOC_SLIDES, DocTools } from './doctools.tsx';
import { FileActs } from './filehead.tsx';
import { signs } from './signs.tsx';
import { useSlid } from './toolsslide.ts';
import { Titled } from './pagehead.tsx';
import { useKept } from './returned.tsx';
import { Appearance } from './appearance.tsx';
import { DocProps } from './docprops.tsx';
import { besideDocument, sourceTaking } from './bringing.tsx';
import { GalleryDialog } from './gallery.tsx';
import { KeptFile, PdfFile, PictureFile, PlayedFile } from './shownfile.tsx';
import { ModelFile } from './modelview.tsx';
import { offerTry } from './tryrows.ts';

export function FileView({ project, path }: { project: string; path: string }) {
  // What is not text is shown as itself, by what its name says; what may be text is opened to find out.
  const shown = shownOf(path);
  const head = <FileHead project={project} path={path} />;
  if (shown === 'picture') return <PictureFile project={project} path={path} head={head} />;
  if (shown === 'pdf') return <PdfFile project={project} path={path} head={head} />;
  if (shown === 'model') return <ModelFile project={project} path={path} head={head} />;
  if (shown === 'video' || shown === 'sound') return <PlayedFile project={project} path={path} head={head} video={shown === 'video'} />;
  if (shown === 'file') return <KeptFile project={project} path={path} head={head} />;
  return <TextFile project={project} path={path} />;
}

/** Where the factory keeps a project's own files, as a path of the project's. */
const PLACE = '@blueprints';

/**
 * Where a file is: its project and each folder down to it, each of which
 * opens the project's page there. One of those the factory kept for the
 * project (`@blueprints/`, its own words and its texts from before) is in no folder of
 * the project's, and the folders under it are only said.
 */
export function Crumbs({ project, path }: { project: string; path: string }) {
  const parts = path.split('/');
  const name = parts.pop() ?? path;
  const kept = parts[0] === PLACE;
  return (
    <span class="crumbs truncate">
      <button class="ghost link" onClick={() => openFolder(project, '')}>
        {projectName(project)}
      </button>
      {kept && (
        <span>
          {' / '}
          <span title="Where the factory keeps the project's own files">The factory's own</span>
          {parts.slice(1).map((part, index) => (
            <span key={index}>{` / ${part}`}</span>
          ))}
        </span>
      )}
      {!kept && parts.map((part, index) => (
        <span key={index}>
          {' / '}
          <button class="ghost link" onClick={() => openFolder(project, parts.slice(0, index + 1).join('/'))}>
            {part}
          </button>
        </span>
      ))}
      {' / '}
      {/* The file's name is the heading of its view, though it reads as the end of a path. */}
      <h1>{name}</h1>
    </span>
  );
}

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

function sizeOf(project: string, path: string): string {
  const entry = (trees.value[project] ?? []).find((one) => one.path === path);
  return entry ? fileSize(entry.size) : '';
}

/** The head of a file that is not text: where it is, how large, and what can be done with it. */
function FileHead({ project, path }: { project: string; path: string }) {
  return (
    <div class="view-head">
      <Titled>
        <Crumbs project={project} path={path} />
        <span class="faint">{sizeOf(project, path)}</span>
      </Titled>
      <span class="grow" />
      <FileActs project={project} path={path} />
    </div>
  );
}

function TextFile({ project, path }: { project: string; path: string }) {
  // What was read, and what is written, are shown at once when its tab shows again, and read again behind.
  const [saved, setSaved] = useKept<string | null>('file.saved', null);
  const [text, setText] = useKept('file.text', '');
  const [missing, setMissing] = useState('');
  const [line, setLine] = useState<number | undefined>(undefined);
  const version = fileVersions.value[`${project}:${path}`] ?? 0;
  const tab = `file:${project}:${path}`;
  const latest = useRef({ text, saved });
  latest.current = { text, saved };

  // Read the file when it is opened, and again when it is said to have
  // changed. What is then done depends on what is on disk and what is here.
  useEffect(() => {
    let stale = false;
    api
      .readFile(project, path)
      .then((content) => {
        if (stale) return;
        const { text: mine, saved: was } = latest.current;
        // It reads the same as before: nothing changed for whoever is in the
        // middle of it, so nothing is redrawn.
        if (content === was) return;
        if (was !== null && mine !== was) {
          // There are edits here. If the disk now says exactly what is
          // here, that was this view's own save arriving as news.
          if (content === mine) setSaved(content);
          else toast(`${path} changed on disk while you were editing it. Saving will overwrite that.`, true);
          return;
        }
        // Opened again after being put away with edits in it: they come back.
        const draft = was === null ? draftOf(tab) : undefined;
        const kept = draft && draft.text !== content ? draft : null;
        if (kept && kept.base !== content) {
          toast(`${path} changed on disk since you edited it. Saving will overwrite that.`, true);
        }
        setSaved(content);
        setText(kept ? kept.text : content);
        setMissing('');
        setLoaded((count) => count + 1);
      })
      .catch((err) => !stale && setMissing(err instanceof Error ? err.message : String(err)));
    return () => {
      stale = true;
    };
  }, [project, path, version]);

  // The panel beside a document: whether it is open, which tab shows, and a mark's comments opened in it. The tab's.
  const [tools, setTools] = useKept('doc.tools', false);
  const [toolTab, setToolTab] = useKept<DocTab>('doc.tools.tab', 'comments');
  const [aside, setAside] = useKept<Thread | null>('doc.tools.thread', null);
  // How many times its comments were asked for by name (the mark on a
  // document's line in its library, a block's Comment): the panel opens on
  // them, and the line one is added by has the keyboard. As it is opened,
  // and again while it is already showing, when the asking is taken as it is given.
  const [asked, setAsked] = useState(0);
  const askComments = () => {
    setTools(true);
    setToolTab('comments');
    setAside(null);
    setAsked((times) => times + 1);
  };
  useEffect(() => {
    const hint = takeHint(tab);
    setLine(hint?.line);
    setAsked(0);
    if (hint?.comments) askComments();
  }, [tab]);
  const again = hints.value[tab]?.comments === true;
  useEffect(() => {
    if (again && takeHint(tab)) askComments();
  }, [again]);

  const [mode, setMode] = useState<Mode>(rememberedMode);
  const [editing, setEditing] = useKept('file.editing', false);
  // How many times the file has been read with something new in it. The
  // block editor is given the text once; a new reading is a new editor.
  const [loaded, setLoaded] = useKept('file.loaded', 0);
  const dirty = saved !== null && text !== saved;
  // Edits are kept outside this view: it is only on the page while its tab
  // is showing, and they must outlive it. The whole page then knows of them
  // too, so nothing reloads it over them.
  useEffect(() => {
    if (saved !== null) keepDraft(tab, text !== saved ? { text, base: saved } : null);
  }, [tab, text, saved]);
  // What the editor says is kept at once, and not only when the page is
  // next drawn: whoever asks a moment later (a save, a laying out) has
  // every key that was pressed before it asked.
  const typed = (next: string) => {
    latest.current = { ...latest.current, text: next };
    setText(next);
  };
  const save = async (): Promise<boolean> => {
    const content = latest.current.text;
    // Nothing to write: asked for by something that saves first, as applying does.
    if (content === latest.current.saved) return true;
    const done = await attempt(() => api.writeFile(project, path, content));
    if (done === undefined) return false;
    latest.current = { ...latest.current, saved: content };
    setSaved(content);
    // A file under the name of what ships says where it stands now that it is saved: in use, or why not.
    const stands = (done as { stands?: { said: string; in_use: boolean } } | null)?.stands;
    if (stands) toast(stands.said, !stands.in_use);
    return true;
  };

  // A document (a Markdown file) can be written as blocks, read as the file
  // it is, or seen as the page it would be published as.
  const document = /\.(md|markdown)$/i.test(path);
  const unkept = document ? cannotKeep(text) : null;
  const shown: Mode = !document ? 'source' : mode === 'write' && unkept ? 'source' : mode;
  // Which document of which library it is, where it is one: what was said on it is that record's.
  const of = document ? documentAt(collections.value[project] ?? [], project, path) : null;
  // What was said on a few of its words: marked where they are, opened from there, in the panel where the margin has no room.
  const showing = tools && tabOf(toolTab) === 'comments' ? aside : null;
  const threads = useThreads(of?.record ?? null, text, shown, {
    thread: showing,
    show: (thread) => {
      setTools(true);
      setToolTab('comments');
      setAside(thread);
    },
  });
  const beside = of !== null && tools;
  // Coming in, it slides into the room it takes; going, a copy of it slides out over the room it gave back (`toolsslide.ts`).
  const slid = useSlid(beside, DOC_SLIDES);
  const said = of && threads.lines ? comments(threads.lines).length : 0;
  // What is pasted or dropped in a document is kept beside it, and written where the caret is (`brought.ts`).
  const pictures = useMemo(() => (document ? besideDocument(project, path) : undefined), [document, project, path]);
  const taking = useMemo(() => sourceTaking(project, path), [project, path]);
  // The pictures it uses, which open as a gallery of their own.
  const used = document ? picturesUsed(text, path) : [];
  const [gallery, setGallery] = useState(false);

  // What turned out not to be text, or too large to read as text, is a file to keep a copy of.
  if (missing.endsWith('is not text') || missing.includes('too large to open here')) {
    const why = missing.endsWith('is not text') ? 'This file is not text, so there is nothing to read here: download it to open it.' : 'This file is too large to read here: download it to open it.';
    return <KeptFile project={project} path={path} head={<FileHead project={project} path={path} />} why={why} />;
  }
  if (missing) return <Empty title="This file cannot be opened">{missing}</Empty>;
  if (saved === null) return <div class="empty">Opening {path}</div>;

  const crumb = <Crumbs project={project} path={path} />;
  // Anything else is read first. It is changed only once Edit is chosen, or
  // when it was left with changes in it that have not been saved.
  const reading = !document && !editing && !dirty;
  const lines = text === '' ? 0 : text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
  const choose = (next: Mode) => {
    setMode(next);
    try {
      localStorage.setItem(DOC_MODE, next);
    } catch {
      /* not remembered */
    }
  };
  return (
    <div class="split">
      <div class="view-head">
        <Titled>
          {crumb}
          {document ? (
            <Pills
              value={shown}
              options={[
                ['write', 'Write'],
                ['source', 'Source'],
                ['page', 'Page'],
              ]}
              onChange={choose}
            />
          ) : (
            <Pills
              value={reading ? 'view' : 'edit'}
              options={[
                ['view', 'View'],
                ['edit', 'Edit'],
              ]}
              onChange={(next) => (next === 'view' && dirty ? toast('Save it first, or it would be read with changes nobody saved.', true) : setEditing(next === 'edit'))}
            />
          )}
          {dirty && <span class="faint">unsaved</span>}
          <span class="faint">
            {lines === 1 ? '1 line' : `${lines} lines`}
            {sizeOf(project, path) && ` · ${sizeOf(project, path)}`}
          </span>
        </Titled>
        <span class="grow" />
        {!reading && (
          <button disabled={!dirty} onClick={() => void save()}>
            Save
          </button>
        )}
        {used.length > 0 && (
          <button type="button" class="ghost doc-pictures" title="The pictures it uses, large, each opened as itself" onClick={() => setGallery(true)}>
            Pictures ({used.length})
          </button>
        )}
        {document && <Appearance />}
        {/* What has happened to it and what was said on it, where it is a document, is its History: a line of its gear. */}
        <FileActs
          project={project}
          path={path}
          of={of}
          text
          dirty={dirty}
          onHistory={
            of
              ? () => {
                  setTools(true);
                  setToolTab('history');
                }
              : undefined
          }
          tool={of ? { label: toolSaid(said), title: tools ? 'Put away its comments, details and history' : 'Its comments, details and history, beside it', mark: signs.chat(), count: said, pressed: tools, onPress: () => {
                    // Opened by its own button it is every comment, and no mark's.
                    setAside(null);
                    setTools(!tools);
                  } } : undefined}
        />
      </div>
      <div class="doc-with" ref={slid.box} style={besideStyle(beside)}>
      <div class="doc-body reading-column" onClickCapture={document ? (event) => followed(event, project, path) : undefined}>
        {document && mode === 'write' && unkept && (
          <p class="doc-note muted">
            This document has {unkept}, which writing in blocks cannot keep as it is yet, so it is shown as its source.
          </p>
        )}
        {/* Its properties at its top, where it is a document of a library that declares any (`docprops.tsx`). */}
        {shown === 'write' && of && <DocProps project={project} library={of.library} record={of.record} dirty={dirty} />}
        {shown === 'write' ? (
          <Writer
            key={`${project}:${path}:${loaded}`}
            markdown={text}
            onChange={typed}
            onSave={() => void save()}
            elsewhere={of !== null && asked > 0}
            onComment={of ? (begun) => commentBegun(of.record, begun, askComments) : undefined}
            marked={threads.marked}
            onBegin={of ? threads.begin : undefined}
            onOpen={threads.open}
            beside={threads.beside}
            opened={threads.opened}
            onMargined={threads.setMargined}
            picturing={pictures}
            pages={document ? { project, document: path, where: `file:${project}:${path}` } : undefined}
            running={document ? `file:${project}:${path}` : undefined}
          />
        ) : shown === 'page' ? (
          <PagePreview source={text} name={path.split('/').pop() ?? path} files={{ project, document: path }} />
        ) : (
          <CodeEditor
            value={text}
            language={languageOf(path)}
            readOnly={reading}
            line={line}
            onChange={typed}
            onSave={() => void save()}
            marked={of ? threads.marked : undefined}
            opened={threads.opened}
            onMark={(seqs, anchor) => threads.open(seqs, anchor, { top: 0, margin: null })}
            taking={document ? taking : undefined}
          />
        )}
      </div>
      {gallery && used.length > 0 && <GalleryDialog project={project} pictures={used} title={`The pictures of ${path.split('/').pop() ?? path}`} onClose={() => setGallery(false)} />}
      {beside && of && (
        <DocTools
          project={project}
          path={path}
          of={of}
          lines={threads.lines}
          textLines={lines}
          tab={tabOf(toolTab)}
          onTab={(next) => {
            setToolTab(next);
            setAside(null);
          }}
          onAway={() => setTools(false)}
          coming={slid.coming}
          asked={asked}
          thread={showing}
          threadAsked={threads.asked}
          onCloseThread={() => setAside(null)}
          isFound={threads.isFound}
        />
      )}
      </div>
    </div>
  );
}

type Mode = 'write' | 'source' | 'page';
const DOC_MODE = 'client.document';

function rememberedMode(): Mode {
  try {
    const saved = localStorage.getItem(DOC_MODE);
    return saved === 'source' || saved === 'page' ? saved : 'write';
  } catch {
    return 'write';
  }
}

/**
 * A document as the page it would be published as. The daemon builds it,
 * with the code that publishing uses, so this is that page and not a
 * likeness of it. It is shown boxed off: nothing in it can run or reach
 * the client around it.
 */
export function PagePreview({ source, name, whole, onLink, files }: { source: string; name: string; whole?: boolean; onLink?: (href: string) => void; files?: Filed }) {
  const [html, setHtml] = useKept<string | null>(`page:${name}`, null);
  const [trouble, setTrouble] = useState('');
  useEffect(() => {
    let stale = false;
    api
      .pagePreview(source, name)
      .then((page) => !stale && setHtml(page))
      .catch((err) => !stale && setTrouble(err instanceof Error ? err.message : String(err)));
    return () => {
      stale = true;
    };
  }, [source, name]);
  if (trouble) return <Empty title="The page could not be built">{trouble}</Empty>;
  if (html === null) return <div class="empty">Building the page</div>;
  if (whole) return <WholePage html={html} name={name} onLink={onLink} />;
  // A document's pictures beside it are the project's files, read as the client reads them: the frame is of the
  // client's origin for that, and runs nothing (it allows no script, and the page says so itself too).
  // A route it writes down is given Try (`tryrows.ts`), which the client hears pressed as it would a link.
  if (files) return <iframe class="page-frame" title={`${name} as a page`} sandbox="allow-same-origin" srcdoc={inert(framed(withFiles(html, files)))} onLoad={(event) => offerTry(event.currentTarget)} />;
  return <iframe class="page-frame" title={`${name} as a page`} sandbox="" srcdoc={framed(html)} />;
}

/** A page whose pictures name files beside its document, each led to that file as the daemon hands it over. */
function withFiles(html: string, files: Filed): string {
  const page = new DOMParser().parseFromString(html, 'text/html');
  let led = false;
  for (const img of page.querySelectorAll('img[src]')) {
    const file = fileFrom(files.document, img.getAttribute('src') ?? '');
    if (!file) continue;
    img.setAttribute('src', projectFileUrl(files.project, file));
    led = true;
  }
  return led ? `<!doctype html>${page.documentElement.outerHTML}` : html;
}

/**
 * Said in a page shown in a tab, where it scrolls in its frame: room for a
 * scrollbar at each side, as the block editor keeps, and as thin a
 * scrollbar as the client's, so that its column stands where the written
 * one does. Nothing of the page as it is published is changed.
 */
const FRAMED = '<style>html { scrollbar-gutter: stable both-edges; scrollbar-width: thin; }</style>';
const framed = (html: string) => (html.includes('<head>') ? html.replace('<head>', `<head>${FRAMED}`) : FRAMED + html);

/** Said in the page itself, ahead of anything it holds: nothing in it runs, whatever its frame allows. */
const INERT = `<meta http-equiv="Content-Security-Policy" content="script-src 'none'; object-src 'none'; form-action 'none'; base-uri 'none'">`;

/** A page told first that nothing in it runs. */
const inert = (html: string) => (html.includes('<head>') ? html.replace('<head>', `<head>${INERT}`) : INERT + html);

/** A part of a page shown whole that is to be brought into view, by its id (the page's head where it names none), and which asking that is: each is answered once. */
export interface Shows {
  at: string;
  asked: number;
}

/**
 * A page shown whole, as tall as it is, so that what scrolls is the page
 * it is on and not a box within it. Its frame lets the client measure it
 * and nothing more: no script runs in it (the frame allows none, and the
 * page is told so itself as well), and a link in it is the client's to
 * follow, never the frame's.
 */
export function WholePage({ html, name, onLink, shows }: { html: string; name: string; onLink?: (href: string) => void; shows?: Shows | null }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const [height, setHeight] = useState(240);
  // Whether the page has been measured, and which asking was last brought into view.
  const [measured, setMeasured] = useState(false);
  const brought = useRef(0);
  const inertly = inert(html);
  useEffect(() => {
    const box = frame.current;
    if (!box) return;
    let watching: ResizeObserver | null = null;
    const fit = () => {
      const page = box.contentDocument?.documentElement;
      if (!page) return;
      setHeight(Math.ceil(page.getBoundingClientRect().height));
      setMeasured(true);
    };
    const follow = (event: MouseEvent) => {
      const link = (event.target as Element | null)?.closest?.('a[href]');
      if (!link) return;
      // Never the frame's to follow: it would leave the page for whatever the link names.
      event.preventDefault();
      const href = link.getAttribute('href') ?? '';
      if (href.startsWith('#')) box.contentDocument?.getElementById(decodeURIComponent(href.slice(1)))?.scrollIntoView({ block: 'start' });
      else if (/^https?:\/\//i.test(href)) window.open(href, '_blank', 'noopener');
      else if (!/^[a-z][a-z0-9+.-]*:/i.test(href)) onLink?.(href);
    };
    const ready = () => {
      // A frame that is between two documents has one with nothing in it
      // yet; its `load` comes when there is, and this is asked again then.
      const inside = box.contentDocument;
      const whole = inside?.documentElement;
      if (!inside || !whole) return;
      inside.addEventListener('click', follow);
      offerTry(box);
      watching?.disconnect();
      watching = new ResizeObserver(fit);
      watching.observe(whole);
      fit();
    };
    box.addEventListener('load', ready);
    ready();
    return () => {
      box.removeEventListener('load', ready);
      watching?.disconnect();
    };
  }, [inertly]);
  // Once the frame is as tall as its page, and once for each asking: before that the part is not yet where it will be.
  useEffect(() => {
    const box = frame.current;
    if (!shows || !measured || !box || brought.current === shows.asked) return;
    brought.current = shows.asked;
    (shows.at ? (box.contentDocument?.getElementById(shows.at) ?? box) : box).scrollIntoView({ block: 'start' });
  }, [shows?.asked, measured, height]);
  // `allow-same-origin` and nothing else: the client may read how tall the
  // page is. It must never be joined by `allow-scripts`, which together
  // would make whatever a document holds a script of the client's own.
  return <iframe ref={frame} class="page-frame whole" title={`${name} as a page`} sandbox="allow-same-origin" scrolling="no" style={{ height: `${height}px` }} srcdoc={inertly} />;
}
