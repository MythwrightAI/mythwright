// A graph's stage: things drawn as dots and what links them as lines, flat
// on a canvas (`graphdraw.ts`) or in three dimensions (`graph3d.ts`,
// loaded the first time it is asked for), each laid out by a worker
// (`graphwork.ts`, through `graphlaid.ts`) so that the page's frames are
// never held by it. The one painter and layout of every graph the client
// draws: the workspace's Graph tab (`views/graph.tsx`) and a table's view
// laid out as a graph (`views/rowgraph.tsx`), each handing it what is
// drawn (`Drawn`) and what pressing a thing does.
//
// A graph laid out for the first time is drawn once it is still, and one
// drawn again moves only what changed: where each stood is kept by the tab
// (`kept`), so that a tab shown again is where it was. The names of the
// things are written on a canvas of their own over the drawing
// (`graphnames.ts`), and said on the stage where each was written. What
// the pointer is over is found by where each thing was last seen
// (`graphseen.ts`) and is no state of the page's: the pointer moving draws
// the two canvases again and nothing else. The keyboard goes from a thing
// to the one linked to it nearest the way of the arrow and does the
// `graph` context's commands (`graphcommands.ts`): those of the stage
// here, the rest by the page (`onCommand`).

import type { ComponentChildren, Ref } from 'preact';
import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { countDrawn } from '../drawn.ts';
import { toward } from '../graph.ts';
import type { Drawn, Way } from '../graph.ts';
import { controlGraph } from '../graphcommands.ts';
import { Flat, litOf, lookNow } from '../graphdraw.ts';
import type { Look, Shown, Surface } from '../graphdraw.ts';
import { Laid, merged } from '../graphlaid.ts';
import type { Stood, Told } from '../graphlaid.ts';
import { Names, namesShown } from '../graphnames.ts';
import { useKeptRef } from './returned.tsx';

/** What every layout is seeded with: the same graph is laid out the same way each time. */
const SEED = 1;

/** The part that draws in three dimensions, loaded once, the first time it is asked for. */
let deep: Promise<typeof import('../graph3d.ts')> | null = null;
function deepPart() {
  deep ??= import('../graph3d.ts').catch((err) => {
    deep = null;
    throw err;
  });
  return deep;
}

const WEBGL_SAID = '3D cannot be drawn here: this browser has no WebGL 2, or it is turned off.';

/** How a thing is chosen: with what is known of it opened (`info`), and brought to the middle where it is near the edge (`centre`). */
export interface ChooseHow {
  info?: boolean;
  centre?: boolean;
}

/** What the page does to its stage: chooses a thing, and does a command of the graph. */
export interface StageHandle {
  choose: (i: number | null, how?: ChooseHow) => void;
  act: (id: string) => boolean;
}

export interface StageProps {
  drawn: Drawn;
  dims: 2 | 3;
  /** What where each thing stood is kept by, with the tab: `graph` for the workspace's. */
  kept: string;
  /** The thing chosen, by its id, and what chooses another. */
  chosenId: string | null;
  setChosenId: (id: string | null) => void;
  /** Opens what is known of the thing at `i`: the workspace's drawer, a table's row. */
  onInfo: (i: number) => void;
  /** Whether what `onInfo` opened is showing: a thing chosen meanwhile is opened in its place. */
  infoOpen?: () => boolean;
  /** The page's own commands of the graph (`graph.page`, `graph.clear`, `graph.filter`, `graph.dims`): whether it did one. */
  onCommand?: (id: string, chosen: number | null) => boolean;
  /** Moves each time the page has something drawn anew where it stands (a thing named anew). */
  told?: number;
  /** Where the 3D part could not be drawn, what puts it flat. */
  onFlat?: () => void;
  label: string;
  class?: string;
  /** Said on the stage, beside what it holds: `data-of`. */
  of?: string;
  /** Whether what is drawn was read yet: until it is, the stage says no counts. */
  read: boolean;
  /** Whether reading it failed, which the page says: then the stage says nothing of laying it out. */
  failed?: boolean;
  handle?: Ref<StageHandle>;
  children?: ComponentChildren;
}

/** Where the keyboard begins in a graph nothing is chosen in: the most linked thing. */
export function firstOf(drawn: Drawn): number {
  let best = 0;
  drawn.nodes.forEach((node, i) => {
    const best_ = drawn.nodes[best]!;
    if (node.links_in + node.links_out > best_.links_in + best_.links_out) best = i;
  });
  return best;
}

