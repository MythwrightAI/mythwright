// The Canvas of a project's Design page (`docs/working/design.md`): the
// pages of `design/canvas.json` as tabs, each a board of frames, every
// frame a screen drawn live at its device's size by the one renderer, in
// a frame of its own that runs nothing. Panned with Space and a drag, the
// middle button, a drag on the empty board, a wheel or two fingers;
// zoomed with Ctrl and the wheel, a pinch, the keys and the buttons, about
// the point under the pointer. Frames are selected and moved, and saved
// where they are left; the layers (`designlayers.tsx`) say every page,
// frame and node, and a node chosen there is outlined in its frame. A
// minimap shows the board and what of it is seen.
//
// Every action is a command by name (`canvascommands.ts`), done by `act`,
// so that every one is reached by keys. While the board moves nothing is
// drawn again but its transform: the view is kept in a ref and painted
// straight onto the board, the minimap and the zoom's words.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import { CANVAS_COMMANDS, commandNamed, commandOf } from '../canvascommands.ts';
import type { Point, Rect, View } from '../canvasview.ts';
import { bounds, centredOn, fit, mapped, onMap, panBy, placeNew, seen, stepped, zoomAt, zoomTo } from '../canvasview.ts';
import { CANVAS, newScreen, SCREENS, unused } from '../designlib.ts';
import type { Library } from '../designrender.ts';
import { nodeElement, screenPage } from '../designrender.ts';
import type { Page, Screen } from '../designscreen.ts';
import { canvasText, DEVICES, readCanvas } from '../designscreen.ts';
import { toast } from '../store.ts';
import { Layers } from './designlayers.tsx';

/** How far a key moves a frame or the view, in pixels: a little, and with Shift more. */
const NUDGE = [1, 10];
const PAN = [60, 240];
const MAP = { width: 200, height: 128 };

export interface CanvasProps {
  project: string;
  library: Library;
  /** Every screen of the project, as it reads. */
  screens: ReadonlyMap<string, Screen | { wrong: string }>;
  /** The canvas as it is written: none where the project has none yet. */
  text: string | null;
  writes: boolean;
}

const sizeOf = (screen: Screen | { wrong: string } | undefined) => ('device' in (screen ?? {}) ? (screen as Screen).device : DEVICES.phone!);

