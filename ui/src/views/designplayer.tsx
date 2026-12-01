// The player a flow of a design is played in (D5, `docs/working/design.md`,
// *Prototypes*): the flow's first screen drawn at a phone's, a tablet's or
// a desktop's size, and what its nodes do as they are tapped, hovered,
// pressed, waited on and keyed: another screen gone to through a
// transition, an overlay opened over it (in the middle, or under what
// opened it, on a backdrop that closes it), closed, back, a node scrolled
// to, an instance's variant swapped while it is hovered or pressed, a link
// opened. Restart, Back, the device and the flow are chosen above it, and
// the flow's screens are listed beside it; every one of those is a command
// of the `player` context (`canvascommands.ts`, `PLAYER_COMMANDS`), heard
// after the prototype's own keys.
//
// Each screen is drawn by the one renderer into a frame of its own that
// runs nothing; a layer over them takes every press, finds what is under
// it in the frame's document (as the canvas does), and does what that
// says. Transitions are the frames animated (`designplay.ts`, `layered`);
// smart animate tweens each node matched by its id between two screens
// (`tweened`). The pure part is `designplay.ts`.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { actsOn, commandNamed } from '../canvascommands.ts';
import { keysShown } from '../commands.ts';
import type { Written } from '../designedit.ts';
import type { Bound, Overlay, Played } from '../designplay.ts';
import { backed, boundIn, chainOf, closed, easingOf, keyNamed, layered, msOf, navigated, opened, reversed, shownOf, started, tweened, withVariants } from '../designplay.ts';
import type { Interaction, Transition } from '../designprototype.ts';
import type { Library } from '../designrender.ts';
import { nodeElement, screenPage } from '../designrender.ts';
import type { Flow } from '../designscreen.ts';
import { checkedScreen, DEVICES } from '../designscreen.ts';
import { isMapping } from '../designvalues.ts';
import { keymap, mac } from '../keymapkept.ts';

export interface PlayerProps {
  library: Library;
  /** Every screen's file as it is now, by name. */
  texts: Record<string, string>;
  flows: Flow[];
  flow: string;
  /** The screen each route of the site draws, where the project has a site: where a tap that names a route goes. */
  routes?: ReadonlyMap<string, string>;
  /** Where it is drawn alone, as a tab of its own. */
  alone?: boolean;
  theme: 'light' | 'dark';
  onFlow: (flow: string) => void;
  onClose: () => void;
}

type DeviceName = 'phone' | 'tablet' | 'desktop';
const DEVICE_NAMES: DeviceName[] = ['phone', 'tablet', 'desktop'];
/** What a backdrop is where an overlay says none. */
const BACKDROP = 'rgba(0, 0, 0, 0.4)';

const parsed = (text: string | undefined): Written | null => {
  try {
    const value = JSON.parse(text ?? '') as unknown;
    return isMapping(value) ? value : null;
  } catch {
    return null;
  }
};

/** What an element of a drawn screen is known by: an instance's and its path inside, or the screen's own node. */
function keyOf(element: Element): string | null {
  const one = element as HTMLElement;
  if (one.dataset.of !== undefined && one.dataset.path !== undefined) return `${one.dataset.of}/${one.dataset.path}`;
  return one.dataset.instance ?? one.dataset.node ?? null;
}

/** The keys of an element and of everything it is in, nearest first. */
function keysUp(element: Element | null): string[] {
  const out: string[] = [];
  for (let at = element; at && at.tagName !== 'BODY'; at = at.parentElement) {
    const key = keyOf(at);
    if (key !== null) out.push(key);
  }
  return out;
}

/** The screens a flow may reach from where it starts, in the order they are first reached. */
function reached(start: string, texts: Record<string, string>, components: ReadonlyMap<string, unknown>): string[] {
  const seen = [start];
  for (let at = 0; at < seen.length; at += 1) {
    const screen = parsed(texts[seen[at]!]);
    for (const bound of screen ? boundIn(screen.root, components) : [])
      for (const one of bound.interactions) if ((one.do === 'navigate' || one.do === 'overlay') && one.to && texts[one.to] !== undefined && !seen.includes(one.to)) seen.push(one.to);
  }
  return seen;
}

