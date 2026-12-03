// The Graph tab: the workspace the side panel is of, its wikis' pages, its
// projects' documents, cards and records, and what links them, drawn as
// dots and lines, flat or in three dimensions, as Obsidian draws a vault.
//
// It is read once (`graph.ts`) and again only where the daemon says
// something that changes its shape (a thing or a link made or taken away),
// never on a timer; a thing given a new title is named anew where it is
// drawn, and nothing else moves. Where each thing stands is worked out in
// a worker (`graphwork.ts`, through `graphlaid.ts`), so that the page's
// frames are never held by it: a graph laid out for the first time is
// drawn once it is still, and one read again moves only what changed. It
// is kept with the tab, so that a tab shown again is where it was. A
// thing pressed opens the drawer with what is known of it
// (`graphinfo.tsx`). The keyboard goes from a thing to the one linked to
// it nearest the way of the arrow, Enter opens its drawer, Escape closes
// it, and `/` goes to the filter: each a command of the `graph` context
// (`graphcommands.ts`).
//
// Flat is drawn on a canvas here (`graphdraw.ts`); three dimensions by
// three.js, loaded the first time it is asked for (`graph3d.ts`), and where
// this browser cannot draw it, that is said in a sentence over the stage.
// The names of the things are written on a canvas of their own over the
// drawing (`graphnames.ts`), and said on the stage where each was written.
// What the pointer is over is found by where each thing was last seen
// (`graphseen.ts`) and is no state of the page's: the pointer moving draws
// the two canvases again and nothing else.

import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { held } from '../chosen.ts';
import { countDrawn } from '../drawn.ts';
import { coalesce } from '../events.ts';
import { drawnOf, FOLLOWED, graphApi, KIND_CALLED, KINDS, pagedOf, touched, toward } from '../graph.ts';
import type { Drawn, Kind, Read, Way } from '../graph.ts';
import { controlGraph } from '../graphcommands.ts';
import { Flat, litOf, lookNow } from '../graphdraw.ts';
import type { Look, Shown, Surface } from '../graphdraw.ts';
import { Laid, merged } from '../graphlaid.ts';
import type { Stood, Told } from '../graphlaid.ts';
import { Names, namesShown } from '../graphnames.ts';
import { phone } from '../phone.ts';
import { workspaces } from '../spaces.ts';
import { drawer, projects } from '../store.ts';
import type { Drawer } from '../store.ts';
import { Empty, Pills, useEvents } from '../ui.tsx';
import { openedOut } from './drawerout.tsx';
import { GraphInfo, graphNow, livesSaid } from './graphinfo.tsx';
import { useKept, useKeptRef } from './returned.tsx';
import { signs } from './signs.tsx';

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

/** The drawers this page opened: put away or changed by it, and nobody else's. */
const ours = new WeakSet<Drawer>();
const oursOpen = () => drawer.value !== null && ours.has(drawer.value);

function openInfo(node: { id: string; title: string } & Parameters<typeof pagedOf>[0]): void {
  const made: Drawer = { title: node.title, body: () => <GraphInfo id={node.id} />, page: pagedOf(node) ?? undefined };
  ours.add(made);
  drawer.value = made;
}

const WEBGL_SAID = '3D cannot be drawn here: this browser has no WebGL 2, or it is turned off.';