export function CanvasView({ project, library, screens, text, writes }: CanvasProps) {
  const read = useMemo(() => (text === null ? [] : readCanvas(text, null)), [text]);
  const wrong = 'wrong' in read ? read.wrong : null;
  const [pages, setPages] = useState<Page[]>([]);
  const moving = useRef(false);
  // What is written is what is drawn, but while something is being moved here.
  useEffect(() => {
    if (!moving.current && !('wrong' in read)) setPages(read.length ? read : [{ id: 'page-1', name: 'Page 1', frames: [] }]);
  }, [read]);
  const [pageId, setPageId] = useState<string | null>(null);
  const page = pages.find((one) => one.id === pageId) ?? pages[0] ?? null;
  const [selected, setSelected] = useState<string | null>(null);
  const [picked, setPicked] = useState<{ screen: string; node: string } | null>(null);
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [minimap, setMinimap] = useState(true);
  const rects = (one: Page | null): Rect[] => (one?.frames ?? []).map((frame) => ({ x: frame.x, y: frame.y, ...sizeOf(screens.get(frame.screen)) }));

  const view = useRef<View>({ x: 48, y: 48, zoom: 0.5 });
  const board = useRef<HTMLDivElement>(null);
  const plane = useRef<HTMLDivElement>(null);
  const zoomSaid = useRef<HTMLSpanElement>(null);
  const map = useRef<HTMLDivElement>(null);
  const lastZoom = useRef(0);
  const boardSize = () => ({ width: board.current?.clientWidth ?? 0, height: board.current?.clientHeight ?? 0 });

  /** Puts the view on the board, the minimap and the zoom's words, and nothing else. */
  const paint = () => {
    const { x, y, zoom } = view.current;
    if (plane.current) {
      plane.current.style.transform = `translate(${x}px, ${y}px) scale(${zoom})`;
      if (zoom !== lastZoom.current) plane.current.style.setProperty('--zoom', String(zoom));
    }
    lastZoom.current = zoom;
    if (zoomSaid.current) zoomSaid.current.textContent = `${Math.round(zoom * 100)}%`;
    const box = map.current;
    if (box) {
      const frames = rects(pageNow.current);
      const where = mapped(frames, view.current, boardSize(), MAP);
      box.querySelectorAll<HTMLElement>('[data-map-frame]').forEach((one, at) => place(one, onMap(where, frames[at] ?? { x: 0, y: 0, width: 0, height: 0 })));
      const shown = box.querySelector<HTMLElement>('[data-map-seen]');
      if (shown) place(shown, onMap(where, seen(view.current, boardSize())));
      box.dataset.scale = String(where.scale);
    }
  };
  const place = (one: HTMLElement, rect: Rect) => {
    one.style.transform = `translate(${rect.x}px, ${rect.y}px)`;
    one.style.width = `${Math.max(1, rect.width)}px`;
    one.style.height = `${Math.max(1, rect.height)}px`;
  };
  const pageNow = useRef<Page | null>(null);
  pageNow.current = page;
  const go = (next: View) => {
    view.current = next;
    paint();
  };
  // A page is first shown fitted.
  const fitted = useRef<string | null>(null);
  useEffect(() => {
    if (!page || fitted.current === page.id || !board.current) return paint();
    fitted.current = page.id;
    go(fit(bounds(rects(page)), boardSize(), 1));
  });

  const save = async (next: Page[]) => {
    setPages(next);
    if (!writes) return;
    try {
      await api.writeFile(project, CANVAS, canvasText(next));
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    }
  };
  const withPage = (change: (one: Page) => Page) => page && save(pages.map((one) => (one.id === page.id ? change(one) : one)));
  const moveFrame = (screen: string, dx: number, dy: number) =>
    withPage((one) => ({ ...one, frames: one.frames.map((frame) => (frame.screen === screen ? { ...frame, x: frame.x + dx, y: frame.y + dy } : frame)) }));
  const frameRect = (screen: string): Rect | null => {
    const frame = page?.frames.find((one) => one.screen === screen);
    return frame ? { x: frame.x, y: frame.y, ...sizeOf(screens.get(screen)) } : null;
  };
  const middle = (): Point => ({ x: boardSize().width / 2, y: boardSize().height / 2 });

  const addScreen = async (preset: 'phone' | 'tablet' | 'desktop') => {
    if (!writes || !page) return;
    const name = unused(preset, [...screens.keys()]);
    const title = `${preset[0]!.toUpperCase()}${preset.slice(1)} ${name.slice(preset.length + 1)}`;
    const at = placeNew(rects(page));
    try {
      await api.newFile(project, `${SCREENS}${name}.json`, `${JSON.stringify(newScreen(name, title, preset, library.tokens), null, 2)}\n`);
      await save(pages.map((one) => (one.id === page.id ? { ...one, frames: [...one.frames, { screen: name, ...at }] } : one)));
      setSelected(name);
      go(fit(bounds([...rects(page), { ...at, ...DEVICES[preset]! }]), boardSize(), 1));
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    }
  };

  /** Does the command `id`, as its keys or its button ask. */
  const act = (id: string, more = false) => {
    const order = page?.frames.map((frame) => frame.screen) ?? [];
    const step = (by: number) => {
      if (!order.length) return;
      const at = selected === null ? (by > 0 ? -1 : 0) : order.indexOf(selected);
      const next = order[(at + by + order.length) % order.length]!;
      setSelected(next);
      const rect = frameRect(next);
      if (rect) go(fit(rect, boardSize(), view.current.zoom));
    };
    const arrow = (dx: number, dy: number) => {
      if (selected && writes) moveFrame(selected, dx * NUDGE[more ? 1 : 0]!, dy * NUDGE[more ? 1 : 0]!);
      else go(panBy(view.current, -dx * PAN[more ? 1 : 0]!, -dy * PAN[more ? 1 : 0]!));
    };
    const pageAt = (by: number) => {
      const at = pages.findIndex((one) => one.id === page?.id);
      const next = pages[(at + by + pages.length) % pages.length];
      if (next) setPageId(next.id);
    };
    switch (id) {
      case 'canvas.zoomIn':
        return go(zoomTo(view.current, stepped(view.current.zoom, true), middle()));
      case 'canvas.zoomOut':
        return go(zoomTo(view.current, stepped(view.current.zoom, false), middle()));
      case 'canvas.zoomFit':
        return go(fit(bounds(rects(page)), boardSize(), 1));
      case 'canvas.zoomSelection': {
        const rect = selected ? frameRect(selected) : null;
        return rect && go(fit(rect, boardSize(), 2));
      }
      case 'canvas.zoomActual':
        return go(zoomTo(view.current, 1, middle()));
      case 'canvas.left':
        return arrow(-1, 0);
      case 'canvas.right':
        return arrow(1, 0);
      case 'canvas.up':
        return arrow(0, -1);
      case 'canvas.down':
        return arrow(0, 1);
      case 'canvas.nextFrame':
        return step(1);
      case 'canvas.previousFrame':
        return step(-1);
      case 'canvas.deselect':
        setPicked(null);
        return setSelected(null);
      case 'canvas.removeFrame':
        if (!selected || !writes) return;
        setSelected(null);
        return withPage((one) => ({ ...one, frames: one.frames.filter((frame) => frame.screen !== selected) }));
      case 'canvas.nextPage':
        return pageAt(1);
      case 'canvas.previousPage':
        return pageAt(-1);
      case 'canvas.addPhone':
        return void addScreen('phone');
      case 'canvas.addTablet':
        return void addScreen('tablet');
      case 'canvas.addDesktop':
        return void addScreen('desktop');
      case 'canvas.addPage': {
        if (!writes) return;
        const id = unused('page', pages.map((one) => one.id));
        setPageId(id);
        return void save([...pages, { id, name: `Page ${id.slice(5)}`, frames: [] }]);
      }
      case 'canvas.toggleMinimap':
        return setMinimap((was) => !was);
      case 'canvas.toggleTheme':
        return setTheme((was) => (was === 'light' ? 'dark' : 'light'));
      case 'canvas.focusLayers':
        return board.current?.closest('.canvas')?.querySelector<HTMLElement>('.canvas-layers button')?.focus();
    }
  };

  // ---- The pointer and the wheel -------------------------------------------------
  const space = useRef(false);
  const pointers = useRef(new Map<number, Point>());
  const drag = useRef<null | { kind: 'pan'; from: Point; view: View } | { kind: 'frame'; screen: string; from: Point; at: Point; element: HTMLElement; moved: boolean } | { kind: 'pinch'; distance: number; centre: Point; view: View }>(null);
  const local = (event: { clientX: number; clientY: number }): Point => {
    const box = board.current!.getBoundingClientRect();
    return { x: event.clientX - box.left, y: event.clientY - box.top };
  };
  const pinchOf = () => {
    const [a, b] = [...pointers.current.values()];
    return a && b ? { distance: Math.hypot(a.x - b.x, a.y - b.y), centre: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 } } : null;
  };
  const down = (event: PointerEvent) => {
    const at = local(event);
    pointers.current.set(event.pointerId, at);
    board.current?.setPointerCapture(event.pointerId);
    board.current?.focus({ preventScroll: true });
    const pinch = pinchOf();
    if (pinch) {
      drag.current = { kind: 'pinch', ...pinch, view: view.current };
      return;
    }
    const frame = (event.target as HTMLElement).closest<HTMLElement>('[data-frame]');
    if (event.button === 0 && !space.current && frame) {
      const screen = frame.dataset.frame!;
      setSelected(screen);
      const placed = page?.frames.find((one) => one.screen === screen);
      if (placed && writes) drag.current = { kind: 'frame', screen, from: at, at: { x: placed.x, y: placed.y }, element: frame, moved: false };
      return;
    }
    if (event.button === 0 && !space.current) setSelected(null);
    if (event.button === 0 || event.button === 1) {
      event.preventDefault();
      drag.current = { kind: 'pan', from: at, view: view.current };
    }
  };
  const move = (event: PointerEvent) => {
    if (!pointers.current.has(event.pointerId)) return;
    const at = local(event);
    pointers.current.set(event.pointerId, at);
    const now = drag.current;
    if (!now) return;
    if (now.kind === 'pinch') {
      const pinch = pinchOf();
      if (!pinch) return;
      const zoomed = zoomAt(now.view, pinch.distance / Math.max(1, now.distance), now.centre);
      return go(panBy(zoomed, pinch.centre.x - now.centre.x, pinch.centre.y - now.centre.y));
    }
    if (now.kind === 'pan') return go(panBy(now.view, at.x - now.from.x, at.y - now.from.y));
    const dx = (at.x - now.from.x) / view.current.zoom;
    const dy = (at.y - now.from.y) / view.current.zoom;
    if (!now.moved && Math.hypot(at.x - now.from.x, at.y - now.from.y) < 3) return;
    now.moved = true;
    moving.current = true;
    now.element.style.left = `${now.at.x + dx}px`;
    now.element.style.top = `${now.at.y + dy}px`;
  };
  const up = (event: PointerEvent) => {
    pointers.current.delete(event.pointerId);
    const now = drag.current;
    drag.current = null;
    if (now?.kind === 'frame' && now.moved) {
      const at = local(event);
      moving.current = false;
      const [dx, dy] = [Math.round((at.x - now.from.x) / view.current.zoom), Math.round((at.y - now.from.y) / view.current.zoom)];
      moveFrame(now.screen, dx, dy);
    }
  };
  useEffect(() => {
    const element = board.current;
    if (!element) return;
    // Not passive: a wheel over the board moves the board, never the page.
    const wheel = (event: WheelEvent) => {
      event.preventDefault();
      if (event.ctrlKey || event.metaKey) go(zoomAt(view.current, Math.exp(-event.deltaY * 0.01), local(event)));
      else go(panBy(view.current, -event.deltaX, -event.deltaY));
    };
    element.addEventListener('wheel', wheel, { passive: false });
    return () => element.removeEventListener('wheel', wheel);
  }, []);
  const key = (event: KeyboardEvent) => {
    if ((event.target as HTMLElement).closest('input, textarea, select')) return;
    if (event.key === ' ') {
      space.current = event.type === 'keydown';
      board.current?.classList.toggle('panning', space.current);
      event.preventDefault();
      return;
    }
    if (event.type !== 'keydown') return;
    const command = commandOf(event);
    if (!command) return;
    event.preventDefault();
    act(command.id, command.more);
  };

  // ---- What is drawn ------------------------------------------------------------------
  const drawn = useMemo(() => {
    const pages = new Map<string, string>();
    for (const [name, screen] of screens) if (!('wrong' in screen)) pages.set(name, screenPage(screen.root, library, theme));
    return pages;
  }, [screens, library, theme]);
  // The node picked from the layers outlined in its frame, and in none other.
  const outline = (frame: HTMLIFrameElement | null, screen: string) => {
    const doc = frame?.contentDocument;
    if (!doc) return;
    doc.querySelectorAll('[data-picked]').forEach((one) => one.removeAttribute('data-picked'));
    if (picked?.screen === screen) nodeElement(doc, picked.node)?.setAttribute('data-picked', '');
  };
  useEffect(() => {
    board.current?.querySelectorAll<HTMLIFrameElement>('iframe[data-screen]').forEach((frame) => outline(frame, frame.dataset.screen!));
  }, [picked, drawn]);

  if (wrong) return <p class="design-wrong" role="alert">{wrong}</p>;
  const said = (id: string) => {
    const command = commandNamed(id);
    return command ? `${command.title} (${command.keys[0]?.said})` : id;
  };
  const button = (id: string, label: string) => (
    <button type="button" class="canvas-tool" title={said(id)} aria-label={commandNamed(id)?.title} onClick={() => act(id)}>
      {label}
    </button>
  );
  const frames = rects(page);
  return (
    <div class="canvas" data-theme-drawn={theme}>
      <div class="canvas-pages view-tabs-list" role="tablist" aria-label="Pages">
        {pages.map((one) => (
          <button key={one.id} type="button" role="tab" aria-selected={one.id === page?.id} class="view-tab" onClick={() => setPageId(one.id)}>
            {one.name}
          </button>
        ))}
        {writes && button('canvas.addPage', '+')}
      </div>
      <div class="canvas-main">
        <Layers
          pages={pages}
          page={page}
          screens={screens}
          selected={selected}
          picked={picked}
          onPage={setPageId}
          onFrame={(screen) => {
            setSelected(screen);
            setPicked(null);
          }}
          onNode={(screen, node) => {
            setSelected(screen);
            setPicked({ screen, node });
          }}
        />
        <div
          ref={board}
          class="canvas-board"
          tabIndex={0}
          role="application"
          aria-label="Canvas"
          aria-roledescription="design canvas"
          aria-keyshortcuts={CANVAS_COMMANDS.flatMap((command) => command.keys.map((keys) => keys.said)).join(' ')}
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={up}
          onPointerCancel={up}
          onKeyDown={key}
          onKeyUp={key}
          onAuxClick={(event) => event.preventDefault()}
        >
          <div ref={plane} class="canvas-plane">
            {page?.frames.map((frame) => {
              const screen = screens.get(frame.screen);
              const size = sizeOf(screen);
              const title = screen && !('wrong' in screen) ? (screen.title ?? frame.screen) : frame.screen;
              const html = drawn.get(frame.screen);
              return (
                <div key={frame.screen} class="canvas-frame" data-frame={frame.screen} aria-selected={selected === frame.screen} style={{ left: `${frame.x}px`, top: `${frame.y}px`, width: `${size.width}px`, height: `${size.height}px` }}>
                  <div class="canvas-frame-label">
                    {title} <span class="faint">{`${size.width}×${size.height}`}</span>
                  </div>
                  {html ? (
                    <iframe class="canvas-drawn" data-screen={frame.screen} title={`${title} frame`} sandbox="allow-same-origin" srcdoc={html} width={size.width} height={size.height} tabIndex={-1} onLoad={(event) => outline(event.currentTarget, frame.screen)} />
                  ) : (
                    <p class="canvas-missing">{screen && 'wrong' in screen ? screen.wrong : `There is no screen called ${frame.screen}.`}</p>
                  )}
                </div>
              );
            })}
          </div>
          {page && page.frames.length === 0 && <p class="canvas-empty muted">No frames on this page. {writes ? 'Add a screen: Alt+1 a phone, Alt+2 a tablet, Alt+3 a desktop.' : ''}</p>}
          <div class="canvas-tools" onPointerDown={(event) => event.stopPropagation()}>
            {button('canvas.zoomOut', '−')}
            <span ref={zoomSaid} class="canvas-zoom" aria-live="off" />
            {button('canvas.zoomIn', '+')}
            {button('canvas.zoomFit', 'Fit')}
            {button('canvas.zoomSelection', 'Selection')}
            {writes && button('canvas.addPhone', '+ Phone')}
            {writes && button('canvas.addTablet', '+ Tablet')}
            {writes && button('canvas.addDesktop', '+ Desktop')}
            {button('canvas.toggleTheme', theme === 'light' ? 'Dark' : 'Light')}
            {button('canvas.toggleMinimap', 'Map')}
          </div>
          {minimap && (
            <div
              ref={map}
              class="canvas-map"
              aria-label="Minimap"
              role="img"
              style={{ width: `${MAP.width}px`, height: `${MAP.height}px` }}
              onPointerDown={(event) => {
                event.stopPropagation();
                const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
                const where = mapped(frames, view.current, boardSize(), MAP);
                go(centredOn(view.current, where, { x: event.clientX - box.left, y: event.clientY - box.top }, boardSize()));
              }}
            >
              {frames.map((_, at) => (
                <span key={at} class="canvas-map-frame" data-map-frame aria-selected={page?.frames[at]?.screen === selected} />
              ))}
              <span class="canvas-map-seen" data-map-seen />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
