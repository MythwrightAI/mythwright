// A file in a project. A document (a Markdown file) opens to be written
// in place, as a page of a wiki is (`docpage.tsx`), a picture as the
// picture it is, a 3D model as the model it is, and anything else (a text
// from before among it) to be read: coloured, numbered, and not changed
// until Edit is chosen.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api, projectFileUrl } from '../api.ts';
import { fileFrom, shownOf } from '../brought.ts';
import type { Filed } from '../write/pictured.ts';
import { CodeEditor, languageOf } from '../editor/editor.tsx';
import { openFolder, projectName, takeHint, toast, trees } from '../store.ts';
import { Empty, Pills } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { FileActs } from './filehead.tsx';
import { useFileText } from './filetext.tsx';
import { Titled } from './pagehead.tsx';
import { useKept } from './returned.tsx';
import { DocPage } from './docpage.tsx';
import { DocumentPage } from './topicpage.tsx';
import { libraryOf } from './pagefile.tsx';
import { collections, tablesUnread } from '../tablesread.ts';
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
  // A document of a library is a page, drawn as every page is (`topicpage.tsx`, card 735); any other Markdown file is
  // written in place as a file (`docpage.tsx`). Which it is, is known once the project's tables are read.
  if (/\.(md|markdown)$/i.test(path)) {
    if (!(project in collections.value) && !(project in tablesUnread.value)) return <div class="empty">Opening {path}</div>;
    const of = libraryOf(project, path);
    return of ? <DocumentPage key={of.record} project={project} path={path} record={of.record} /> : <DocPage project={project} path={path} />;
  }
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
          <span title="Where the factory keeps the resource group's own files">The factory's own</span>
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

/** A text file that is no document: read first, coloured and numbered, and changed once Edit is chosen, then kept by Save. */
function TextFile({ project, path }: { project: string; path: string }) {
  const file = useFileText(project, path, (unsaved) => unsaved);
  const { text, saved, missing, dirty, typed, save } = file;
  const [line, setLine] = useState<number | undefined>(undefined);
  const [editing, setEditing] = useKept('file.editing', false);
  useEffect(() => {
    setLine(takeHint(file.tab)?.line);
  }, [file.tab]);

  // What turned out not to be text, or too large to read as text, is a file to keep a copy of.
  if (missing.endsWith('is not text') || missing.includes('too large to open here')) {
    const why = missing.endsWith('is not text') ? 'This file is not text, so there is nothing to read here: download it to open it.' : 'This file is too large to read here: download it to open it.';
    return <KeptFile project={project} path={path} head={<FileHead project={project} path={path} />} why={why} />;
  }
  if (missing) return <Empty title="This file cannot be opened">{missing}</Empty>;
  if (saved === null) return <div class="empty">Opening {path}</div>;

  // It is read first. It is changed only once Edit is chosen, or when it was left with changes in it that have not been saved.
  const reading = !editing && !dirty;
  const lines = text === '' ? 0 : text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
  return (
    <div class="split">
      <div class="view-head">
        <Titled>
          <Crumbs project={project} path={path} />
          <Pills
            value={reading ? 'view' : 'edit'}
            options={[
              ['view', 'View'],
              ['edit', 'Edit'],
            ]}
            onChange={(next) => (next === 'view' && dirty ? toast('Save it first, or it would be read with changes nobody saved.', true) : setEditing(next === 'edit'))}
          />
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
        <FileActs project={project} path={path} text dirty={dirty} />
      </div>
      <CodeEditor value={text} language={languageOf(path)} readOnly={reading} line={line} onChange={typed} onSave={() => void save()} />
    </div>
  );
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
