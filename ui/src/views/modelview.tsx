// A 3D model of a project's, opened as itself: drawn to be turned about
// (drag), zoomed (the wheel, or a pinch) and moved (drag with the right
// button, or with two fingers), with a way back to where it was first seen
// from, a way to fit it to its room again, a floor that can be hidden, and
// a line that says how large it is and how many triangles it has. It is
// drawn among the page's own colours, again as the light or dark changes.
//
// The drawing library is loaded the first time a model is opened, as a
// part of its own (`model/drawing.ts`); what is known of a model without it
// is `model/known.ts`. The model is the file as the daemon hands it over
// (`/raw`), read as bytes and drawn: nothing of it runs, and nothing is
// fetched from anywhere but the daemon. A glTF that names files elsewhere
// is refused before anything is read.
//
// Saved again (by a 3D program exporting over it, say), the file, or a
// file beside a glTF that it reads, is read again and drawn in place of
// what was drawn, seen from where it was seen (`resaved.ts`). What cannot
// be read as it is now leaves what was drawn, with why over it.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { projectFileUrl } from '../api.ts';
import { besideFile, gltfJsonOf, KIND_CALLED, modelKind, neighboursOf, neighboursRefused, noWebglSaid, sizeSaid, Unread, unreadSaid } from '../model/known.ts';
import type { Measured } from '../model/known.ts';
import type { Drawn, Look } from '../model/drawing.ts';
import { followedFiles, goneSaid, unreadNowSaid, whole } from '../resaved.ts';
import { trees } from '../store.ts';
import { fileNow, resaved, resavedNow } from './resaved.ts';
import { useAwayRef } from '../away.ts';

const nameOf = (path: string) => path.split('/').pop() ?? path;

/** The part that draws, with the decoders the client hands it, loaded once, the first time a model is opened. */
let drawing: Promise<typeof import('../model/drawing.ts') & { decoders: import('../model/drawing.ts').Decoders }> | null = null;
function drawingPart() {
  drawing ??= Promise.all([import('../model/drawing.ts'), import('../model/decoders.ts')])
    .then(([part, { decoders }]) => ({ ...part, decoders }))
    .catch((err) => {
      drawing = null;
      throw err;
    });
  return drawing;
}

/** The page's colours as the browser computes its tokens: what the drawing is among. */
function pageLook(): Look {
  const probe = document.createElement('span');
  probe.hidden = true;
  document.body.append(probe);
  const token = (name: string) => {
    probe.style.color = `var(--${name})`;
    return getComputedStyle(probe).color;
  };
  const look = { background: token('bg0'), grid: token('line-strong'), gridCentre: token('faint') };
  probe.remove();
  return look;
}

/** Why the daemon would not hand a file over, as it says. */
async function refusal(response: Response): Promise<string> {
  const said = await response.json().then(
    (body: { error?: unknown }) => (typeof body?.error === 'string' ? body.error : ''),
    () => '',
  );
  return said || (response.status === 404 ? 'it is not there any more' : `the daemon answered ${response.status}`);
}

/** What is shown: being read for the first time, drawn (with why it could not be drawn as it is now, where it was saved again and cannot be), or why not. */
type State = { now: 'reading' } | { now: 'drawn'; measured: Measured; unread?: string } | { now: 'failed'; why: string } | { now: 'unable' };

/**
 * One model, drawn to fill its room, with the ways to change how it is
 * seen over it: Reset view (also `0`), Fit, Floor, and its size. Where
 * there are others to step to, `onStep` steps (also with the arrow keys).
 * `foot` is what else stands in the bar.
 */
