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
// A frame shows a screen or a main component (D4): a component's frame is
// edited as a screen's is, and every instance of it, wherever it is,
// follows at once, keeping what each overrides.
//
// Every action is a command by name (`canvascommands.ts`), done by `act`,
// which the keymap runs by the keys bound to it (`keyed.ts`, the `canvas`
// context), so that every one is reached by keys, from the palette, and
// bound again in Settings › Keys. While the board moves nothing is drawn
// again but its transform: the view is kept in a ref and painted straight
// onto the board, the minimap and the zoom's words.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import { actsOn, commandNamed } from '../canvascommands.ts';
import { keysShown } from '../commands.ts';
import { keymap, mac } from '../keymapkept.ts';
import type { Point, Rect, View } from '../canvasview.ts';
import { bounds, centredOn, fit, mapped, onMap, panBy, placeNew, seen, stepped, toBoard, zoomAt, zoomTo } from '../canvasview.ts';
import { CANVAS, COMPONENTS, newScreen, SCREENS, unused } from '../designlib.ts';
import type { Library } from '../designrender.ts';
import { componentPage, screenPage } from '../designrender.ts';
import type { Page, Screen } from '../designscreen.ts';
import { breakpointKey, breakpointOfKey, canvasText, componentKey, componentOfKey, DEVICES, fileKeyOf, readCanvas, readScreen } from '../designscreen.ts';
import { breakpointAt, breakpointsOf } from '../designbreakpoints.ts';
import { readSite } from '../designsite.ts';
import type { Component } from '../designtree.ts';
import { readComponent } from '../designtree.ts';
import { toast } from '../store.ts';
import { CanvasSide } from './designinspector.tsx';
import { EditLayer, useEditor } from './designedit.tsx';
import { Layers } from './designlayers.tsx';
import type { Link } from './designlinks.tsx';
import { Links, linksOf } from './designlinks.tsx';
import { Player } from './designplayer.tsx';
import { takePlayAsked } from '../playasked.ts';
import { unusedFlow } from './designprotopanel.tsx';
import type { Flow } from '../designscreen.ts';
import { changed as interactionChanged, interactionsAt, withInteractions } from '../designinteract.ts';
import { DESIGNS } from '../designagent.ts';
import type { Ask } from '../designagent.ts';
import { AskDesigner, AsksStrip, MakingMarks, useAsks } from './designagent.tsx';
import { openRow } from './records.tsx';
import { canvasFaces, following as followView, lookingAt, savedByAnother } from '../designtogether.ts';
import { inksOf } from '../topiclive.ts';
import { me } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { TheirPointers, TheirSelections, useCanvasLive } from './designlive.tsx';
import { LiveFaces } from './topiclive.tsx';
import type { Pin } from './designpins.tsx';
import { CommentsPanel, NewPin, PinMark, PinThread, placeOf, usePins } from './designpins.tsx';
import { VersionsPanel } from './designversions.tsx';
import { SlideMark } from './slidemark.tsx';

/** How far a key moves a frame or the view, in pixels: a little, and with Shift more. */
const NUDGE = [1, 10];
const PAN = [60, 240];
const MAP = { width: 200, height: 128 };

export interface CanvasProps {
  project: string;
  library: Library;
  /** The canvas as it is written: none where the project has none yet. */
  text: string | null;
  /** Every screen's file as the daemon last said it is, by name. */
  texts: Record<string, string>;
  /** Every component's file as the daemon last said it is, by name. */
  componentTexts: Record<string, string>;
  writes: boolean;
  /** The site's file, where the project has one: the routes a prototype's taps may name. */
  site?: string | null;
  /** Opens a version of the design to look at (D8). */
  onVersion?: (name: string) => void;
  /** The version shown, read-only, where it is one: nobody is told this page is here. */
  version?: string;
}

/** The screen each route of a site draws, where its file reads. */
function routesOf(text: string | null): ReadonlyMap<string, string> | undefined {
  const read = text === null ? null : readSite(text, null);
  return read && !('wrong' in read) ? new Map(read.pages.map((page) => [page.route, page.screen])) : undefined;
}

/** What a frame shows, read: a screen, or a main component. */
type Shown = Screen | Component | { wrong: string };
/** How large a component's frame is drawn before what it draws is measured. */
const UNMEASURED = { width: 320, height: 160 };
/** How wide a component may be drawn on its own. */
const WIDEST = 1440;

