// Pictures shown large: a gallery of a folder's (or of those a document
// uses), and one picture at a time, full size or fitted, stepped through.
// A folder's 3D models are in its gallery too, each a tile with its name
// and a mark (nothing is drawn of it until it is opened), and opened over
// the page as a picture is (`modelview.tsx`).
//
// A thumbnail is the served file drawn small by the browser (`object-fit`,
// `loading="lazy"`): nothing is made smaller on the daemon, so a folder of
// large pictures fetches each whole as it comes into view, and the
// browser keeps it for the picture opened after.
//
// What is drawn is the file as the daemon hands it over (`/raw`), which
// runs nothing in it and is held to the reader's right to read it, as
// everything of a project's is.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { projectFileUrl } from '../api.ts';
import { isModelFile, stepped, zoomed } from '../brought.ts';
import type { Zoom } from '../brought.ts';
import { fileVersions, openTab } from '../store.ts';
import { Modal } from '../ui.tsx';
import { classes } from '../util.ts';
import { ModelMark, ModelStage } from './modelview.tsx';

const nameOf = (path: string) => path.split('/').pop() ?? path;
const drawnFrom = (project: string, path: string) => `${projectFileUrl(project, path)}&v=${fileVersions.value[`${project}:${path}`] ?? 0}`;

/**
 * One picture as large as it is or fitted to its room, with the ways to
 * change that over it: Fit, 100%, smaller and larger (also `-`, `+`, `0`
 * and `1` on the keyboard, and a double press, which goes between Fit and
 * 100%). Where there are others to step to, `onStep` steps (also with the
 * arrow keys). `foot` is what else stands in the bar.
 */
export function Stage({ project, path, onStep, count, foot }: { project: string; path: string; onStep?: (by: 1 | -1) => void; count?: string; foot?: preact.ComponentChildren }) {
  const [zoom, setZoom] = useState<Zoom>('fit');
  const [natural, setNatural] = useState<{ width: number; height: number } | null>(null);
  const [fitted, setFitted] = useState(1);
  const [failed, setFailed] = useState(false);
  const room = useRef<HTMLDivElement>(null);
  const picture = useRef<HTMLImageElement>(null);
  // Another picture is shown fitted, as one opened is.
  useEffect(() => {
    setZoom('fit');
    setNatural(null);
    setFailed(false);
  }, [path]);
  // How large the fitted picture is drawn beside its own size, for what 100% and the steps go from.
  useLayoutEffect(() => {
    const box = room.current;
    if (!box || !natural) return;
    const measure = () => setFitted(Math.min(1, box.clientWidth / natural.width, box.clientHeight / natural.height));
    const watching = new ResizeObserver(measure);
    watching.observe(box);
    measure();
    return () => watching.disconnect();
  }, [natural]);
  // Heard from as soon as it is drawn: a key pressed the moment it shows is its own.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const on = event.target instanceof HTMLElement ? event.target : null;
      if (on && (on.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(on.tagName))) return;
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      const keys: Record<string, () => void> = {
        ArrowRight: () => onStep?.(1),
        ArrowLeft: () => onStep?.(-1),
        '+': () => setZoom((now) => zoomed(now, 1, fitted)),
        '=': () => setZoom((now) => zoomed(now, 1, fitted)),
        '-': () => setZoom((now) => zoomed(now, -1, fitted)),
        '0': () => setZoom('fit'),
        '1': () => setZoom(1),
      };
      const run = keys[event.key];
      if (!run || ((event.key === 'ArrowRight' || event.key === 'ArrowLeft') && !onStep)) return;
      event.preventDefault();
      run();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onStep, fitted]);
  const scale = zoom === 'fit' ? fitted : zoom;
  const size = natural && zoom !== 'fit' ? { width: `${Math.round(natural.width * zoom)}px`, height: `${Math.round(natural.height * zoom)}px` } : undefined;
  return (
    <div class="picture-stage">
      <div class="picture-stage-bar" role="toolbar" aria-label="Picture">
        {onStep && (
          <button type="button" class="ghost" aria-label="Previous picture" title="The picture before (←)" onClick={() => onStep(-1)}>
            ‹ Previous
          </button>
        )}
        {count && <span class="faint picture-stage-count">{count}</span>}
        {onStep && (
          <button type="button" class="ghost" aria-label="Next picture" title="The next picture (→)" onClick={() => onStep(1)}>
            Next ›
          </button>
        )}
        <span class="grow" />
        <button type="button" class="ghost" aria-pressed={zoom === 'fit'} title="Fitted to the room it has (0)" onClick={() => setZoom('fit')}>
          Fit
        </button>
        <button type="button" class="ghost" aria-pressed={zoom === 1} title="As large as it is (1)" onClick={() => setZoom(1)}>
          100%
        </button>
        <button type="button" class="ghost icon" aria-label="Smaller" title="Smaller (−)" onClick={() => setZoom(zoomed(zoom, -1, fitted))}>
          −
        </button>
        <span class="faint picture-stage-scale" aria-label="Drawn at">
          {Math.round(scale * 100)}%
        </span>
        <button type="button" class="ghost icon" aria-label="Larger" title="Larger (+)" onClick={() => setZoom(zoomed(zoom, 1, fitted))}>
          +
        </button>
        {natural && (
          <span class="faint picture-stage-size">
            {natural.width} × {natural.height}
          </span>
        )}
        {foot}
      </div>
      <div class={classes('picture-stage-room', zoom === 'fit' ? 'fitted' : 'zoomed')} ref={room}>
        {failed ? (
          <p class="faint">{nameOf(path)} could not be drawn: it is not a picture this browser draws, or it is gone.</p>
        ) : (
          <img
            ref={picture}
            class="picture-stage-picture"
            src={drawnFrom(project, path)}
            alt={nameOf(path)}
            style={size}
            onLoad={(event) => setNatural({ width: event.currentTarget.naturalWidth, height: event.currentTarget.naturalHeight })}
            onError={() => setFailed(true)}
            onDblClick={() => setZoom(zoom === 'fit' ? 1 : 'fit')}
          />
        )}
      </div>
    </div>
  );
}