export function GraphView() {
  const all = workspaces.value;
  const of = held.value;
  const space = (of.kind === 'space' ? all.find((one) => one.id === of.id) : undefined) ?? all.find((one) => one.usual) ?? all[0] ?? null;
  const [project, setProject] = useKept<string | null>('graph.project', null);
  const [kinds, setKinds] = useKept<Kind[]>('graph.kinds', [...KINDS]);
  const [sought, setSought] = useKept('graph.sought', '');
  const [dims, setDims] = useKept<2 | 3>('graph.dims', 2);
  const [kept, setKept] = useKept<{ of: string; read: Read } | null>('graph.read', null);
  const [chosenId, setChosenId] = useKept<string | null>('graph.chosen', null);
  const [failed, setFailed] = useState<string | null>(null);
  const [unable, setUnable] = useState<string | null>(null);
  // What it is drawn in once that is made: what the stage says, which a check waits for.
  const [drawnIn, setDrawnIn] = useState<0 | 2 | 3>(0);
  // How far along a first layout has come and that it was drawn, and that a thing was named anew: each drawn again.
  const [, setTold] = useState(0);
  const redraw = () => setTold((n) => n + 1);
  const narrowed = project !== null && space?.projects.includes(project) ? project : null;
  const asking = `${space?.id ?? ''}|${narrowed ?? ''}`;
  const read = kept?.of === asking ? kept.read : null;

  // Read as it is shown, again for whatever changes its shape, and of two readings on their way only the last asked is kept.
  const asked = useRef(0);
  const readNow = useMemo(
    () => () => {
      if (!space) return;
      const mine = ++asked.current;
      graphApi.read(space.id, narrowed).then(
        (got) => {
          if (mine !== asked.current) return;
          setKept({ of: asking, read: got });
          setFailed(null);
        },
        (err) => mine === asked.current && setFailed(err instanceof Error ? err.message : String(err)),
      );
    },
    [asking],
  );
  useEffect(readNow, [readNow]);
  const again = useMemo(() => coalesce(readNow, 250), [readNow]);

  const drawn = useMemo(() => drawnOf(read, kinds, sought), [read, kinds, sought]);
  const chosen = chosenId === null ? null : (drawn.index.get(chosenId) ?? null);
  const now = useRef({ read, drawn, chosen, dims, sought });
  now.current = { read, drawn, chosen, dims, sought };

  // A thing given a new title is named anew where it is drawn: nothing is read, and nothing moves.
  const retitled = (id: string, title: string) => {
    const { read: had, drawn: shown, sought: seeking } = now.current;
    const node = had?.nodes.find((one) => one.id === id);
    if (!had || !node || node.title === title) return;
    node.title = title;
    const i = shown.index.get(id);
    if (i !== undefined) shown.nodes[i]!.title = title;
    // Filtered by title, it may be drawn or not now: what is drawn is worked out again.
    if (seeking.trim() !== '') setKept({ of: asking, read: { ...had } });
    else redraw();
    painter();
  };
  useEvents(
    FOLLOWED,
    (event) => {
      if (!space) return;
      const touch = touched(event, space.projects, now.current.read?.tables);
      if (touch === 'shape') again();
      else if (touch) retitled(touch.titled, touch.title);
    },
    [again, space],
    again,
  );

  // Where each stands: laid out by the worker for as long as the same things are linked the same way, in as many dimensions as shown.
  const shape = useMemo(() => `${dims}|${drawn.nodes.map((one) => one.id).join(' ')}|${drawn.edges.map((one) => `${one.from}>${one.to}`).join(' ')}`, [drawn, dims]);
  const was = useKeptRef<{ shape: string; at: Partial<Record<2 | 3, Stood>> }>('graph.was', { shape: '', at: {} });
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
  const seek = useRef<HTMLInputElement>(null);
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
        said(writer.names.draw(shown, drawing, named, writer.look, litOf(shown)), marks.current);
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
  useEffect(painter, [drawn, chosen]);

  // The drawing, made for the dimensions shown, and let go of when they change or the tab closes.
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
    const told = () => {
      const next = lookNow();
      surface.current?.look(next);
      if (names.current) {
        names.current.names.look();
        names.current.look = next;
      }
      painter();
    };
    window.addEventListener('themechange', told);
    return () => {
      gone = true;
      watched.disconnect();
      window.removeEventListener('themechange', told);
      surface.current?.dispose();
      surface.current = null;
      names.current = null;
    };
  }, [dims]);

  const choose = (i: number | null, how: { info?: boolean; centre?: boolean } = {}) => {
    const node = i === null ? null : drawn.nodes[i]!;
    setChosenId(node?.id ?? null);
    if (node && (how.info || oursOpen())) openInfo(node);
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

  // What the drawer reads of the graph, and how a link in it goes to its thing here.
  graphNow.value = { drawn, spaceName: space?.name ?? '', go: (id) => choose(drawn.index.get(id) ?? null, { info: true, centre: true }) };
  useEffect(() => () => void (graphNow.value = null), []);

  // Each command of the graph, done here.
  const act = (id: string): boolean => {
    const way = /^graph\.(left|right|up|down)$/.exec(id)?.[1] as Way | undefined;
    if (way) {
      if (drawn.nodes.length === 0) return false;
      if (chosen === null) {
        choose(firstOf(drawn), { centre: true });
        return true;
      }
      const shown = shownNow();
      const seen = (i: number): [number, number] => {
        const at = surface.current?.seen(shown, i);
        return at ? [at.x, at.y] : [shown.pos?.[i * dims] ?? 0, shown.pos?.[i * dims + 1] ?? 0];
      };
      const next = toward(drawn, chosen, way, seen);
      if (next !== null) choose(next, { centre: true });
      return true;
    }
    switch (id) {
      case 'graph.drawer':
        if (chosen === null) return false;
        openInfo(drawn.nodes[chosen]!);
        return true;
      case 'graph.page': {
        const page = chosen === null ? null : pagedOf(drawn.nodes[chosen]!);
        if (page) openedOut(page);
        return page !== null;
      }
      case 'graph.clear':
        if (oursOpen()) drawer.value = null;
        else if (chosen !== null) choose(null);
        else return false;
        return true;
      case 'graph.filter':
        seek.current?.focus();
        seek.current?.select();
        return true;
      case 'graph.dims':
        setDims(dims === 2 ? 3 : 2);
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
        return false;
    }
  };
  const acting = useRef(act);
  acting.current = act;
  useEffect(() => (stage.current ? controlGraph(stage.current, (id) => acting.current(id)) : undefined), []);

  // A press on a thing (not a drag) chooses it and opens its drawer; the pointer over one lights what is beside it.
  const pressed = useRef<{ x: number; y: number } | null>(null);
  const pointAt = (event: PointerEvent) => {
    const room = stage.current?.getBoundingClientRect();
    if (!room || !surface.current) return null;
    return surface.current.hit(shownNow(), event.clientX - room.left, event.clientY - room.top);
  };
  const pointed = (at: number | null) => {
    if (at === hovered.current) return;
    hovered.current = at;
    painter();
  };
  // The names the stage says where they were written, of what is chosen and the most linked (`said`).
  const named = namesShown(drawn, chosen, null);
  const choice = chosen === null ? null : drawn.nodes[chosen]!;
  const toggled = (kind: Kind) => setKinds(kinds.includes(kind) ? kinds.filter((one) => one !== kind) : KINDS.filter((one) => one === kind || kinds.includes(one)));
  const counts = useMemo(() => Object.fromEntries(KINDS.map((kind) => [kind, (read?.nodes ?? []).filter((one) => one.kind === kind).length])), [read]);

  if (!space) {
    return (
      <div class="graph-view">
        <div class="view-head">
          <h1>Graph</h1>
        </div>
        <Empty title="There is no workspace to draw yet" />
      </div>
    );
  }
  return (
    <div class="graph-view">
      <div class="view-head graph-head">
        <h1>
          Graph <span class="faint graph-of">{space.name}</span>
        </h1>
        <Pills
          value={String(dims) as '2' | '3'}
          options={[
            ['2', '2D'],
            ['3', '3D'],
          ]}
          onChange={(next) => setDims(next === '3' ? 3 : 2)}
        />
        <select class="graph-project" aria-label="Project" value={narrowed ?? ''} onChange={(event) => setProject((event.target as HTMLSelectElement).value || null)}>
          <option value="">Every project</option>
          {space.projects.map((id) => (
            <option key={id} value={id}>
              {projects.value.find((one) => one.id === id)?.name ?? id}
            </option>
          ))}
        </select>
        <div class="graph-kinds" role="group" aria-label="Kinds">
          {KINDS.map((kind) => (
            <button key={kind} class="graph-kind" data-kind={kind} aria-pressed={kinds.includes(kind)} onClick={() => toggled(kind)}>
              <span class="graph-dot" data-kind={kind} />
              {KIND_CALLED[kind].many}
              <span class="faint">{counts[kind] ?? 0}</span>
            </button>
          ))}
        </div>
        <input
          ref={seek}
          class="graph-seek"
          type="search"
          placeholder="Filter by title"
          aria-label="Filter by title"
          value={sought}
          onInput={(event) => setSought((event.target as HTMLInputElement).value)}
          onKeyDown={(event) => {
            // Enter goes to the graph at the first thing found; Escape back to it as it is.
            if (event.key === 'Enter' || event.key === 'Escape') {
              event.preventDefault();
              event.stopPropagation();
              if (event.key === 'Enter' && drawn.nodes.length > 0) choose(firstOf(drawn), { centre: true });
              stage.current?.focus();
            }
          }}
        />
      </div>
      <div
        ref={stage}
        class="graph-stage"
        tabIndex={0}
        role="application"
        aria-roledescription="graph"
        aria-label={`Graph of ${space.name}: ${drawn.nodes.length} things, ${drawn.edges.length} links. Arrows go from thing to thing, Enter says more, / filters.`}
        data-of={space.id}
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
            <button onClick={() => setDims(2)}>Show it flat</button>
          </div>
        )}
        {failed && (
          <div class="graph-said" role="alert">
            <p>The graph could not be read: {failed}</p>
            <button onClick={readNow}>Try again</button>
          </div>
        )}
        {read && drawn.nodes.length === 0 && !failed && (
          <div class="graph-said">
            <p>{read.nodes.length === 0 ? 'Nothing here links yet: write a page, a document, a card or a record, and it is drawn here.' : 'Nothing is shown with these filters.'}</p>
          </div>
        )}
        <p class="graph-status" aria-live="polite">
          {choice ? (
            <>
              <span class="graph-dot" data-kind={choice.kind} />
              <strong class="truncate">{choice.title}</strong>
              <span class="faint truncate">{livesSaid(choice, space.name)}</span>
            </>
          ) : (
            <span class="faint">{phone.value ? (dims === 3 ? 'Drag to turn · pinch to zoom' : 'Drag to move · pinch to zoom') : dims === 3 ? 'Drag to turn · scroll to zoom · arrows go from thing to thing' : 'Drag to move · scroll to zoom · arrows go from thing to thing'}</span>
          )}
        </p>
        <span class="graph-mark faint" aria-hidden="true">
          {signs.graph(14)}
        </span>
      </div>
    </div>
  );
}

/** Where the keyboard begins in a graph nothing is chosen in: the most linked thing. */
function firstOf(drawn: Drawn): number {
  let best = 0;
  drawn.nodes.forEach((node, i) => {
    const best_ = drawn.nodes[best]!;
    if (node.links_in + node.links_out > best_.links_in + best_.links_out) best = i;
  });
  return best;
}

/** Says on the stage where each name was written (`data-cx`, `data-cy`, where its thing is seen), and that one not written is not. */
function said(written: Map<number, [number, number]>, marks: HTMLDivElement | null): void {
  if (!marks) return;
  for (const mark of marks.children as HTMLCollectionOf<HTMLElement>) {
    const at = written.get(Number(mark.dataset.at));
    mark.hidden = !at;
    if (!at) continue;
    if (mark.dataset.cx !== String(at[0])) mark.dataset.cx = String(at[0]);
    if (mark.dataset.cy !== String(at[1])) mark.dataset.cy = String(at[1]);
  }
}
