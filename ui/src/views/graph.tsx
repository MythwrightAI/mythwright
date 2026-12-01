// The Graph tab: the workspace the side panel is of, its wikis' pages, its
// projects' documents, cards and records, and what links them, drawn as
// dots and lines, flat or in three dimensions, as Obsidian draws a vault.
//
// It is read once (`graph.ts`) and again whenever the daemon says something
// that may change it, never on a timer; where each thing stands is worked
// out by `graphlayout.ts`, a frame at a time while it moves and not at all
// once it is still, and kept with the tab, so that a tab shown again, or a
// graph read again, is where it was. A thing pressed opens the drawer with
// what is known of it (`graphinfo.tsx`). The keyboard goes from a thing to
// the one linked to it nearest the way of the arrow, Enter opens its
// drawer, Escape closes it, and `/` goes to the filter: each a command of
// the `graph` context (`graphcommands.ts`).
//
// Flat is drawn on a canvas here (`graphdraw.ts`); three dimensions by
// three.js, loaded the first time it is asked for (`graph3d.ts`), and where
// this browser cannot draw it, that is said in a sentence over the stage.
// The names of the things are words on the page laid over the drawing, so
// that they are the page's letters in any theme, and a check finds them.

import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { held } from '../chosen.ts';
import { coalesce } from '../events.ts';
import { drawnOf, FOLLOWED, graphApi, KIND_CALLED, KINDS, namedAlways, pagedOf, touches, toward } from '../graph.ts';
import type { Drawn, Kind, Read, Way } from '../graph.ts';
import { controlGraph } from '../graphcommands.ts';
import { Flat, hitOf, lookNow } from '../graphdraw.ts';
import type { Shown, Surface } from '../graphdraw.ts';
import { Layout } from '../graphlayout.ts';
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
/** Up to how many things every name is drawn; past it, the most linked and whatever is pointed at or chosen. */
const ALL_NAMED = 60;
const MOST_NAMED = 14;
/** How long a frame may spend moving the layout, in milliseconds. */
const FRAME = 12;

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
  const [hovered, setHovered] = useState<number | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [unable, setUnable] = useState<string | null>(null);
  // What it is drawn in once that is made: what the stage says, which a check waits for.
  const [drawnIn, setDrawnIn] = useState<0 | 2 | 3>(0);
  const narrowed = project !== null && space?.projects.includes(project) ? project : null;
  const asking = `${space?.id ?? ''}|${narrowed ?? ''}`;
  const read = kept?.of === asking ? kept.read : null;

  // Read as it is shown, again for whatever may change it, and of two readings on their way only the last asked is kept.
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
  useEvents(FOLLOWED, (event) => space && touches(event, space.projects) && again(), [again, space], again);

  const drawn = useMemo(() => drawnOf(read, kinds, sought), [read, kinds, sought]);
  const chosen = chosenId === null ? null : (drawn.index.get(chosenId) ?? null);

  // Where each stands: one layout for as long as the same things are linked the same way, in as many dimensions as shown.
  const shape = useMemo(() => `${dims}|${drawn.nodes.map((one) => one.id).join(' ')}|${drawn.edges.map((one) => `${one.from}>${one.to}`).join(' ')}`, [drawn, dims]);
  const was = useKeptRef<{ shape: string; at: Record<number, [string, number[]][]> }>('graph.was', { shape: '', at: {} });
  const laid = useRef<{ shape: string; layout: Layout } | null>(null);
  if (laid.current?.shape !== shape) {
    const before = laid.current?.layout;
    const stood = before && before.dims === dims ? before.where() : new Map(was.current.at[dims] ?? []);
    const layout = new Layout(
      drawn.nodes.map((one) => one.id),
      drawn.edges.map((one) => [one.from, one.to]),
      dims,
      SEED,
      stood.size > 0 ? stood : undefined,
    );
    // The same graph as when the tab was left: as it was left, still.
    if (!before && was.current.shape === shape) layout.alpha = 0;
    laid.current = { shape, layout };
  }
  const layout = laid.current.layout;

  const stage = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const labels = useRef<HTMLDivElement>(null);
  const seek = useRef<HTMLInputElement>(null);
  const surface = useRef<Surface | null>(null);
  const shown = useRef<Shown>({ drawn, layout, chosen, hovered });
  shown.current = { drawn, layout, chosen, hovered };

  // One frame asked for at a time; the layout moved as far as a frame allows, drawn, and the names put by their things.
  const frame = useRef(0);
  const [painter] = useState(() => {
    const step = () => {
      frame.current = 0;
      const now = shown.current;
      const drawing = surface.current;
      if (!drawing) return;
      const began = performance.now();
      while (!now.layout.settled && performance.now() - began < FRAME) now.layout.tick();
      if (!drawing.touched) drawing.fit(now);
      drawing.draw(now);
      placeNames(now, drawing, labels.current);
      if (stage.current) stage.current.dataset.settled = now.layout.settled ? 'yes' : 'no';
      if (!now.layout.settled) paint();
      else was.current = { shape: laid.current?.shape ?? '', at: { ...was.current.at, [now.layout.dims]: [...now.layout.where()] } };
    };
    // Still once a frame asked for is drawn with nothing moving: a canvas sized again is blank until then.
    const paint = () => {
      if (stage.current) stage.current.dataset.settled = 'no';
      frame.current ||= requestAnimationFrame(step);
    };
    return paint;
  });
  useEffect(() => () => cancelAnimationFrame(frame.current), []);
  useEffect(painter, [drawn, layout, chosen, hovered]);

  // The drawing, made for the dimensions shown, and let go of when they change or the tab closes.
  useLayoutEffect(() => {
    const at = canvas.current;
    const room = stage.current;
    if (!at || !room) return;
    let gone = false;
    setUnable(null);
    setDrawnIn(0);
    const made = (drawing: Surface) => {
      surface.current = drawing;
      setDrawnIn(drawing.dims);
      const box = room.getBoundingClientRect();
      drawing.resize(box.width, box.height);
      painter();
    };
    if (dims === 2) made(new Flat(at, lookNow(), painter));
    else
      void deepPart()
        .then((part) => {
          if (gone) return;
          if (!part.canDraw()) return setUnable(WEBGL_SAID);
          made(new part.Deep(at, lookNow(), painter));
        })
        .catch((err: unknown) => !gone && setUnable(`3D could not be drawn here: ${err instanceof Error ? err.message : String(err)}`));
    const sized = new ResizeObserver(([entry]) => {
      if (!entry || !surface.current) return;
      surface.current.resize(entry.contentRect.width, entry.contentRect.height);
      painter();
    });
    sized.observe(room);
    // Drawn again among the page's colours as the theme or the light changes.
    const told = () => {
      surface.current?.look(lookNow());
      painter();
    };
    window.addEventListener('themechange', told);
    return () => {
      gone = true;
      sized.disconnect();
      window.removeEventListener('themechange', told);
      surface.current?.dispose();
      surface.current = null;
    };
  }, [dims]);

  const choose = (i: number | null, how: { info?: boolean; centre?: boolean } = {}) => {
    const node = i === null ? null : drawn.nodes[i]!;
    setChosenId(node?.id ?? null);
    if (node && (how.info || oursOpen())) openInfo(node);
    // Brought to the middle where it is near the edge or out of sight, after which the graph is no longer fitted as it moves.
    if (node && i !== null && how.centre && surface.current) {
      const seen = surface.current.seen(shown.current, i);
      const room = stage.current?.getBoundingClientRect();
      if (!seen || !room || seen.x < 40 || seen.y < 40 || seen.x > room.width - 40 || seen.y > room.height - 40) {
        surface.current.centre(shown.current, i);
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
      const seen = (i: number): [number, number] => {
        const at = surface.current?.seen(shown.current, i);
        return at ? [at.x, at.y] : [layout.at(i)[0] ?? 0, layout.at(i)[1] ?? 0];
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
    return hitOf(surface.current, shown.current, event.clientX - room.left, event.clientY - room.top);
  };
  const named = useMemo(() => namesShown(drawn, chosen, hovered), [drawn, chosen, hovered]);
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
          const at = pointAt(event);
          if (at !== hovered) setHovered(at);
        }}
        onPointerLeave={() => hovered !== null && setHovered(null)}
      >
        <canvas key={dims} ref={canvas} class="graph-canvas" />
        <div ref={labels} class="graph-names" aria-hidden="true">
          {named.map((i) => (
            <span key={drawn.nodes[i]!.id} class="graph-name" data-node={drawn.nodes[i]!.id} data-strong={i === chosen || i === hovered ? 'yes' : undefined}>
              {drawn.nodes[i]!.title}
            </span>
          ))}
        </div>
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

/** The things whose names are drawn: every one in a small graph; else the most linked, and what is chosen and pointed at, those first. */
function namesShown(drawn: Drawn, chosen: number | null, hovered: number | null): number[] {
  const first = [chosen, hovered].filter((one): one is number => one !== null);
  const rest = drawn.nodes.length <= ALL_NAMED ? drawn.nodes.map((_, i) => i) : [...namedAlways(drawn, MOST_NAMED)];
  return [...new Set([...first, ...rest])];
}

/** The widths of the names, measured once each: what keeps two names from being drawn over each other. */
const widths = new WeakMap<Element, number>();

/** Puts each name under its thing, where it is seen now, leaving out one that would lie over a name put before it. */
function placeNames(now: Shown, drawing: Surface, names: HTMLDivElement | null): void {
  if (!names) return;
  const taken: [number, number, number, number][] = [];
  const lit = now.hovered ?? now.chosen;
  for (const element of names.children as HTMLCollectionOf<HTMLElement>) {
    const i = now.drawn.index.get(element.dataset.node ?? '');
    const seen = i === undefined ? null : drawing.seen(now, i);
    if (i === undefined || !seen) {
      element.hidden = true;
      continue;
    }
    let width = widths.get(element);
    if (width === undefined) {
      element.hidden = false;
      width = element.offsetWidth;
      widths.set(element, width);
    }
    const left = seen.x - width / 2;
    const top = seen.y + seen.r + 3;
    const box: [number, number, number, number] = [left, top, left + width, top + 16];
    const over = taken.some(([l, t, r, b]) => box[0] < r && box[2] > l && box[1] < b && box[3] > t);
    element.hidden = over && element.dataset.strong !== 'yes';
    if (element.hidden) continue;
    taken.push(box);
    element.style.transform = `translate(${Math.round(left)}px, ${Math.round(top)}px)`;
    element.dataset.cx = String(Math.round(seen.x));
    element.dataset.cy = String(Math.round(seen.y));
    element.classList.toggle('graph-name-dim', lit !== null && i !== lit && !now.drawn.ins[lit]!.includes(i) && !now.drawn.outs[lit]!.includes(i));
  }
}