/** Pictures as large thumbnails (and models as tiles of their own), each opening as itself over the page, stepped through among them. */
export function Gallery({ project, pictures, label }: { project: string; pictures: string[]; label: string }) {
  const [open, setOpen] = useState<string | null>(null);
  if (pictures.length === 0) return <p class="faint gallery-none">There are no pictures here. Paste or drop some into a document, or drop them on a folder.</p>;
  return (
    <>
      <ul class="gallery" aria-label={label}>
        {pictures.map((path) => (
          <li key={path}>
            <button type="button" class={classes('gallery-tile', isModelFile(path) && 'gallery-model')} title={`Open ${nameOf(path)}`} onClick={() => setOpen(path)}>
              {isModelFile(path) ? <ModelMark path={path} /> : <img src={drawnFrom(project, path)} alt={nameOf(path)} loading="lazy" decoding="async" />}
              <span class="truncate">{nameOf(path)}</span>
            </button>
          </li>
        ))}
      </ul>
      {open && <Viewer project={project} pictures={pictures} path={open} onPath={setOpen} onClose={() => setOpen(null)} />}
    </>
  );
}

/** One of `pictures` (or a model among them) over the page, as large as it can be, with the others a step away. */
export function Viewer({ project, pictures, path, onPath, onClose }: { project: string; pictures: string[]; path: string; onPath: (path: string) => void; onClose: () => void }) {
  const step = (by: 1 | -1) => {
    const next = stepped(pictures, path, by);
    if (next) onPath(next);
  };
  const at = pictures.indexOf(path);
  return (
    <Modal onClose={onClose} wide class="viewer">
      <div class="viewer-head">
        <strong class="truncate">{nameOf(path)}</strong>
        <span class="grow" />
        <button
          type="button"
          class="ghost"
          title="Open it in a tab of its own"
          onClick={() => {
            onClose();
            openTab({ kind: 'file', project, path });
          }}
        >
          Open as a tab
        </button>
        <a class="file-download" href={projectFileUrl(project, path)} download={nameOf(path)}>
          Download
        </a>
        <button type="button" class="ghost icon" aria-label="Close" title="Close (Esc)" onClick={onClose}>
          ✕
        </button>
      </div>
      {isModelFile(path) ? (
        <ModelStage project={project} path={path} onStep={pictures.length > 1 ? step : undefined} count={pictures.length > 1 ? `${at + 1} of ${pictures.length}` : undefined} />
      ) : (
        <Stage project={project} path={path} onStep={pictures.length > 1 ? step : undefined} count={pictures.length > 1 ? `${at + 1} of ${pictures.length}` : undefined} />
      )}
    </Modal>
  );
}

/** A gallery over the page, of `pictures` (a document's). */
export function GalleryDialog({ project, pictures, title, onClose }: { project: string; pictures: string[]; title: string; onClose: () => void }) {
  return (
    // Escape is the open picture's to take first: the gallery stays under it.
    <Modal onClose={() => document.querySelector('.viewer') === null && onClose()} wide class="gallery-dialog">
      <div class="viewer-head">
        <strong class="truncate">{title}</strong>
        <span class="grow" />
        <button type="button" class="ghost icon" aria-label="Close" title="Close (Esc)" onClick={onClose}>
          ✕
        </button>
      </div>
      <Gallery project={project} pictures={pictures} label={title} />
    </Modal>
  );
}