/** One layer of what is played: a frame showing a screen, with the variants swapped in it, and what its nodes do. */
interface Layer {
  screen: string;
  frame: HTMLIFrameElement;
  backdrop: HTMLDivElement | null;
  overlay: Overlay | null;
  variants: Map<string, string>;
  bound: Map<string, Bound>;
  /** Where it is in the device, in its pixels. */
  box: { x: number; y: number; width: number; height: number };
}

export function Player({ library, texts, flows, flow, routes, alone, theme: themeAt, onFlow, onClose }: PlayerProps) {
  const routesNow = useRef(routes);
  routesNow.current = routes;
  const now = flows.find((one) => one.name === flow) ?? flows[0] ?? null;
  const start = now?.start ?? '';
  const startScreen = parsed(texts[start]);
  const own = typeof startScreen?.device === 'string' && DEVICE_NAMES.includes(startScreen.device as DeviceName) ? (startScreen.device as DeviceName) : 'phone';
  const [device, setDevice] = useState<DeviceName>(own);
  const [theme, setTheme] = useState(themeAt);
  const [played, setPlayed] = useState<Played>(() => started(start));
  const [scale, setScale] = useState(1);
  const size = DEVICES[device]!;
  const root = useRef<HTMLDivElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  const holder = useRef<HTMLDivElement>(null);
  const layers = useRef<Layer[]>([]);
  const running = useRef<Animation[]>([]);
  const timers = useRef<number[]>([]);
  const hovered = useRef(new Map<string, { layer: Layer; was: string | null }>());
  const pressed = useRef<{ layer: Layer; keys: string[]; swaps: { key: string; was: string | null }[] } | null>(null);
  const playedNow = useRef(played);
  playedNow.current = played;
  const screens = useMemo(() => reached(start, texts, library.components), [start, texts, library.components]);
  const tokens = library.tokens;

  // ---- Drawing ------------------------------------------------------------------------
  /** A screen's page with what is swapped in it: none where it does not read. */
  const pageOf = (name: string, variants: Map<string, string>): string | null => {
    const raw = parsed(texts[name]);
    if (!raw) return null;
    const checked = checkedScreen(name, withVariants(raw, variants), tokens);
    return 'wrong' in checked ? null : screenPage(checked.root, library, theme);
  };
  const boundOf = (name: string, variants: Map<string, string>): Map<string, Bound> => {
    const raw = parsed(texts[name]);
    return new Map(raw ? boundIn(withVariants(raw, variants).root, library.components).map((one) => [one.key, one]) : []);
  };
  /** Draws `layer`'s screen into its frame again, as it is now: the document written, nothing in it run. */
  const draw = (layer: Layer) => {
    const doc = layer.frame.contentDocument;
    const html = pageOf(layer.screen, layer.variants);
    if (!doc) return;
    const scrolled = doc.scrollingElement?.scrollTop ?? 0;
    doc.open();
    doc.write(html ?? `<!doctype html><p style="font: 14px system-ui; padding: 16px">There is no screen called ${layer.screen.replace(/[<>&]/g, '')}.</p>`);
    doc.close();
    if (doc.scrollingElement) doc.scrollingElement.scrollTop = scrolled;
    layer.bound = boundOf(layer.screen, layer.variants);
  };
  const frameFor = (name: string, box: Layer['box'], kind: 'screen' | 'overlay'): HTMLIFrameElement => {
    const frame = document.createElement('iframe');
    frame.className = 'player-frame';
    frame.setAttribute('sandbox', 'allow-same-origin');
    frame.dataset.layer = kind;
    frame.dataset.screen = name;
    frame.title = `${name}, played`;
    frame.tabIndex = -1;
    Object.assign(frame.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.width}px`, height: `${box.height}px` });
    return frame;
  };
  const sizeOf = (name: string): { width: number; height: number } => {
    const said = parsed(texts[name])?.device;
    if (typeof said === 'string') return DEVICES[said] ?? size;
    if (isMapping(said) && typeof said.width === 'number' && typeof said.height === 'number') return { width: said.width, height: said.height };
    return size;
  };

  /** Ends at once whatever is moving, so that what is done next starts from where things are to be. */
  const settle = () => {
    for (const one of running.current) one.finish();
    running.current = [];
  };
  const animate = (element: Element, frames: Keyframe[], ms: number, easing: string): Animation => {
    const animation = element.animate(frames, { duration: ms, easing, fill: 'backwards' });
    running.current.push(animation);
    return animation;
  };

  /** Smart animate: each node of the new screen matched by its key in the old tweened from how it was; what the new one alone has fades in. */
  const smart = (was: Document, comes: Document, ms: number, easing: string) => {
    const marked = (doc: Document) => {
      const out = new Map<string, Element>();
      for (const element of doc.querySelectorAll('[data-node], [data-path]')) {
        const key = keyOf(element);
        if (key !== null && !out.has(key)) out.set(key, element);
      }
      return out;
    };
    const before = marked(was);
    const after = marked(comes);
    const look = (element: Element) => {
      const box = element.getBoundingClientRect();
      const style = element.ownerDocument.defaultView!.getComputedStyle(element);
      return { box: { x: box.x, y: box.y, width: box.width, height: box.height }, opacity: style.opacity, background: style.backgroundColor, color: style.color };
    };
    const looks = new Map<string, { was: ReturnType<typeof look>; now: ReturnType<typeof look> }>();
    for (const [key, element] of after) {
      const old = before.get(key);
      if (old) looks.set(key, { was: look(old), now: look(element) });
    }
    for (const [key, element] of after) {
      const pair = looks.get(key);
      if (!pair) {
        // What only the new screen has fades in, where what holds it does not already.
        const parent = element.parentElement?.closest('[data-node], [data-path]');
        const parentKey = parent ? keyOf(parent) : null;
        if (parentKey === null || looks.has(parentKey)) animate(element, [{ opacity: 0 }, { opacity: 1 }], ms, easing);
        continue;
      }
      before.get(key)!.setAttribute('style', `${before.get(key)!.getAttribute('style') ?? ''}; visibility: hidden`);
      const parent = element.parentElement?.closest('[data-node], [data-path]');
      const held = parent ? looks.get(keyOf(parent) ?? '') : undefined;
      animate(element, tweened(pair.was, pair.now, held ? { was: held.was.box, now: held.now.box } : null), ms, easing);
    }
  };

  /** Puts `name` in place of the screen shown, through `transition`. */
  const show = (name: string, transition: Transition | null) => {
    settle();
    const host = holder.current;
    if (!host) return;
    const was = layers.current;
    const layer: Layer = { screen: name, frame: frameFor(name, { x: 0, y: 0, ...size }, 'screen'), backdrop: null, overlay: null, variants: new Map(), bound: new Map(), box: { x: 0, y: 0, ...size } };
    host.appendChild(layer.frame);
    draw(layer);
    const type = transition?.type ?? 'instant';
    const ms = msOf(transition?.duration, tokens);
    const easing = easingOf(transition?.easing, tokens);
    const base = was[0];
    const gone = () => {
      for (const one of was) {
        one.frame.remove();
        one.backdrop?.remove();
      }
    };
    layers.current = [layer];
    begin(layer);
    if (!base || type === 'instant' || ms <= 0) return gone();
    const steps = layered(type, transition?.direction);
    base.frame.style.zIndex = steps.wasOnTop ? '2' : '1';
    layer.frame.style.zIndex = steps.wasOnTop ? '1' : '2';
    const moving: Animation[] = [];
    if (type === 'smart' && base.frame.contentDocument && layer.frame.contentDocument) smart(base.frame.contentDocument, layer.frame.contentDocument, ms, easing);
    if (steps.was) moving.push(animate(base.frame, steps.was, ms, easing));
    if (steps.comes) moving.push(animate(layer.frame, steps.comes, ms, easing));
    for (const one of was.slice(1)) {
      one.frame.remove();
      one.backdrop?.remove();
    }
    const last = moving.at(-1) ?? null;
    if (!last) return gone();
    // Kept where the last frame of the first layer leaves it until the transition ends.
    if (steps.was) moving[0]!.effect?.updateTiming({ fill: 'both' });
    void last.finished.then(gone, gone).then(() => {
      layer.frame.style.zIndex = '';
    });
  };

  /** Opens `overlay` over what is shown. */
  const openOver = (overlay: Overlay) => {
    settle();
    const host = holder.current;
    if (!host) return;
    const own = sizeOf(overlay.screen);
    const width = Math.min(own.width, size.width);
    const height = Math.min(own.height, size.height);
    const anchor = overlay.position === 'anchored' ? overlay.anchor : null;
    const x = anchor ? Math.max(0, Math.min(anchor.x, size.width - width)) : Math.round((size.width - width) / 2);
    const y = anchor ? Math.max(0, Math.min(anchor.y + anchor.height, size.height - height)) : Math.round((size.height - height) / 2);
    const backdrop = document.createElement('div');
    backdrop.className = 'player-backdrop';
    backdrop.dataset.backdrop = overlay.screen;
    backdrop.style.background = overlay.backdrop === 'none' ? 'transparent' : overlay.backdrop.startsWith('{') ? (resolvedColour(overlay.backdrop) ?? BACKDROP) : overlay.backdrop;
    const box = { x, y, width, height };
    const layer: Layer = { screen: overlay.screen, frame: frameFor(overlay.screen, box, 'overlay'), backdrop, overlay, variants: new Map(), bound: new Map(), box };
    host.append(backdrop, layer.frame);
    draw(layer);
    layers.current = [...layers.current, layer];
    begin(layer);
    const transition = overlay.transition;
    const ms = msOf(transition?.duration, tokens);
    if (transition && transition.type !== 'instant' && ms > 0) {
      const steps = layered(transition.type === 'smart' ? 'dissolve' : transition.type, transition.direction);
      const easing = easingOf(transition.easing, tokens);
      animate(backdrop, [{ opacity: 0 }, { opacity: 1 }], ms, easing);
      if (steps.comes) animate(layer.frame, steps.comes, ms, easing);
    }
  };
  const resolvedColour = (said: string): string | null => {
    const path = said.slice(1, -1);
    let token = tokens?.tokens.get(path);
    for (let hops = 0; token && hops < 8; hops += 1) {
      const value = theme === 'dark' && 'dark' in token.modes ? token.modes.dark : token.value;
      if (typeof value === 'string' && value.startsWith('{')) token = tokens?.tokens.get(value.slice(1, -1));
      else return typeof value === 'string' ? value : null;
    }
    return null;
  };

  /** Takes the overlay on top away, through the transition it came by played back. */
  const closeTop = (transition: Transition | null) => {
    settle();
    const top = layers.current.length > 1 ? layers.current.at(-1)! : null;
    if (!top) return;
    layers.current = layers.current.slice(0, -1);
    const back = transition ?? reversed(top.overlay?.transition ?? null);
    const ms = msOf(back?.duration, tokens);
    const gone = () => {
      top.frame.remove();
      top.backdrop?.remove();
    };
    if (!back || back.type === 'instant' || ms <= 0) return gone();
    const easing = easingOf(back.easing, tokens);
    const steps = layered(back.type === 'smart' ? 'dissolve' : back.type, back.direction);
    // Going away is coming in played backwards.
    const away = steps.comes ? [...steps.comes].reverse() : [{ opacity: 1 }, { opacity: 0 }];
    const moving = animate(top.frame, away, ms, easing);
    moving.effect?.updateTiming({ fill: 'forwards' });
    if (top.backdrop) animate(top.backdrop, [{ opacity: 1 }, { opacity: 0 }], ms, easing).effect?.updateTiming({ fill: 'forwards' });
    void moving.finished.then(gone, gone);
  };

  /** What is to happen as a layer is shown: its waits begun. */
  const begin = (layer: Layer) => {
    for (const bound of layer.bound.values())
      for (const one of bound.interactions)
        if (one.on === 'after') {
          const timer = window.setTimeout(() => {
            if (layers.current.includes(layer)) run(layer, bound, one);
          }, msOf(one.delay, tokens, 0));
          timers.current.push(timer);
        }
  };
  const stopWaits = () => {
    for (const timer of timers.current) window.clearTimeout(timer);
    timers.current = [];
  };

  // ---- What an interaction does ----------------------------------------------------------
  const go = (next: Played, transition: Transition | null, kind: 'screen' | 'overlay' | 'close') => {
    playedNow.current = next;
    setPlayed(next);
    if (kind === 'screen') {
      stopWaits();
      hovered.current.clear();
      show(shownOf(next), transition);
    } else if (kind === 'overlay') openOver(next.overlays.at(-1)!);
    else closeTop(transition);
  };
  const back = (transition: Transition | null = null) => {
    const was = playedNow.current;
    const next = backed(was);
    if (next === was) return false;
    if (was.overlays.length) go(next, transition, 'close');
    else go(next, transition ?? reversed(was.screens.at(-1)!.came), 'screen');
    return true;
  };
  const swap = (layer: Layer, key: string, variant: string | null) => {
    if (variant === null) layer.variants.delete(key);
    else layer.variants.set(key, variant);
    draw(layer);
  };
  const run = (layer: Layer, bound: Bound, one: Interaction): { key: string; was: string | null } | null => {
    switch (one.do) {
      case 'navigate':
        {
          const to = one.to ?? (one.route ? routesNow.current?.get(one.route) : undefined);
          if (to) go(navigated(playedNow.current, to, one.transition ?? null), one.transition ?? null, 'screen');
        }
        return null;
      case 'overlay': {
        if (!one.to) return null;
        const doc = layer.frame.contentDocument;
        const element = doc ? nodeElement(doc, bound.key) : null;
        const box = element?.getBoundingClientRect();
        const anchor = box ? { x: box.x + layer.box.x, y: box.y + layer.box.y, width: box.width, height: box.height } : null;
        const overlay: Overlay = { screen: one.to, position: one.position ?? 'centre', anchor, backdrop: one.backdrop ?? BACKDROP, closeOutside: one.closeOutside ?? true, transition: one.transition ?? null };
        go(opened(playedNow.current, overlay), one.transition ?? null, 'overlay');
        return null;
      }
      case 'close':
        if (playedNow.current.overlays.length) go(closed(playedNow.current), one.transition ?? null, 'close');
        return null;
      case 'back':
        back(one.transition ?? null);
        return null;
      case 'scroll': {
        const doc = layer.frame.contentDocument;
        const target = doc && one.to ? nodeElement(doc, one.to) : null;
        target?.scrollIntoView({ behavior: 'smooth', block: 'start' });
        return null;
      }
      case 'swap': {
        if (!bound.swaps || !one.variant) return null;
        const was = layer.variants.get(bound.swaps) ?? null;
        swap(layer, bound.swaps, one.variant);
        return { key: bound.swaps, was };
      }
      case 'link':
        if (one.url) window.open(one.url, '_blank', 'noopener');
        return null;
    }
    return null;
  };

  // ---- The pointer and the keyboard -----------------------------------------------------
  /** The layer under a point of the device, and the point in it; a press outside the overlay on top is on its backdrop. */
  const hit = (event: { clientX: number; clientY: number }): { layer: Layer; x: number; y: number } | { backdrop: Layer } | null => {
    const box = holder.current?.getBoundingClientRect();
    if (!box) return null;
    const x = (event.clientX - box.left) / scale;
    const y = (event.clientY - box.top) / scale;
    const top = layers.current.at(-1);
    if (!top) return null;
    const inside = (layer: Layer) => x >= layer.box.x && y >= layer.box.y && x < layer.box.x + layer.box.width && y < layer.box.y + layer.box.height;
    if (top.overlay && !inside(top)) return { backdrop: top };
    return { layer: top, x: x - top.box.x, y: y - top.box.y };
  };
  const keysAt = (layer: Layer, x: number, y: number): string[] => keysUp(layer.frame.contentDocument?.elementFromPoint(x, y) ?? null);
  const down = (event: PointerEvent) => {
    root.current?.focus({ preventScroll: true });
    const at = hit(event);
    if (!at || 'backdrop' in at) return void (pressed.current = null);
    const keys = keysAt(at.layer, at.x, at.y);
    const swaps: { key: string; was: string | null }[] = [];
    for (const { bound, interaction } of chainOf(keys, at.layer.bound, 'press')) {
      const swapped = run(at.layer, bound, interaction);
      if (swapped) swaps.push(swapped);
    }
    pressed.current = { layer: at.layer, keys, swaps };
  };
  const up = (event: PointerEvent) => {
    const was = pressed.current;
    pressed.current = null;
    // What was held while pressed is let go.
    for (const one of was?.swaps.reverse() ?? []) if (layers.current.includes(was!.layer)) swap(was!.layer, one.key, one.was);
    const at = hit(event);
    if (at && 'backdrop' in at) {
      if (at.backdrop.overlay?.closeOutside) go(closed(playedNow.current), null, 'close');
      return;
    }
    if (!at || !was || at.layer !== was.layer) return;
    const keys = keysAt(at.layer, at.x, at.y);
    const tapped = chainOf(keys, at.layer.bound, 'tap');
    // A tap is a press and a letting go on the same thing.
    if (!tapped.length || !was.keys.includes(tapped[0]!.bound.key)) return;
    for (const { bound, interaction } of tapped) run(at.layer, bound, interaction);
  };
  const move = (event: PointerEvent) => {
    const at = hit(event);
    const layer = at && 'layer' in at ? at.layer : null;
    const keys = layer && at && 'layer' in at ? keysAt(layer, at.x, at.y) : [];
    const over = new Set(layer ? keys.filter((key) => layer.bound.get(key)?.interactions.some((one) => one.on === 'hover')) : []);
    // What the pointer has left goes back to as it was; what it has come onto does what its hover says.
    for (const [key, held] of [...hovered.current]) {
      if (over.has(key) && held.layer === layer) continue;
      hovered.current.delete(key);
      const bound = held.layer.bound.get(key);
      if (bound?.swaps && layers.current.includes(held.layer)) swap(held.layer, bound.swaps, held.was);
    }
    for (const key of over) {
      if (hovered.current.has(key) || !layer) continue;
      const bound = layer.bound.get(key)!;
      let was: string | null = bound.swaps ? (layer.variants.get(bound.swaps) ?? null) : null;
      for (const one of bound.interactions) if (one.on === 'hover') was = run(layer, bound, one)?.was ?? was;
      hovered.current.set(key, { layer, was });
    }
    if (holder.current) holder.current.style.cursor = layer && chainOf(keys, layer.bound, 'tap').length ? 'pointer' : '';
  };
  const wheel = (event: WheelEvent) => {
    const at = hit(event);
    const layer = at && 'layer' in at ? at.layer : null;
    layer?.frame.contentDocument?.scrollingElement?.scrollBy({ left: event.deltaX, top: event.deltaY });
  };
  /** A key the prototype answers is its own, before the player's. */
  const key = (event: KeyboardEvent) => {
    if ((event.target as Element).closest('select, input, textarea, button')) return;
    if (['Shift', 'Control', 'Alt', 'Meta'].includes(event.key) || event.ctrlKey || event.metaKey || event.altKey) return;
    const named = keyNamed(event.key);
    for (const layer of [...layers.current].reverse()) {
      const keyed = chainOf([...layer.bound.keys()], layer.bound, 'key', named);
      if (!keyed.length) continue;
      event.preventDefault();
      event.stopPropagation();
      for (const { bound, interaction } of keyed) run(layer, bound, interaction);
      return;
    }
  };

  // ---- Starting, and the commands ---------------------------------------------------------
  const restart = () => {
    stopWaits();
    hovered.current.clear();
    const next = started(start);
    playedNow.current = next;
    setPlayed(next);
    show(start, null);
  };
  // Started again as the flow, the device or the theme change; drawn again as a file changes, where it is.
  useEffect(() => {
    restart();
    return () => {
      stopWaits();
      settle();
    };
  }, [start, device, theme]);
  useEffect(() => {
    for (const layer of layers.current) draw(layer);
  }, [texts, library]);
  // As large as the stage lets it be, never larger than it is.
  useEffect(() => {
    const element = stage.current;
    if (!element) return;
    const fit = () => setScale(Math.min(1, (element.clientWidth - 16) / size.width, (element.clientHeight - 16) / size.height));
    fit();
    const watching = new ResizeObserver(fit);
    watching.observe(element);
    return () => watching.disconnect();
  }, [size.width, size.height]);
  useEffect(() => {
    root.current?.focus({ preventScroll: true });
  }, []);

  const act = (id: string): boolean => {
    const flowAt = (by: number) => {
      const at = flows.findIndex((one) => one.name === now?.name);
      const next = flows[(at + by + flows.length) % flows.length];
      if (next) onFlow(next.name);
    };
    const screenAt = (by: number) => {
      const at = screens.indexOf(shownOf(playedNow.current));
      const next = screens[Math.max(0, Math.min(screens.length - 1, at + by))];
      if (next && next !== shownOf(playedNow.current)) go(navigated(playedNow.current, next, null), null, 'screen');
    };
    switch (id) {
      case 'player.restart':
        restart();
        return true;
      case 'player.back':
        back();
        return true;
      case 'player.close':
        onClose();
        return true;
      case 'player.phone':
      case 'player.tablet':
      case 'player.desktop':
        setDevice(id.slice('player.'.length) as DeviceName);
        return true;
      case 'player.next-screen':
        screenAt(1);
        return true;
      case 'player.previous-screen':
        screenAt(-1);
        return true;
      case 'player.next-flow':
        flowAt(1);
        return true;
      case 'player.previous-flow':
        flowAt(-1);
        return true;
      case 'player.toggle-theme':
        setTheme((was) => (was === 'light' ? 'dark' : 'light'));
        return true;
      case 'player.focus-screens':
        root.current?.querySelector<HTMLElement>('.player-screens button')?.focus();
        return true;
      case 'player.new-tab': {
        const address = `${location.pathname}?play=${encodeURIComponent(now?.name ?? '')}`;
        window.open(address, '_blank', 'noopener');
        return true;
      }
    }
    return false;
  };
  const acts = useRef(act);
  acts.current = act;
  useEffect(() => (root.current ? actsOn(root.current, (id) => acts.current(id)) : undefined), []);

  const bound = keymap.value.bindings.filter((one) => one.context === 'player');
  const said = (id: string) => {
    const keys = bound.find((one) => one.command === id);
    const shown = keys ? keysShown(keys.keys, mac).map((press) => press.join('+')).join(' ') : '';
    return `${commandNamed(id)?.title ?? id}${shown ? ` (${shown})` : ''}`;
  };
  const button = (id: string, label: string, pressedNow?: boolean) => (
    <button type="button" class="canvas-tool" title={said(id)} aria-label={commandNamed(id)?.title} aria-pressed={pressedNow} onClick={() => act(id)}>
      {label}
    </button>
  );
  const shown = shownOf(played);
  const titleOf = (name: string) => {
    const title = parsed(texts[name])?.title;
    return typeof title === 'string' ? title : name;
  };
  return (
    <div
      ref={root}
      class={`player${alone ? ' player-alone' : ''}`}
      tabIndex={0}
      role="application"
      aria-label={`Playing ${now?.name ?? 'a flow'}`}
      aria-roledescription="prototype player"
      data-shown={shown}
      data-overlays={played.overlays.map((one) => one.screen).join(' ')}
      data-device={device}
      onKeyDown={key}
    >
      <div class="player-head">
        <label class="player-flow">
          <span class="faint">Flow</span>
          <select aria-label="Flow" value={now?.name ?? ''} onChange={(event) => onFlow(event.currentTarget.value)}>
            {flows.map((one) => (
              <option key={one.name} value={one.name}>
                {one.name}
              </option>
            ))}
          </select>
        </label>
        <div class="player-tools" role="group" aria-label="Device">
          {button('player.phone', 'Phone', device === 'phone')}
          {button('player.tablet', 'Tablet', device === 'tablet')}
          {button('player.desktop', 'Desktop', device === 'desktop')}
        </div>
        <div class="player-tools">
          {button('player.back', 'Back')}
          {button('player.restart', 'Restart')}
          {button('player.toggle-theme', theme === 'light' ? 'Dark' : 'Light')}
          {!alone && button('player.new-tab', 'New tab')}
          {button('player.close', alone ? 'Stop' : 'Close')}
        </div>
      </div>
      <div class="player-main">
        <nav class="player-screens" aria-label="Screens of the flow">
          <ol>
            {screens.map((name) => (
              <li key={name}>
                <button type="button" aria-current={name === shown ? 'page' : undefined} onClick={() => name !== shown && go(navigated(playedNow.current, name, null), null, 'screen')}>
                  {titleOf(name)}
                </button>
              </li>
            ))}
          </ol>
        </nav>
        <div ref={stage} class="player-stage">
          <div class="player-device" style={{ width: `${size.width * scale}px`, height: `${size.height * scale}px` }}>
            <div
              ref={holder}
              class="player-holder"
              data-scale={scale}
              style={{ width: `${size.width}px`, height: `${size.height}px`, transform: `scale(${scale})` }}
              onPointerDown={down}
              onPointerUp={up}
              onPointerMove={move}
              onPointerLeave={move}
              onWheel={wheel}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