export function ModelStage({ project, path, onStep, count, foot }: { project: string; path: string; onStep?: (by: 1 | -1) => void; count?: string; foot?: ComponentChildren }) {
  const awayRef = useAwayRef();
  const kind = modelKind(path) ?? 'glb';
  const [state, setState] = useState<State>({ now: 'reading' });
  const [floor, setFloor] = useState(true);
  // The files beside it that it read when it was last read (a glTF's), which are followed with it.
  const [beside, setBeside] = useState<string[]>([]);
  // A canvas whose drawing could not be made has let go of what draws on it: the next is drawn on another.
  const [canvases, setCanvases] = useState(0);
  const canvas = useRef<HTMLCanvasElement>(null);
  const drawn = useRef<Drawn | null>(null);
  // What it and the files beside it were when what is drawn was read: read again when that changes.
  const drawnAt = useRef<string | null>(null);
  const floorShown = useRef(floor);
  floorShown.current = floor;
  const { key, own } = resaved(project, followedFiles(path, beside));
  const there = own.there !== false;

  // One drawing for as long as it is this file (`life`): let go of when another is shown, or the view closes.
  const life = useRef<object | null>(null);
  // Readings are drawn one after another, each on what the one before drew: never two on one canvas at once.
  const turn = useRef<Promise<void>>(Promise.resolve());
  useEffect(() => {
    const mine = {};
    life.current = mine;
    setState({ now: 'reading' });
    setBeside([]);
    return () => {
      life.current = null;
      drawn.current?.dispose();
      drawn.current = null;
      drawnAt.current = null;
    };
  }, [project, path]);

  useEffect(() => {
    if (!there || key === drawnAt.current) return;
    const mine = life.current;
    const alive = () => mine !== null && life.current === mine;
    // Gone once a newer reading is asked for: whatever this has not yet done is the newer one's to do.
    let gone = false;
    const said = (next: State) => !gone && alive() && setState(next);
    const work = async () => {
      if (gone) return;
      const part = await drawingPart();
      if (gone) return;
      if (!part.canDraw()) return said({ now: 'unable' });
      const self = resavedNow(project, [path]);
      const response = await fetch(fileNow(project, path, self.key), { cache: 'no-cache' });
      if (!response.ok) throw new Unread(`${nameOf(path)} could not be read: ${await refusal(response)}.`);
      const bytes = await response.arrayBuffer();
      // Read while a program was still writing it: what it comes to is said next, and read then.
      if (gone || !whole(bytes.byteLength, self.own)) return;
      let files: string[] = [];
      if (kind === 'glb' || kind === 'gltf') {
        const neighbours = neighboursOf(gltfJsonOf(bytes, kind, path), path);
        const tree = trees.value[project] ?? [];
        const refused = neighboursRefused(path, neighbours, tree.length > 0 ? (file) => tree.some((one) => one.path === file) : null);
        if (refused) throw new Unread(refused);
        files = neighbours.files;
      }
      // Each file beside it as it is now, which the browser has kept nothing of.
      const now = resavedNow(project, followedFiles(path, files));
      const beside = (uri: string) => {
        const file = besideFile(path, uri);
        return file && files.includes(file) ? fileNow(project, file, resavedNow(project, [file]).key) : null;
      };
      const model = { bytes, kind, beside, name: nameOf(path) };
      const was = drawn.current;
      let measured: Measured;
      if (was) {
        const swapped = await was.swap(model, () => !gone && alive());
        if (!swapped) return;
        measured = swapped;
      } else {
        const at = canvas.current;
        if (!at) return;
        const made = await part.draw(at, model, pageLook(), part.decoders);
        if (!alive()) return made.dispose();
        made.floor(floorShown.current);
        drawn.current = made;
        // Drawn while a newer reading was asked for, it is kept, and that one is drawn in its place.
        if (gone) return setState({ now: 'drawn', measured: made.measured });
        measured = made.measured;
      }
      drawnAt.current = now.key;
      setBeside(files);
      said({ now: 'drawn', measured });
    };
    const failed = (err: unknown): void => {
      if (gone || !alive()) return;
      const why = unreadSaid(path, err);
      if (drawn.current) {
        said({ now: 'drawn', measured: drawn.current.measured, unread: unreadNowSaid(why) });
        return;
      }
      // What failed to be drawn let go of its canvas: what is read next is drawn on another.
      setCanvases((made) => made + 1);
      said({ now: 'failed', why });
    };
    turn.current = turn.current.then(work).then(
      () => undefined,
      failed,
    );
    return () => {
      gone = true;
    };
  }, [project, path, key, there]);

  // Drawn again among the page's colours when the light or dark changes.
  useEffect(() => {
    const told = () => drawn.current?.look(pageLook());
    window.addEventListener('themechange', told);
    return () => window.removeEventListener('themechange', told);
  }, []);

  // Heard from as soon as it is drawn: a key pressed the moment it shows is its own.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      const on = event.target instanceof HTMLElement ? event.target : null;
      if (on && (on.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(on.tagName))) return;
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (event.key === '0' && drawn.current) {
        event.preventDefault();
        drawn.current.reset();
      } else if ((event.key === 'ArrowRight' || event.key === 'ArrowLeft') && onStep) {
        event.preventDefault();
        onStep(event.key === 'ArrowRight' ? 1 : -1);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onStep]);

  const ready = state.now === 'drawn' && there;
  const download = (
    <a class="file-download" href={projectFileUrl(project, path)} download={nameOf(path)}>
      Download
    </a>
  );
  return (
    <div class="picture-stage model-stage">
      <div class="picture-stage-bar" role="toolbar" aria-label="Model">
        {onStep && (
          <button type="button" class="ghost" aria-label="Previous" title="The one before (←)" onClick={() => onStep(-1)}>
            ‹ Previous
          </button>
        )}
        {count && <span class="faint picture-stage-count">{count}</span>}
        {onStep && (
          <button type="button" class="ghost" aria-label="Next" title="The next one (→)" onClick={() => onStep(1)}>
            Next ›
          </button>
        )}
        <span class="grow" />
        <button type="button" class="ghost" disabled={!ready} title="Seen again from where it was first seen (0)" onClick={() => drawn.current?.reset()}>
          Reset view
        </button>
        <button type="button" class="ghost" disabled={!ready} title="The whole of it in the room it has, from where it is seen now" onClick={() => drawn.current?.fit()}>
          Fit
        </button>
        <button
          type="button"
          class="ghost"
          disabled={!ready}
          aria-pressed={floor}
          title={floor ? 'Hide the floor under it' : 'Show the floor under it'}
          onClick={() => {
            setFloor(!floor);
            drawn.current?.floor(!floor);
          }}
        >
          Floor
        </button>
        <span class="faint picture-stage-size model-size" aria-label="Its size">
          {state.now === 'drawn' && there ? sizeSaid(state.measured, kind) : KIND_CALLED[kind]}
        </span>
        {foot}
      </div>
      <div class="model-room" data-state={state.now} data-gone={there ? undefined : ''}>
        {state.now !== 'unable' && (
          <canvas key={`${path}:${canvases}`} ref={canvas} class="model-canvas" role="img" aria-label={`${nameOf(path)}, a 3D model: drag to turn it, the wheel to zoom, the right button to move it`} />
        )}
        {!there && (
          <div class="model-said model-gone">
            <p class="model-why">{goneSaid(path)}</p>
          </div>
        )}
        {there && state.now === 'drawn' && state.unread && (
          <p class="file-unread" role="status">
            {state.unread}
          </p>
        )}
        {there && state.now === 'reading' && <p class="faint model-said">Reading {nameOf(path)}</p>}
        {there && state.now === 'failed' && (
          <div class="model-said">
            <p class="model-why">{state.why}</p>
            {download}
          </div>
        )}
        {there && state.now === 'unable' && (
          <div class="model-said">
            <p class="model-why">{noWebglSaid(path)}</p>
            {download}
          </div>
        )}
      </div>
    </div>
  );
}

/** A model in its own tab, under its head. */
export function ModelFile({ project, path, head }: { project: string; path: string; head: ComponentChildren }) {
  return (
    <div class="split">
      {head}
      <div class="file-shown">
        <ModelStage project={project} path={path} />
      </div>
    </div>
  );
}

/** What stands for a model in a gallery: a mark and what kind it is, never a drawing of it. */
export function ModelMark({ path }: { path: string }) {
  return (
    <span class="model-mark" aria-hidden="true">
      <svg viewBox="0 0 48 48" width="44" height="44" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round">
        <path d="M24 5 41 14.5v19L24 43 7 33.5v-19Z" />
        <path d="M7 14.5 24 24l17-9.5M24 24v19" />
      </svg>
      <span>{KIND_CALLED[modelKind(path) ?? 'glb']}</span>
    </span>
  );
}