export function CanvasView({ project, library, text, texts: screenTexts, componentTexts, writes, site, onVersion, version }: CanvasProps) {
  // Screens by their names and components by `component:<name>`: what a frame is known by (`componentKey`).
  const saved: Record<string, string> = { ...screenTexts, ...Object.fromEntries(Object.entries(componentTexts).map(([name, one]) => [componentKey(name), one])) };
  // How large each component's frame is: what it draws, measured as it is drawn.
  const [measured, setMeasured] = useState<Record<string, { width: number; height: number }>>({});
  const breakpoints = useMemo(() => breakpointsOf(library.tokens), [library.tokens]);
  // A screen framed at a breakpoint is drawn as wide as the breakpoint, as tall as its device.
  const sizeOf = (key: string, shown: Shown | undefined) => {
    if (componentOfKey(key) !== null) return measured[key] ?? UNMEASURED;
    const device = shown && 'device' in shown ? shown.device : DEVICES.phone!;
    const at = breakpoints.find((one) => one.name === breakpointOfKey(key));
    return at ? { width: Math.max(120, at.width), height: device.height } : device;
  };
  // A screen changed here is drawn as it was changed until the daemon has every save of it; then as the daemon says.
  const [changed, setChanged] = useState<Record<string, string>>({});
  const pending = useRef(new Map<string, number>());
  // What was written from here, each screen's last texts: the daemon saying one of them back is an echo, not news.
  const ours = useRef(new Map<string, string[]>());
  const texts: Record<string, string> = { ...saved };
  for (const [name, one] of Object.entries(changed)) {
    const echo = saved[name] === undefined || (ours.current.get(name) ?? []).includes(saved[name]!);
    if ((pending.current.get(name) ?? 0) > 0 || echo) texts[name] = one;
  }
  // Each screen read once for each text it has had, and drawn once for each text and theme.
  const reads = useRef({ tokens: null as unknown, cache: new Map<string, Shown>() });
  if (reads.current.tokens !== library.tokens) reads.current = { tokens: library.tokens, cache: new Map() };
  const screens = new Map<string, Shown>(
    Object.entries(texts).map(([name, one]) => {
      const key = `${name}\u0000${one}`;
      const component = componentOfKey(name);
      if (!reads.current.cache.has(key)) reads.current.cache.set(key, component !== null ? readComponent(component, one, library.tokens) : readScreen(name, one, library.tokens));
      return [name, reads.current.cache.get(key)!];
    }),
  );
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
  // A screen framed again at a breakpoint is the same file: its text and what it reads are its screen's.
  for (const key of new Set(pages.flatMap((one) => one.frames.map((frame) => frame.screen)))) {
    const file = fileKeyOf(key);
    if (file === key) continue;
    if (texts[file] !== undefined) texts[key] = texts[file]!;
    const shown = screens.get(file);
    if (shown) screens.set(key, shown);
  }
  const [selected, setSelected] = useState<string | null>(null);
  const [removing, setRemoving] = useState<string | null>(null);
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [minimap, setMinimap] = useState(true);
  // The prototype: its connections drawn and the inspector's Prototype tab; and the flow being played, where one is.
  const [mode, setMode] = useState<'design' | 'prototype'>('design');
  const [playing, setPlaying] = useState<{ flow: string; alone: boolean } | null>(() => {
    const asked = takePlayAsked();
    return asked !== null ? { flow: asked, alone: true } : null;
  });
  const [loads, setLoads] = useState(0);
  // The project's designer: what it is being asked here, and its cards (`designagent.tsx`).
  const [asking, setAsking] = useState<'new' | 'selection' | null>(null);
  const asks = useAsks(project);
  const openAsk = (ask: Ask) => void api.record(ask.id).then((row) => openRow(project, DESIGNS, row as never), () => undefined);
  const rects = (one: Page | null): Rect[] => (one?.frames ?? []).map((frame) => ({ x: frame.x, y: frame.y, ...sizeOf(frame.screen, screens.get(frame.screen)) }));

  const view = useRef<View>({ x: 48, y: 48, zoom: 0.5 });
  const board = useRef<HTMLDivElement>(null);
  const plane = useRef<HTMLDivElement>(null);
  const zoomSaid = useRef<HTMLSpanElement>(null);
  const map = useRef<HTMLDivElement>(null);
  const lastZoom = useRef(0);
  const boardSize = () => ({ width: board.current?.clientWidth ?? 0, height: board.current?.clientHeight ?? 0 });
  const textsNow = useRef(texts);
  textsNow.current = texts;
  const savedNow = useRef(saved);
  savedNow.current = saved;
  const editor = useEditor({
    project,
    writes,
    texts: () => textsNow.current,
    setText: (screen, one) => {
      edited.current = { screen: fileKeyOf(screen), at: Date.now() };
      // What the daemon said before this was changed here is no news either, said again later.
      const before = savedNow.current[screen];
      if (before !== undefined) ours.current.set(screen, [...(ours.current.get(screen) ?? []), before].slice(-50));
      textsNow.current = { ...textsNow.current, [screen]: one };
      setChanged((was) => ({ ...was, [screen]: one }));
    },
    saving: (screen, more, one) => {
      if (more && one !== undefined) ours.current.set(screen, [...(ours.current.get(screen) ?? []), one].slice(-50));
      pending.current.set(screen, (pending.current.get(screen) ?? 0) + (more ? 1 : -1));
      if (!more) setChanged((was) => ({ ...was }));
    },
    tokens: () => library.tokens,
    components: () => library.components,
    frames: () => pageNow.current?.frames ?? [],
    goToMain: (name) => goToMain(name),
    placeComponent: (name) => placeComponent(name, false),
    frameOf: (screen) => board.current?.querySelector<HTMLIFrameElement>(`iframe[data-screen="${CSS.escape(screen)}"]`) ?? null,
    view: () => view.current,
  });
  const chosen = editor.selection.value;

  // ---- Together (D8): who else is here, following them, comments pinned to a spot ----------------
  // A file somebody else saved: what was written of it here is no longer an echo (their text may be one this page wrote
  // before: an undo of theirs, a version restored), so the next text read of it is drawn. Not one the factory found by
  // looking at the folder (`savedByAnother`): taken for another's, this page's own save seen so had it draw the text
  // from before that save until the save was read back, and a key pressed meanwhile (a node moved back, card 677) was
  // worked on that text, came to nothing, and was never saved. Another program's edit found so is drawn all the same.
  useEvents(
    'project.file.changed',
    (event) => {
      const path = String(event.data?.path ?? '');
      if (event.data?.project !== project || !savedByAnother(event.source?.actor, me.value?.actor) || !path.endsWith('.json')) return;
      const key = path.startsWith(SCREENS) ? path.slice(SCREENS.length, -5) : path.startsWith(COMPONENTS) ? componentKey(path.slice(COMPONENTS.length, -5)) : null;
      if (key) ours.current.delete(key);
    },
    [project],
  );
  const live = useCanvasLive(project, version === undefined);
  const pins = usePins(project);
  const edited = useRef<{ screen: string; at: number } | null>(null);
  const [follow, setFollow] = useState<string | null>(null);
  const followNow = useRef(follow);
  followNow.current = follow;
  const [commenting, setCommenting] = useState(false);
  const [draft, setDraft] = useState<{ frame: string; node: string; x: number; y: number; px: number; py: number; at: Point } | null>(null);
  const [opened, setOpened] = useState<string | null>(null);
  const [panel, setPanel] = useState<'comments' | 'versions' | null>(null);
  const [resolvedShown, setResolvedShown] = useState(false);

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
  // What the pages are now, for what is done after a save of another file has come back.
  const pagesNow = useRef<Page[]>(pages);
  pagesNow.current = pages;
  /** Moves the view: by hand, which stops following anybody, or following them (`theirs`). */
  const go = (next: View, theirs = false) => {
    view.current = next;
    paint();
    if (!theirs && followNow.current) setFollow(null);
    live.say({ view: lookingAt(next, boardSize()) }, true);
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
    return frame ? { x: frame.x, y: frame.y, ...sizeOf(screen, screens.get(screen)) } : null;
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

  /** Takes the frame of `screen` off the page; with `screen` too, it off every page and its file into the Trash. */
  const takeAway = async (screen: string, whole: boolean) => {
    setRemoving(null);
    setSelected(null);
    editor.select(null);
    const next = pages.map((one) => (whole || one.id === page?.id ? { ...one, frames: one.frames.filter((frame) => frame.screen !== screen) } : one));
    await save(next);
    if (whole)
      await api.removeFile(project, `${SCREENS}${screen}.json`).catch((error: unknown) => toast(error instanceof ApiError ? error.message : String(error), true));
    board.current?.focus();
  };

  /** Shows the main component `name`: its frame, where a page has one, else one put on this page beside the rest. */
  const goToMain = (name: string) => {
    const key = componentKey(name);
    const on = pages.find((one) => one.frames.some((frame) => frame.screen === key));
    if (!on) return placeComponent(name, true);
    setPageId(on.id);
    setSelected(key);
    editor.select(null);
    const frame = on.frames.find((one) => one.screen === key)!;
    go(fit({ x: frame.x, y: frame.y, ...sizeOf(key, screens.get(key)) }, boardSize(), 2));
  };
  /** Puts the main component `name` on this page after the last frame, where no page has it; with `shown`, selected and in view. */
  const placeComponent = (name: string, shown: boolean) => {
    const key = componentKey(name);
    const now = pagesNow.current;
    const here = now.find((one) => one.id === pageNow.current?.id);
    if (!here || now.some((one) => one.frames.some((frame) => frame.screen === key))) return;
    const at = placeNew(rects(here));
    void save(now.map((one) => (one.id === here.id ? { ...one, frames: [...one.frames, { screen: key, ...at }] } : one)));
    if (!shown) return;
    setSelected(key);
    editor.select(null);
    go(fit({ ...at, ...UNMEASURED }, boardSize(), 2));
  };

  /** Does the command `id`, as its keys or its button ask: whether it did anything. */
  const act = (id: string): boolean => {
    const far = id.endsWith('-far');
    const more = far;
    const named = far ? id.slice(0, -'-far'.length) : id;
    act_(named, more);
    return true;
  };
  const act_ = (id: string, more: boolean) => {
    // What is done to the selected nodes is the editor's; with none selected, the frame's or the view's.
    if (editor.act(id, more)) return;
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
      case 'canvas.zoom-in':
        return go(zoomTo(view.current, stepped(view.current.zoom, true), middle()));
      case 'canvas.zoom-out':
        return go(zoomTo(view.current, stepped(view.current.zoom, false), middle()));
      case 'canvas.zoom-fit':
        return go(fit(bounds(rects(page)), boardSize(), 1));
      case 'canvas.zoom-selection': {
        const rect = selected ? frameRect(selected) : null;
        return rect && go(fit(rect, boardSize(), 2));
      }
      case 'canvas.zoom-actual':
        return go(zoomTo(view.current, 1, middle()));
      case 'canvas.left':
        return arrow(-1, 0);
      case 'canvas.right':
        return arrow(1, 0);
      case 'canvas.up':
        return arrow(0, -1);
      case 'canvas.down':
        return arrow(0, 1);
      case 'canvas.next-frame':
        return step(1);
      case 'canvas.previous-frame':
        return step(-1);
      case 'canvas.deselect':
        setCommenting(false);
        return setSelected(null);
      case 'canvas.remove':
        // Asked first: whether its screen goes too.
        if (selected && writes) setRemoving(selected);
        return;
      case 'design.focus-insert':
        return board.current?.closest('.canvas')?.querySelector<HTMLElement>('.canvas-insert [data-insert-component], .canvas-insert button')?.focus();
      case 'design.focus-inspector':
        return board.current?.closest('.canvas')?.querySelector<HTMLElement>('.canvas-inspector input, .canvas-inspector select')?.focus();
      case 'canvas.next-page':
        return pageAt(1);
      case 'canvas.previous-page':
        return pageAt(-1);
      case 'canvas.add-phone':
        return void addScreen('phone');
      case 'canvas.add-tablet':
        return void addScreen('tablet');
      case 'canvas.add-desktop':
        return void addScreen('desktop');
      case 'canvas.add-breakpoints':
        return addBreakpoints();
      case 'canvas.add-page': {
        if (!writes) return;
        const id = unused('page', pages.map((one) => one.id));
        setPageId(id);
        return void save([...pages, { id, name: `Page ${id.slice(5)}`, frames: [] }]);
      }
      case 'canvas.toggle-minimap':
        return setMinimap((was) => !was);
      case 'canvas.toggle-theme':
        return setTheme((was) => (was === 'light' ? 'dark' : 'light'));
      case 'canvas.focus-layers':
        return board.current?.closest('.canvas')?.querySelector<HTMLElement>('.canvas-layers button')?.focus();
      case 'canvas.toggle-prototype':
        return setMode((was) => (was === 'prototype' ? 'design' : 'prototype'));
      case 'design.add-interaction':
        return addInteraction();
      case 'canvas.add-flow': {
        const start = selected && componentOfKey(selected) === null ? selected : page?.frames.find((frame) => componentOfKey(frame.screen) === null)?.screen;
        if (!writes || !start || !page) return;
        setMode('prototype');
        return void setFlows([...(page.flows ?? []), { name: unusedFlow(page.flows ?? []), start }]);
      }
      case 'canvas.play':
        return play(null);
      case 'design.ask':
        return writes && setAsking('new');
      case 'design.change-selection':
        return writes && (editor.selection.value?.nodes.length ?? 0) > 0 && setAsking('selection');
      case 'design.preview-site':
        return void api.siteWay(project).then(
          (way) => window.open(way.path, '_blank', 'noopener'),
          (error: unknown) => toast(error instanceof ApiError ? error.message : String(error), true),
        );
      case 'design.comment':
        return writes && (setCommenting((was) => !was), setDraft(null));
      case 'canvas.toggle-comments':
        return setPanel((was) => (was === 'comments' ? null : 'comments'));
      case 'canvas.toggle-versions':
        return onVersion && setPanel((was) => (was === 'versions' ? null : 'versions'));
      case 'design.name-version':
        if (!onVersion || !writes) return;
        setPanel('versions');
        return requestAnimationFrame(() => board.current?.closest('.canvas')?.querySelector<HTMLInputElement>('.canvas-version-name input')?.focus());
      case 'design.publish':
        return writes && void api.publishSite(project).then(
          (done) => toast(`Published ${done.files.length} files to ${done.folder}/.${done.notes.length ? ` ${done.notes.join(' ')}` : ''}`),
          (error: unknown) => toast(error instanceof ApiError ? error.message : String(error), true),
        );
    }
  };
  /** A comment begun on the spot `at` of the frame `screen`: on the node under it, by where on that node. */
  const comment = (screen: string, at: Point) => {
    const frame = frameRect(screen);
    if (!frame) return;
    const node = editor.nodeAt(screen, at) ?? '';
    const rect = node ? editor.rectOf(screen, node) : null;
    const on = rect ?? frame;
    const round = Math.round;
    setCommenting(false);
    setOpened(null);
    setDraft({ frame: screen, node: rect ? node : '', x: round(at.x - on.x), y: round(at.y - on.y), px: round(at.x - frame.x), py: round(at.y - frame.y), at });
  };
  /** Shows a pin: its page, its frame in view, and its thread open. */
  const showPin = (pin: Pin) => {
    const on = pages.find((one) => one.frames.some((frame) => frame.screen === pin.frame));
    if (on) setPageId(on.id);
    const frame = on?.frames.find((one) => one.screen === pin.frame);
    // Its spot where the thread opened beside it is clear of the panel: left of it, or above it on a narrow board.
    const size = boardSize();
    const narrow = size.width < 640;
    const zoom = Math.max(view.current.zoom, 0.5);
    const spot = { x: narrow ? 16 : Math.max(16, (size.width - 316) / 2 - 150), y: narrow ? 40 : size.height / 3 };
    if (frame) go({ x: spot.x - (frame.x + pin.px) * zoom, y: spot.y - (frame.y + pin.py) * zoom, zoom });
    setOpened(pin.id);
  };
  // Where this page is, said as it changes: its page and what it has selected (the view and pointer as they move).
  useEffect(() => live.say({ page: page?.id ?? undefined, selection: chosen ? { screen: chosen.screen, nodes: chosen.nodes } : null }), [page?.id, chosen]);
  // Following somebody: the view goes where theirs goes, until it is moved by hand (`go`), or they go.
  const leader = live.others.find((one) => one.client === follow);
  useEffect(() => {
    if (!follow) return;
    if (!leader) return setFollow(null);
    if (leader.canvas.page && leader.canvas.page !== page?.id && pages.some((one) => one.id === leader.canvas.page)) setPageId(leader.canvas.page);
    if (leader.canvas.view) go(followView(leader.canvas.view, boardSize()), true);
  }, [follow, leader?.canvas.view, leader?.canvas.page]);
  useEffect(() => live.say({ following: follow }), [follow]);
  /**
   * Where each pin is drawn now; a pin on a frame edited here a moment ago whose node moved keeps where it is now as its
   * last place, so that it stays there should its node be taken away.
   */
  const pinsHere = (page?.frames ?? []).flatMap((frame) =>
    pins
      .filter((pin) => pin.frame === frame.screen && (resolvedShown || !pin.resolved || pin.id === opened))
      .map((pin) => {
        let tree: unknown = null;
        try {
          tree = JSON.parse(texts[fileKeyOf(frame.screen)] ?? '');
        } catch {
          tree = null;
        }
        return { pin, at: placeOf(pin, tree, frame, editor.rectOf) };
      }),
  );
  useEffect(() => {
    const now = edited.current;
    if (!writes || !now || Date.now() - now.at > 5000) return;
    for (const { pin, at } of pinsHere) {
      const frame = frameRect(pin.frame);
      if (at.gone || !frame || fileKeyOf(pin.frame) !== now.screen) continue;
      const [px, py] = [Math.round(at.x - frame.x), Math.round(at.y - frame.y)];
      if (Math.abs(px - pin.px) > 2 || Math.abs(py - pin.py) > 2) void api.setRecord(pin.id, { px, py }).catch(() => undefined);
    }
  }, [loads, pins]);
  const making = asks.filter((ask) => ask.status === 'making').map((ask) => ({ agent: ask.agent || 'designer', frames: ask.screens }));
  const mine = me.value?.actor ?? '';
  const inks = inksOf([mine, ...live.others.map((one) => one.by), ...making.map((one) => `agent:${one.agent}`)]);
  const faces = canvasFaces(
    live.others.map((one) => ({ ...one, selection: one.canvas.selection ?? null, frame: one.canvas.pointer?.frame ?? null })),
    mine,
    making,
  ).map((face) => ({ ...face, ink: inks.get(face.by)! }));
  const pressFace = (face: (typeof faces)[number]) => {
    if (face.client) return setFollow((was) => (was === face.client ? null : face.client));
    const frame = face.frames.map(frameRect).find(Boolean);
    if (frame) go(fit(frame, boardSize(), 2));
  };

  /**
   * The selected screen framed again at each breakpoint it is not drawn at
   * yet, side by side after it: each frame as wide as its breakpoint, its
   * edits that breakpoint's (`designbreakpoints.ts`).
   */
  const addBreakpoints = () => {
    const key = selected ?? editor.selection.value?.screen ?? null;
    if (!writes || !page || !key || componentOfKey(key) !== null || breakpoints.length === 0) return;
    const file = fileKeyOf(key);
    const shown = screens.get(file);
    const own = shown && 'device' in shown ? breakpointAt(breakpoints, shown.device.width)?.name : null;
    const there = new Set(page.frames.map((frame) => frame.screen));
    const first = page.frames.find((frame) => frame.screen === file) ?? page.frames.find((frame) => frame.screen === key);
    if (!first) return;
    let x = Math.max(...page.frames.filter((frame) => fileKeyOf(frame.screen) === file).map((frame) => frame.x + sizeOf(frame.screen, shown).width)) + 80;
    const added = [...breakpoints].reverse().flatMap((one) => {
      const at = breakpointKey(file, one.name);
      if (one.name === own || there.has(at)) return [];
      const frame = { screen: at, x, y: first.y };
      x += Math.max(120, one.width) + 80;
      return [frame];
    });
    if (added.length) void save(pages.map((one) => (one.id === page.id ? { ...one, frames: [...one.frames, ...added] } : one)));
  };
  /** The flows of the page shown, as the Prototype tab changes them. */
  const setFlows = (flows: Flow[]) => withPage((one) => ({ ...one, flows }));
  /** Plays `flow`, or the flow of the selected frame, or the page's first; where the page has none, from the frame selected or the first. */
  const play = (flow: string | null) => {
    const flows = page?.flows ?? [];
    const chosen = flow ?? flows.find((one) => one.start === selected)?.name ?? flows[0]?.name;
    if (chosen) return setPlaying({ flow: chosen, alone: false });
    const start = selected && componentOfKey(selected) === null ? selected : page?.frames.find((frame) => componentOfKey(frame.screen) === null)?.screen;
    if (start) setPlaying({ flow: `\u0000${start}`, alone: false });
  };
  /** A tap that goes to another screen given to the selected node, where one is: the first other frame of the page, with a dissolve. */
  const addInteraction = () => {
    const now = editor.selection.value;
    const id = now?.nodes.length === 1 ? now.nodes[0]! : null;
    let tree: Record<string, unknown> | null = null;
    try {
      tree = now ? (JSON.parse(texts[now.screen] ?? '') as Record<string, unknown>) : null;
    } catch {
      tree = null;
    }
    if (!now || !id || !tree || !writes) return;
    setMode('prototype');
    const to = page?.frames.map((frame) => frame.screen).find((one) => one !== now.screen && componentOfKey(one) === null) ?? now.screen;
    const list = interactionsAt(tree as never, id);
    const fresh = interactionChanged({ on: 'tap', do: 'back' }, 'do', 'navigate', { screen: componentOfKey(to) === null ? to : null, node: null, variant: null });
    editor.apply(now.screen, (was) => withInteractions(was, id, [...list, fresh]), [id]);
  };
  /** A connection's end dragged onto another frame: the interaction goes there instead. */
  const retarget = (link: Link, to: string) => {
    editor.apply(link.screen, (was) => withInteractions(was, link.key, interactionsAt(was, link.key).map((one, at) => (at === link.index ? { ...one, to } : one))));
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
  const onBoard = (event: { clientX: number; clientY: number }): Point => toBoard(view.current, local(event));
  const down = (event: PointerEvent) => {
    if ((event.target as Element).closest('.edit-text')) return;
    const handle = (event.target as Element).closest<HTMLElement>('[data-handle]');
    if (handle && event.button === 0) {
      editor.resizeFrom(handle.dataset.handle!, onBoard(event));
      board.current?.setPointerCapture(event.pointerId);
      pointers.current.set(event.pointerId, local(event));
      return;
    }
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
    if (commenting && event.button === 0 && frame) return comment(frame.dataset.frame!, onBoard(event));
    if (event.button === 0 && !space.current && frame) {
      const screen = frame.dataset.frame!;
      setSelected(screen);
      // A press on what a frame shows is the editor's; a frame is dragged by its name.
      if (!(event.target as Element).closest('[data-frame-label]')) {
        if (editor.press(screen, onBoard(event), event.shiftKey)) return;
      } else editor.select(null);
      const placed = page?.frames.find((one) => one.screen === screen);
      if (placed && writes) drag.current = { kind: 'frame', screen, from: at, at: { x: placed.x, y: placed.y }, element: frame, moved: false };
      return;
    }
    if (event.button === 0 && !space.current) {
      setSelected(null);
      editor.select(null);
    }
    if (event.button === 0 || event.button === 1) {
      event.preventDefault();
      drag.current = { kind: 'pan', from: at, view: view.current };
    }
  };
  const move = (event: PointerEvent) => {
    const point = onBoard(event);
    live.say({ pointer: { x: Math.round(point.x), y: Math.round(point.y), frame: (event.target as Element).closest<HTMLElement>('[data-frame]')?.dataset.frame } }, true);
    if (editor.dragging()) return editor.drag(onBoard(event));
    if (!pointers.current.has(event.pointerId)) {
      // Nothing pressed: what a press would select is outlined, with its name.
      const frame = (event.target as Element).closest<HTMLElement>('[data-frame]');
      const label = (event.target as Element).closest('[data-frame-label]');
      if (event.pointerType !== 'touch') editor.hoverAt(frame && !label ? frame.dataset.frame! : null, onBoard(event));
      return;
    }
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
    if (editor.dragging()) return editor.release();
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
  // Space held pans; every other key is the keymap's, which runs the canvas's commands by `act`.
  const key = (event: KeyboardEvent) => {
    if ((event.target as HTMLElement).closest('input, textarea, select')) return;
    if (event.key === ' ') {
      space.current = event.type === 'keydown';
      board.current?.classList.toggle('panning', space.current);
      event.preventDefault();
    }
  };
  const root = useRef<HTMLDivElement>(null);
  const acts = useRef(act);
  acts.current = act;
  useEffect(() => (root.current ? actsOn(root.current, (id) => acts.current(id)) : undefined), []);

  /** A component's frame made as large as what it draws: its page lays it out by its own size (`componentPage`). */
  const measure = (key: string, shown: HTMLIFrameElement) => {
    const body = shown.contentDocument?.body;
    if (!body) return;
    // Measured with room to grow, and put back at once: what it draws may have become wider since.
    shown.width = String(WIDEST);
    const box = body.getBoundingClientRect();
    const size = { width: Math.max(40, Math.ceil(box.width)), height: Math.max(24, Math.ceil(box.height)) };
    shown.width = String(size.width);
    setMeasured((was) => (was[key]?.width === size.width && was[key]?.height === size.height ? was : { ...was, [key]: size }));
  };

  // ---- What is drawn ------------------------------------------------------------------
  const pictures = useRef({ library: null as unknown, theme, cache: new Map<string, string>() });
  if (pictures.current.library !== library || pictures.current.theme !== theme) pictures.current = { library, theme, cache: new Map() };
  const drawn = new Map<string, string>();
  for (const [name, screen] of screens) {
    if ('wrong' in screen || fileKeyOf(name) !== name) continue;
    // A component's frame is drawn again as any component changes: one it holds an instance of may have.
    const key = `${name}\u0000${texts[name]}${'device' in screen ? '' : `\u0000${library.components.size}`}`;
    if (!pictures.current.cache.has(key)) pictures.current.cache.set(key, 'device' in screen ? screenPage(screen.root, library, theme) : componentPage(screen, library, theme));
    drawn.set(name, pictures.current.cache.get(key)!);
  }
  const drawnKey = [...drawn.values()].join('\u0001').length + [...drawn.keys()].join();
  // Where what is selected is drawn is read again whenever a frame is drawn again.
  useEffect(() => editor.mark(), [drawnKey]);

  // The connections, read from where each node is drawn in its frame: again as a frame is drawn, or the page changes.
  const links = mode === 'prototype' && loads >= 0 ? linksOf(page, texts, library, frameRect, (one) => board.current?.querySelector<HTMLIFrameElement>(`iframe[data-screen="${CSS.escape(one)}"]`) ?? null) : [];
  if (wrong) return <p class="design-wrong" role="alert">{wrong}</p>;
  // What a button says of its keys is what the keymap binds now, the person's own included.
  const bound = keymap.value.bindings.filter((one) => one.context === 'canvas');
  const keysOf = (id: string) => bound.filter((one) => one.command === id).map((one) => keysShown(one.keys, mac).map((press) => press.join('+')).join(' '));
  const said = (id: string) => {
    const command = commandNamed(id);
    const keys = keysOf(id)[0];
    return command ? `${command.title}${keys ? ` (${keys})` : ''}` : id;
  };
  const button = (id: string, label: string) => (
    <button type="button" class="canvas-tool" title={said(id)} aria-label={commandNamed(id)?.title} onClick={() => act(id)}>
      {label}
    </button>
  );
  const frames = rects(page);
  return (
    <div ref={root} class="canvas" data-theme-drawn={theme}>
      <div class="canvas-pages view-tabs-list" role="tablist" aria-label="Pages">
        {pages.map((one) => (
          <button key={one.id} type="button" role="tab" aria-selected={one.id === page?.id} class="view-tab" onClick={() => setPageId(one.id)}>
            {one.name}
          </button>
        ))}
        {writes && button('canvas.add-page', '+')}
        <span class="grow" />
        <LiveFaces faces={faces} onFace={(face) => pressFace(faces.find((one) => one.by === face.by)!)} pressed={live.others.find((one) => one.client === follow)?.by ?? null} />
        <SlideMark />
      </div>
      <div class={`canvas-main${commenting ? ' commenting' : ''}`}>
        <Layers
          pages={pages}
          page={page}
          screens={screens}
          selected={selected}
          picked={chosen}
          onPage={setPageId}
          onFrame={(screen) => {
            setSelected(screen);
            editor.select(null);
          }}
          onNode={(screen, node, adding) => {
            setSelected(screen);
            editor.select(adding && chosen?.screen === screen ? { screen, nodes: chosen.nodes.includes(node) ? chosen.nodes.filter((one) => one !== node) : [...chosen.nodes, node] } : { screen, nodes: [node] });
          }}
        />
        <div
          ref={board}
          class="canvas-board"
          tabIndex={0}
          role="application"
          aria-label="Canvas"
          aria-roledescription="design canvas"
          aria-keyshortcuts={bound.map((one) => keysShown(one.keys, mac).map((press) => press.join('+')).join(' ')).join(' ')}
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={up}
          onPointerCancel={up}
          onPointerLeave={() => live.say({ pointer: null })}
          onKeyDown={key}
          onKeyUp={key}
          onDblClick={(event) => {
            // The board held the pointer, so what was pressed twice is found by where it was.
            const under = document.elementsFromPoint(event.clientX, event.clientY);
            const frame = under.find((one) => one.matches('[data-frame]')) as HTMLElement | undefined;
            const mark = under.find((one) => one.closest('[data-frame-label], .edit-text, [data-handle]'));
            if (frame && !mark) editor.deeper(frame.dataset.frame!, onBoard(event));
          }}
          onAuxClick={(event) => event.preventDefault()}
        >
          <div ref={plane} class="canvas-plane">
            {page?.frames.map((frame) => {
              const screen = screens.get(frame.screen);
              const size = sizeOf(frame.screen, screen);
              const component = componentOfKey(frame.screen);
              const title = screen && !('wrong' in screen) ? (screen.title ?? component ?? frame.screen) : (component ?? frame.screen);
              const html = drawn.get(fileKeyOf(frame.screen));
              const at = breakpointOfKey(frame.screen) ?? (screen && 'device' in screen ? breakpointAt(breakpoints, size.width)?.name : null) ?? null;
              return (
                <div key={frame.screen} class={`canvas-frame${component !== null ? ' canvas-frame-component' : ''}`} data-frame={frame.screen} aria-selected={selected === frame.screen} style={{ left: `${frame.x}px`, top: `${frame.y}px`, width: `${size.width}px`, height: `${size.height}px` }}>
                  <div class="canvas-frame-label" data-frame-label>
                    {component !== null ? <span aria-label="Main component">◆ </span> : null}
                    {title} {component === null && <span class="faint">{`${size.width}×${size.height}`}</span>}
                    {component === null && at !== null && <span class="canvas-frame-breakpoint" data-breakpoint={at}>{at}</span>}
                  </div>
                  {html ? (
                    <iframe
                      class="canvas-drawn"
                      data-screen={frame.screen}
                      title={`${title} frame`}
                      sandbox="allow-same-origin"
                      srcdoc={html}
                      width={size.width}
                      height={size.height}
                      tabIndex={-1}
                      onLoad={(event) => {
                        if (component !== null) measure(frame.screen, event.currentTarget);
                        editor.mark();
                        setLoads((was) => was + 1);
                      }}
                    />
                  ) : (
                    <p class="canvas-missing">{screen && 'wrong' in screen ? screen.wrong : component !== null ? `There is no component called ${component}.` : `There is no screen called ${frame.screen}.`}</p>
                  )}
                </div>
              );
            })}
            <EditLayer editor={editor} writes={writes} />
            {mode === 'prototype' && <Links page={page} links={links} writes={writes} toBoard={onBoard} rectOf={frameRect} onRetarget={retarget} />}
            <MakingMarks asks={asks} frames={(page?.frames ?? []).map((frame) => ({ screen: frame.screen, rect: frameRect(frame.screen)! }))} onOpen={openAsk} />
            <TheirSelections others={live.others.filter((one) => !one.canvas.page || one.canvas.page === page?.id)} rectOf={editor.rectOf} frames={new Set(page?.frames.map((frame) => frame.screen) ?? [])} />
            {pinsHere.map(({ pin, at }) => (
              <PinMark key={pin.id} pin={pin} at={at} open={opened === pin.id} onOpen={(one) => (setDraft(null), setOpened(opened === one.id ? null : one.id))} />
            ))}
            {pinsHere
              .filter(({ pin }) => pin.id === opened)
              .map(({ pin, at }) => (
                <PinThread key={pin.id} pin={pin} at={at} writes={writes} onClose={() => (setOpened(null), board.current?.focus())} />
              ))}
            {draft && (
              <NewPin
                project={project}
                draft={draft}
                onDone={(id) => {
                  setDraft(null);
                  setOpened(id);
                  if (!id) board.current?.focus();
                }}
              />
            )}
            <TheirPointers others={live.others} page={page?.id ?? null} />
          </div>
          <AsksStrip asks={asks} onOpen={openAsk} />
          {page && page.frames.length === 0 && <p class="canvas-empty muted">No frames on this page. {writes ? 'Add a screen: Alt+1 a phone, Alt+2 a tablet, Alt+3 a desktop.' : ''}</p>}
          <div class="canvas-tools" onPointerDown={(event) => event.stopPropagation()}>
            {button('canvas.zoom-out', '−')}
            <span ref={zoomSaid} class="canvas-zoom" aria-live="off" />
            {button('canvas.zoom-in', '+')}
            {button('canvas.zoom-fit', 'Fit')}
            {button('canvas.zoom-selection', 'Selection')}
            {writes && button('canvas.add-phone', '+ Phone')}
            {writes && button('canvas.add-tablet', '+ Tablet')}
            {writes && button('canvas.add-desktop', '+ Desktop')}
            {writes && breakpoints.length > 0 && button('canvas.add-breakpoints', '+ Breakpoints')}
            {button('canvas.toggle-theme', theme === 'light' ? 'Dark' : 'Light')}
            {button('canvas.toggle-prototype', mode === 'prototype' ? 'Design' : 'Prototype')}
            {button('canvas.play', '▶ Play')}
            {button('canvas.toggle-minimap', 'Map')}
            {writes && button('design.ask', 'Ask designer')}
            {writes && chosen && chosen.nodes.length > 0 && button('design.change-selection', 'Change with designer')}
            {writes && (
              <button type="button" class="canvas-tool" title={said('design.comment')} aria-label="Comment" aria-pressed={commenting} onClick={() => act('design.comment')}>
                Comment
              </button>
            )}
            {button('canvas.toggle-comments', 'Comments')}
            {onVersion && button('canvas.toggle-versions', 'Versions')}
          </div>
          {follow && leader && (
            <p class="canvas-following" role="status">
              Following {leader.name}: move the board to stop.
            </p>
          )}
          {panel === 'comments' && <CommentsPanel pins={pins} shown={resolvedShown} onShown={setResolvedShown} onOpen={(pin) => ((pin.resolved && setResolvedShown(true)), showPin(pin))} onClose={() => setPanel(null)} />}
          {panel === 'versions' && onVersion && <VersionsPanel project={project} writes={writes} onOpen={onVersion} onClose={() => setPanel(null)} />}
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
          {asking && (
            <AskDesigner
              project={project}
              selection={asking === 'selection' ? editor.selection.value : null}
              onClose={() => {
                setAsking(null);
                board.current?.focus();
              }}
            />
          )}
          {removing && (
            <div class="canvas-ask" role="dialog" aria-label={`Take ${removing} away`} onPointerDown={(event) => event.stopPropagation()}>
              <p>Take {screens.get(removing) && !('wrong' in screens.get(removing)!) ? ((screens.get(removing) as Screen).title ?? removing) : removing} off this page, or remove its screen too?</p>
              <div class="canvas-ask-acts">
                <button type="button" onClick={() => void takeAway(removing, false)}>
                  Off the page
                </button>
                <button type="button" class="danger" onClick={() => void takeAway(removing, true)}>
                  Remove its screen too
                </button>
                <button type="button" onClick={() => (setRemoving(null), board.current?.focus())}>
                  Cancel
                </button>
              </div>
            </div>
          )}
        </div>
        <CanvasSide editor={editor} texts={texts} library={library} writes={writes} mode={mode} onMode={setMode} page={page} onFlows={setFlows} onPlay={play} />
      </div>
      {playing && (
        <Player
          library={library}
          texts={texts}
          flows={playing.flow.startsWith('\u0000') ? [{ name: playing.flow.slice(1), start: playing.flow.slice(1) }] : (pages.find((one) => one.flows?.some((flow) => flow.name === playing.flow)) ?? page)?.flows ?? []}
          flow={playing.flow.startsWith('\u0000') ? playing.flow.slice(1) : playing.flow}
          routes={routesOf(site ?? null)}
          alone={playing.alone}
          theme={theme}
          onFlow={(flow) => setPlaying({ ...playing, flow })}
          onClose={() => {
            setPlaying(null);
            board.current?.focus();
          }}
        />
      )}
    </div>
  );
}