export function GraphStage({ drawn, dims, kept: keptAt, chosenId, setChosenId, onInfo, infoOpen, onCommand, told, onFlat, label, of, read, failed, handle, children, class: own }: StageProps) {
  const [unable, setUnable] = useState<string | null>(null);
  // What it is drawn in once that is made: what the stage says, which a check waits for.
  const [drawnIn, setDrawnIn] = useState<0 | 2 | 3>(0);
  // How far along a first layout has come and that it was drawn: each drawn again.
  const [, setTold] = useState(0);
  const redraw = () => setTold((n) => n + 1);
  const chosen = chosenId === null ? null : (drawn.index.get(chosenId) ?? null);
  const now = useRef({ drawn, chosen, dims });
  now.current = { drawn, chosen, dims };

  // Where each stands: laid out by the worker for as long as the same things are linked the same way, in as many dimensions as shown.
  const shape = `${dims}|${drawn.nodes.map((one) => one.id).join(' ')}|${drawn.edges.map((one) => `${one.from}>${one.to}`).join(' ')}`;
  const was = useKeptRef<{ shape: string; at: Partial<Record<2 | 3, Stood>> }>(`${keptAt}.was`, { shape: '', at: {} });
  const stage = useRef<HTMLDivElement>(null);
  const laid = useRef<{ shape: string; dims: 2 | 3; ids: string[]; pos: Float32Array | null; settled: boolean; along: number | null } | null>(null);
  const worker = useRef<Laid | null>(null);
  const heard = useRef<(told: Told) => void>(() => {});
  heard.current = (told) => {
    const at = laid.current;
    if (!at) return;
    if (!told.pos) {
      const percent = Math.floor(told.along * 100) / 100;
      if (at.along !== percent) {
        at.along = percent;
        redraw();
      }
      return;
    }
    at.pos = told.pos;
    at.settled = told.settled;
    if (at.along !== null) {
      at.along = null;
      redraw();
    }
    if (told.settled) was.current = { shape: at.shape, at: { ...was.current.at, [at.dims]: merged({ ids: at.ids, pos: told.pos }, was.current.at[at.dims], at.dims) } };
    painter();
  };
  useEffect(
    () => () => {
      worker.current?.dispose();
      worker.current = null;
    },
    [],
  );
  // Asked of the worker as the graph is drawn, so that a key pressed the moment it is drawn finds each where it stands.
  if (laid.current?.shape !== shape) {
    const before = laid.current;
    const ids = drawn.nodes.map((one) => one.id);
    // Where each last stood: as it stands now, and what was filtered out where it stood before.
    const kept = was.current.at[dims] ?? null;
    const stood: Stood | null = before?.pos && before.dims === dims ? merged({ ids: before.ids, pos: before.pos }, kept, dims) : kept;
    // Drawn at once where things stood: what is new comes in as the worker hands it over.
    let pos: Float32Array | null = null;
    if (stood && stood.ids.length > 0) {
      const where = new Map(stood.ids.map((id, i) => [id, i]));
      pos = new Float32Array(ids.length * dims).fill(NaN);
      ids.forEach((id, i) => {
        const from = where.get(id);
        if (from !== undefined) pos!.set(stood.pos.subarray(from * dims, (from + 1) * dims), i * dims);
      });
    }
    // The same graph as when the tab was left: as it was left, still.
    const still = !before && pos !== null && was.current.shape === shape;
    laid.current = { shape, dims, ids, pos, settled: still, along: pos ? null : 0 };
    // Not still until it is drawn: the stage says so before it says how many things it holds now, so that a check
    // never reads the new count beside the stillness of what was drawn before.
    if (stage.current) stage.current.dataset.settled = 'no';
    worker.current ??= new Laid((told) => heard.current(told));
    worker.current.lay({ ids, links: drawn.ends, dims, seed: SEED, was: stood, still });
  }
  const along = laid.current.along;

  const canvas = useRef<HTMLCanvasElement>(null);
  const writing = useRef<HTMLCanvasElement>(null);
  const marks = useRef<HTMLDivElement>(null);
  const surface = useRef<Surface | null>(null);
  const names = useRef<{ names: Names; look: Look } | null>(null);
  const hovered = useRef<number | null>(null);
  /** What is drawn now, as the refs hold it: what every frame, press and key reads. */
  const shownNow = (): Shown => {
    const { drawn: what, chosen: which, dims: how } = now.current;
    const at = laid.current;
    return { drawn: what, chosen: which, hovered: hovered.current, dims: how, pos: at && at.dims === how && at.ids.length === what.nodes.length ? at.pos : null };
  };
  const shownRef = useRef(shownNow);
  shownRef.current = shownNow;

  // One frame asked for at a time: the graph drawn as it stands, and the names written by their things.
  const frame = useRef(0);
  const [painter] = useState(() => {
    const step = () => {
      frame.current = 0;
      const drawing = surface.current;
      if (!drawing) return;
      const shown = shownRef.current();
      if (!drawing.touched) drawing.fit(shown);
      drawing.draw(shown);
      const writer = names.current;
      if (writer) {
        const named = namesShown(shown.drawn, shown.chosen, shown.hovered);
        said(writer.names.draw(shown, drawing, named, writer.look, litOf(shown)), marks.current, (i) => drawing.seen(shown, i));
      }
      if (stage.current) stage.current.dataset.settled = laid.current?.settled && shown.pos ? 'yes' : 'no';
      // A frame drawn with things where they stand while they are still being laid out, counted as it is drawn: the stage's
      // `settled` says `no` from when a frame is asked for, before anything is drawn, so it cannot tell such a frame.
      if (shown.pos && !laid.current?.settled) countDrawn('graph moving');
    };
    // Still once a frame asked for is drawn with nothing moving: a canvas sized again is blank until then.
    const paint = () => {
      if (stage.current) stage.current.dataset.settled = 'no';
      frame.current ||= requestAnimationFrame(step);
    };
    return paint;
  });
  useEffect(() => () => cancelAnimationFrame(frame.current), []);
  useEffect(painter, [drawn, chosen, told]);

  // The drawing, made for the dimensions shown, and let go of when they change or the stage goes.
  useLayoutEffect(() => {
    const at = canvas.current;
    const room = stage.current;
    const words = writing.current;
    if (!at || !room || !words) return;
    let gone = false;
    setUnable(null);
    setDrawnIn(0);
    const look = lookNow();
    names.current = { names: new Names(words), look };
    const sized = (width: number, height: number) => {
      surface.current?.resize(width, height);
      names.current?.names.resize(width, height);
      painter();
    };
    const made = (drawing: Surface) => {
      surface.current = drawing;
      setDrawnIn(drawing.dims);
      const box = room.getBoundingClientRect();
      sized(box.width, box.height);
    };
    if (dims === 2) made(new Flat(at, look, painter));
    else
      void deepPart()
        .then((part) => {
          if (gone) return;
          if (!part.canDraw()) return setUnable(WEBGL_SAID);
          made(new part.Deep(at, look, painter));
        })
        .catch((err: unknown) => !gone && setUnable(`3D could not be drawn here: ${err instanceof Error ? err.message : String(err)}`));
    const watched = new ResizeObserver(([entry]) => entry && surface.current && sized(entry.contentRect.width, entry.contentRect.height));
    watched.observe(room);
    // Drawn again among the page's colours as the theme or the light changes: worked out once for each.
    const themed = () => {
      const next = lookNow();
      surface.current?.look(next);
      if (names.current) {
        names.current.names.look();
        names.current.look = next;
      }
      painter();
    };
    window.addEventListener('themechange', themed);
    return () => {
      gone = true;
      watched.disconnect();
      window.removeEventListener('themechange', themed);
      surface.current?.dispose();
      surface.current = null;
      names.current = null;
    };
  }, [dims]);

  const choose = (i: number | null, how: ChooseHow = {}) => {
    const { drawn: what } = now.current;
    const node = i === null ? null : (what.nodes[i] ?? null);
    setChosenId(node?.id ?? null);
    now.current = { ...now.current, chosen: node ? i : null };
    if (node && i !== null && (how.info || infoOpen?.())) onInfo(i);
    // Brought to the middle where it is near the edge or out of sight, after which the graph is no longer fitted as it moves.
    if (node && i !== null && how.centre && surface.current) {
      const shown = shownNow();
      const seen = surface.current.seen(shown, i);
      const room = stage.current?.getBoundingClientRect();
      if (!seen || !room || seen.x < 40 || seen.y < 40 || seen.x > room.width - 40 || seen.y > room.height - 40) {
        surface.current.centre(shown, i);
        surface.current.touched = true;
      }
    }
    painter();
  };

  // Each command of the graph, done here, or by the page where it is the page's.
  const act = (id: string): boolean => {
    const { drawn: what, chosen: which } = now.current;
    const way = /^graph\.(left|right|up|down)$/.exec(id)?.[1] as Way | undefined;
    if (way) {
      if (what.nodes.length === 0) return false;
      if (which === null) {
        choose(firstOf(what), { centre: true });
        return true;
      }
      const shown = shownNow();
      const seen = (i: number): [number, number] => {
        const at = surface.current?.seen(shown, i);
        return at ? [at.x, at.y] : [shown.pos?.[i * dims] ?? 0, shown.pos?.[i * dims + 1] ?? 0];
      };
      const next = toward(what, which, way, seen);
      if (next !== null) choose(next, { centre: true });
      return true;
    }
    switch (id) {
      case 'graph.drawer':
        if (which === null) return false;
        onInfo(which);
        return true;
      case 'graph.fit':
        if (!surface.current) return false;
        surface.current.touched = false;
        painter();
        return true;
      case 'graph.zoom-in':
      case 'graph.zoom-out':
        surface.current?.zoom(id === 'graph.zoom-in' ? 1.25 : 0.8);
        painter();
        return Boolean(surface.current);
      default:
        if (onCommand?.(id, which)) return true;
        if (id === 'graph.clear' && which !== null) {
          choose(null);
          return true;
        }
        return false;
    }
  };
  const acting = useRef(act);
  acting.current = act;
  const choosing = useRef(choose);
  choosing.current = choose;
  useImperativeHandle(handle ?? null, () => ({ choose: (i, how) => choosing.current(i, how), act: (id) => acting.current(id) }), []);
  useEffect(() => (stage.current ? controlGraph(stage.current, (id) => acting.current(id)) : undefined), []);

  // A press on a thing (not a drag) chooses it and opens what is known of it; the pointer over one lights what is beside it.
  const pressed = useRef<{ x: number; y: number } | null>(null);
  const pointAt = (event: PointerEvent) => {
    const room = stage.current?.getBoundingClientRect();
    if (!room || !surface.current) return null;
    return surface.current.hit(shownNow(), event.clientX - room.left, event.clientY - room.top);
  };
  const pointed = (at: number | null) => {
    if (at === hovered.current) return;
    hovered.current = at;
    // The whole name of what the pointer is over, however short it is written on the stage.
    if (stage.current) stage.current.title = at === null ? '' : (now.current.drawn.nodes[at]?.title ?? '');
    painter();
  };
  // The names the stage says where they were written, of what is chosen and the most linked (`said`).
  const named = namesShown(drawn, chosen, null);
  const choice = chosen === null ? null : drawn.nodes[chosen]!;
  return (
    <div
      ref={stage}
      class={own ? `graph-stage ${own}` : 'graph-stage'}
      tabIndex={0}
      role="application"
      aria-roledescription="graph"
      aria-label={label}
      data-of={of}
      data-nodes={read ? drawn.nodes.length : undefined}
      data-edges={read ? drawn.edges.length : undefined}
      data-dims={dims}
      data-drawn={unable ? 'unable' : drawnIn === 3 ? 'deep' : drawnIn === 2 ? 'flat' : 'none'}
      data-chosen={choice?.id}
      data-laying={along !== null ? 'yes' : undefined}
      onPointerDown={(event) => (pressed.current = { x: event.clientX, y: event.clientY })}
      onPointerUp={(event) => {
        const was = pressed.current;
        pressed.current = null;
        if (!was || Math.hypot(event.clientX - was.x, event.clientY - was.y) > 5) return;
        const at = pointAt(event);
        stage.current?.focus({ preventScroll: true });
        choose(at, { info: at !== null });
      }}
      onPointerMove={(event) => {
        if (event.buttons !== 0) return;
        pointed(pointAt(event));
      }}
      onPointerLeave={() => pointed(null)}
    >
      <canvas key={dims} ref={canvas} class="graph-canvas" />
      <canvas key={`names-${dims}`} ref={writing} class="graph-names" />
      <div ref={marks} class="graph-marks" aria-hidden="true">
        {named.map((i) => (
          <span key={drawn.nodes[i]!.id} class="graph-name" data-node={drawn.nodes[i]!.id} data-at={i} hidden>
            {drawn.nodes[i]!.title}
          </span>
        ))}
      </div>
      {along !== null && read && drawn.nodes.length > 0 && !failed && !unable && (
        <div class="graph-said graph-laying" role="status">
          <p>
            Laying out {drawn.nodes.length.toLocaleString()} things… {Math.round(along * 100)}%
          </p>
        </div>
      )}
      {unable && (
        <div class="graph-said graph-unable" role="status">
          <p>{unable}</p>
          {onFlat && <button onClick={onFlat}>Show it flat</button>}
        </div>
      )}
      {children}
    </div>
  );
}

/**
 * Says on the stage where each name was written (`data-cx`, `data-cy`, where its thing is seen), and that one not
 * written is not (`hidden`): a name that did not fit beside another is still said where its thing is seen, where it is.
 */
function said(written: Map<number, [number, number]>, marks: HTMLDivElement | null, seen: (i: number) => { x: number; y: number } | null): void {
  if (!marks) return;
  for (const mark of marks.children as HTMLCollectionOf<HTMLElement>) {
    const i = Number(mark.dataset.at);
    const thing = written.has(i) ? null : seen(i);
    const at = written.get(i) ?? (thing ? ([Math.round(thing.x), Math.round(thing.y)] as [number, number]) : undefined);
    mark.hidden = !written.has(i);
    if (!at) continue;
    if (mark.dataset.cx !== String(at[0])) mark.dataset.cx = String(at[0]);
    if (mark.dataset.cy !== String(at[1])) mark.dataset.cy = String(at[1]);
  }
}
