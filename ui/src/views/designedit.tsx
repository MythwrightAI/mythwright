// The visual editor of a design canvas: what is selected on a frame and
// what is done to it (`docs/working/design.md`, *The visual editor*).
//
// A press on a frame selects the node under the pointer at the level of
// what is selected (the root's children first), a double press goes one
// deeper, Shift adds to the selection. What is selected is dragged:
// among its siblings where its parent lays them out, to a place of its
// own where it is placed absolutely; it is resized by its handles, its
// edges brought onto its neighbours' with guides and the room between
// drawn; a text is written in place. Every edit is the screen's file
// changed (`designedit.ts`), checked as the daemon checks it, drawn at
// once and saved at once, one save after another, and kept in the
// screen's history to undo. While a drag is under way only the element
// in its frame and the marks are moved: nothing is drawn again.
//
// The marks (outlines, handles, guides) are drawn on the board's plane in
// its own pixels, so that panning and zooming move them with the frames.

import type { Signal } from '@preact/signals';
import { signal } from '@preact/signals';
import { useMemo, useRef } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import type { View } from '../canvasview.ts';
import type { Written } from '../designedit.ts';
import { BLANKS, inserted, moved, nudged, pathTo, placeOf, removed, whereToPut, written } from '../designedit.ts';
import type { Undoing } from '../designtogether.ts';
import { editedBy, redoMine, undoMine } from '../designtogether.ts';
import { componentAct, isInner, nodeAt } from '../designcomponents.ts';
import { autoAct } from '../designautoact.ts';
import { resized, sizedAs, styledAt, thereOf } from '../designauto.ts';
import { breakpointsOf } from '../designbreakpoints.ts';
import { breakpointOfKey } from '../designscreen.ts';
import { COMPONENTS, SCREENS } from '../designlib.ts';
import { nodeElement } from '../designrender.ts';
import type { Frame } from '../designscreen.ts';
import { checkedScreen, componentOfKey, fileKeyOf } from '../designscreen.ts';
import { loops, withPropAt } from '../designinstance.ts';
import type { Component } from '../designtree.ts';
import { checkedComponent } from '../designtree.ts';
import type { Tokens } from '../designtokens.ts';
import type { Json } from '../designvalues.ts';
import { isMapping } from '../designvalues.ts';
import { reachesWrong } from '../designprototype.ts';
import type { Box, Gap, Guide } from '../snapping.ts';
import { gaps, placeAmong, snapped } from '../snapping.ts';
import { toast } from '../store.ts';

/** What the editor is handed by its canvas. */
export interface EditHost {
  project: string;
  writes: boolean;
  /** Every screen's file as it is now, by name. */
  texts: () => Record<string, string>;
  /** A screen's file changed here, drawn before it is saved. */
  setText: (screen: string, text: string) => void;
  /** A save of a screen begun (`true`, with what is written) or ended. */
  saving: (screen: string, more: boolean, text?: string) => void;
  tokens: () => Tokens | null;
  /** The library's components, by name: what an instance is drawn from, and what a component is checked against. */
  components: () => ReadonlyMap<string, Component>;
  /** Shows the main component `name` on the canvas. */
  goToMain: (name: string) => void;
  /** Puts the main component `name` on the page shown, where no page has it. */
  placeComponent: (name: string) => void;
  /** The frames of the page shown. */
  frames: () => Frame[];
  /** A frame's drawing. */
  frameOf: (screen: string) => HTMLIFrameElement | null;
  view: () => View;
}

export interface Selected {
  screen: string;
  nodes: string[];
}

export interface Marks {
  hover: { rect: Box; name: string } | null;
  selected: { id: string; rect: Box; name: string }[];
  guides: Guide[];
  gaps: Gap[];
  drop: Box | null;
  /** The text being written, where one is. */
  writing: { screen: string; id: string; rect: Box; text: string; font: Record<string, string> } | null;
}

const NO_MARKS: Marks = { hover: null, selected: [], guides: [], gaps: [], drop: null, writing: null };
/** How near, in pixels of the screen, an edge is brought onto another. */
const SNAP = 6;

type Drag =
  | { kind: 'move'; screen: string; id: string; from: { x: number; y: number }; element: HTMLElement; mode: 'among' | 'free'; started: boolean; start: Box; parent: string; at: number; axis: 'x' | 'y'; others: Box[]; to: number | Box | null }
  | { kind: 'resize'; screen: string; id: string; from: { x: number; y: number }; element: HTMLElement; handle: string; start: Box; others: Box[]; to: Box | null; free: boolean };

const written_ = (text: string | undefined): Written | null => {
  try {
    const value = JSON.parse(text ?? '') as unknown;
    return isMapping(value) ? value : null;
  } catch {
    return null;
  }
};

/** Where the file a frame shows is kept: a screen's, or a main component's. */
export const pathOfKey = (key: string): string => (componentOfKey(key) !== null ? `${COMPONENTS}${componentOfKey(key)}.json` : `${SCREENS}${fileKeyOf(key)}.json`);

/** What was copied, to be pasted into any screen. */
let copied: Record<string, Json>[] = [];

export interface Editor {
  selection: Signal<Selected | null>;
  marks: Signal<Marks>;
  /** A sentence of what was refused, for the inspector to say. */
  refused: Signal<string | null>;
  press: (screen: string, at: { x: number; y: number }, adding: boolean) => boolean;
  deeper: (screen: string, at: { x: number; y: number }) => void;
  hoverAt: (screen: string | null, at: { x: number; y: number }) => void;
  resizeFrom: (handle: string, at: { x: number; y: number }) => void;
  dragging: () => boolean;
  drag: (at: { x: number; y: number }) => void;
  release: () => void;
  /** Draws the marks again from what the frames show now. */
  mark: () => void;
  /** Changes the screen of the selection, checked, drawn and saved: what was refused where it is not. */
  apply: (screen: string, change: (was: Written) => Written, select?: string[]) => string | null;
  /** Where a node of a frame is drawn, in the board's pixels. */
  rectOf: (screen: string, id: string) => Box | null;
  /** The node of a frame under a point of the board (inside an instance by its path), where there is one. */
  nodeAt: (screen: string, at: { x: number; y: number }) => string | null;
  act: (id: string, more: boolean) => boolean;
  write: () => void;
  wrote: (text: string | null) => void;
  insert: (node: Record<string, Json>) => void;
  select: (selected: Selected | null) => void;
}

export function useEditor(host: EditHost): Editor {
  const self = useRef(host);
  self.current = host;
  // Each screen's edits made here, to undo: one's own only, over whatever others did since (`designtogether.ts`).
  const histories = useRef(new Map<string, Undoing>());
  const saving = useRef(new Map<string, Promise<unknown>>());
  const dragNow = useRef<Drag | null>(null);
  return useMemo(() => {
    const selection = signal<Selected | null>(null);
    const hovered = signal<{ screen: string; id: string } | null>(null);
    const marks = signal<Marks>(NO_MARKS);
    const refused = signal<string | null>(null);
    const h = () => self.current;
    const frameAt = (screen: string) => h().frames().find((one) => one.screen === screen) ?? null;
    const docOf = (screen: string) => h().frameOf(screen)?.contentDocument ?? null;
    const screenOf = (screen: string) => written_(h().texts()[fileKeyOf(screen)]);
    /** A node's name as the layers say it: one inside an instance by its component's. */
    const nameOf = (screen: Written | null, id: string): string => {
      const node = screen ? nodeAt(screen, id, h().components()) : null;
      return typeof node?.name === 'string' ? node.name : (id.split('/').at(-1) ?? id);
    };
    /** Where a node of a screen is drawn, in the board's pixels. */
    const rectOf = (screen: string, id: string): Box | null => {
      const frame = frameAt(screen);
      const element = docOf(screen) && nodeElement(docOf(screen)!, id);
      if (!frame || !element) return null;
      const box = element.getBoundingClientRect();
      return { x: frame.x + box.x, y: frame.y + box.y, width: box.width, height: box.height };
    };
    /** Where an element of a frame is, in the frame's own pixels. */
    const local = (element: Element): Box => {
      const box = element.getBoundingClientRect();
      return { x: box.x, y: box.y, width: box.width, height: box.height };
    };
    const mark = () => {
      const chosen = selection.value;
      const over = hovered.value;
      const writing = marks.value.writing;
      const selected = chosen ? chosen.nodes.flatMap((id) => {
        const rect = rectOf(chosen.screen, id);
        return rect ? [{ id, rect, name: nameOf(screenOf(chosen.screen), id) }] : [];
      }) : [];
      const hoverRect = over && !(chosen?.screen === over.screen && chosen.nodes.includes(over.id)) ? rectOf(over.screen, over.id) : null;
      marks.value = { ...NO_MARKS, selected, writing, hover: hoverRect && over ? { rect: hoverRect, name: nameOf(screenOf(over.screen), over.id) } : null };
    };
    /** The screen's nodes from its root to the one under `at` (a point of the board), in its own tree. */
    const chainAt = (screen: string, at: { x: number; y: number }): string[] | null => {
      const frame = frameAt(screen);
      const doc = docOf(screen);
      const tree = screenOf(screen);
      if (!frame || !doc || !tree) return null;
      const element = doc.elementFromPoint(at.x - frame.x, at.y - frame.y);
      if (!element) return null;
      // What is inside an instance is the instance, which is the screen's own node nearest it (`data-node`).
      const id = (element.closest('[data-node]') as HTMLElement | null)?.dataset.node;
      const path = id ? pathTo(tree.root, id) : null;
      return path ? path.map((node) => String(node.id)) : null;
    };
    const select = (next: Selected | null) => {
      selection.value = next && next.nodes.length ? next : null;
      refused.value = null;
      mark();
    };
    /** The node inside an instance under `at`, by its instance and path (`hero/label`): none where `at` is on none. */
    const innerAt = (screen: string, at: { x: number; y: number }): string | null => {
      const frame = frameAt(screen);
      const element = frame ? docOf(screen)?.elementFromPoint(at.x - frame.x, at.y - frame.y) : null;
      const inner = element?.closest<HTMLElement>('[data-path]');
      const owner = inner?.closest<HTMLElement>('[data-node]');
      // Inside the instance the nearest of the screen's own nodes is, and not inside a node given to one of its slots.
      return inner && owner && owner.dataset.instance === inner.dataset.of && owner.contains(inner) ? `${inner.dataset.of}/${inner.dataset.path}` : null;
    };
    const press = (screen: string, at: { x: number; y: number }, adding: boolean): boolean => {
      const chain = chainAt(screen, at);
      if (!chain) return false;
      const now = selection.value?.screen === screen ? selection.value : null;
      // Inside an instance already: a press on it selects what is under the pointer there, as a double press went in.
      const within = now?.nodes.length === 1 && isInner(now.nodes[0]!) ? innerAt(screen, at) : null;
      if (within && !adding && within.split('/')[0] === now!.nodes[0]!.split('/')[0]) {
        select({ screen, nodes: [within] });
        return true;
      }
      // At the level of what is selected: among its siblings, under its parent.
      const first = now?.nodes[0];
      const level = first ? chain.indexOf(placeOf(screenOf(screen)!, first)?.parent ?? '') : -1;
      const pick = level >= 0 && chain[level + 1] ? chain[level + 1]! : (chain[1] ?? chain[0]!);
      if (adding && now) select({ screen, nodes: now.nodes.includes(pick) ? now.nodes.filter((one) => one !== pick) : [...now.nodes, pick] });
      else if (!now?.nodes.includes(pick) || now.nodes.length > 1) select({ screen, nodes: [pick] });
      if (!adding && h().writes && pick !== chain[0] && !isInner(pick)) startMove(screen, pick, at);
      return true;
    };
    const deeper = (screen: string, at: { x: number; y: number }) => {
      const chain = chainAt(screen, at);
      const now = selection.value;
      if (!chain || now?.screen !== screen || now.nodes.length !== 1) return;
      const at_ = chain.indexOf(now.nodes[0]!);
      const node = nodeAt(screenOf(screen)!, now.nodes[0]!, h().components());
      const inner = innerAt(screen, at);
      // Into an instance: what is under the pointer inside it, whose overrides are then what is changed.
      if (inner && (node?.kind === 'instance' || isInner(now.nodes[0]!)) && inner.split('/')[0] === now.nodes[0]!.split('/')[0]) {
        if (inner === now.nodes[0] && node?.kind === 'text') return write();
        return select({ screen, nodes: [inner] });
      }
      if (node?.kind === 'text' && (at_ === chain.length - 1 || isInner(now.nodes[0]!))) return write();
      if (at_ >= 0 && chain[at_ + 1]) select({ screen, nodes: [chain[at_ + 1]!] });
    };
    const hoverAt = (screen: string | null, at: { x: number; y: number }) => {
      const chain = screen ? chainAt(screen, at) : null;
      const now = selection.value?.screen === screen ? selection.value : null;
      const first = now?.nodes[0];
      const level = chain && first && screen ? chain.indexOf(placeOf(screenOf(screen)!, first)?.parent ?? '') : -1;
      const id = chain ? (level >= 0 && chain[level + 1] ? chain[level + 1]! : (chain[1] ?? chain[0]!)) : null;
      const next = screen && id ? { screen, id } : null;
      if (next?.screen === hovered.value?.screen && next?.id === hovered.value?.id) return;
      hovered.value = next;
      mark();
    };
    const siblingsOf = (screen: string, id: string): { parent: string; at: number; boxes: Box[]; parentBox: Box | null; axis: 'x' | 'y' } | null => {
      const tree = screenOf(screen);
      const doc = docOf(screen);
      const place = tree && placeOf(tree, id);
      if (!tree || !doc || !place) return null;
      const parent = pathTo(tree.root, place.parent)!.at(-1)!;
      const ids = (Array.isArray(parent.children) ? parent.children : []).filter(isMapping).map((child) => String(child.id));
      const boxes = ids.map((one) => nodeElement(doc, one)).map((element) => (element ? local(element) : { x: 0, y: 0, width: 0, height: 0 }));
      const holder = nodeElement(doc, place.parent);
      const style = holder ? getComputedStyle(holder) : null;
      const flexRow = style && /flex/.test(style.display) && style.flexDirection.startsWith('row');
      return { parent: place.parent, at: place.at, boxes, parentBox: holder ? local(holder) : null, axis: flexRow ? 'x' : 'y' };
    };
    const startMove = (screen: string, id: string, at: { x: number; y: number }) => {
      const element = docOf(screen) && nodeElement(docOf(screen)!, id);
      const around = siblingsOf(screen, id);
      if (!element || !around) return;
      const free = getComputedStyle(element).position === 'absolute';
      const others = [...around.boxes.filter((_, index) => index !== around.at), ...(around.parentBox ? [around.parentBox] : [])];
      dragNow.current = { kind: 'move', screen, id, from: at, element: element as HTMLElement, mode: free ? 'free' : 'among', started: false, start: local(element), parent: around.parent, at: around.at, axis: around.axis, others, to: null };
    };
    const resizeFrom = (handle: string, at: { x: number; y: number }) => {
      const now = selection.value;
      if (!now || now.nodes.length !== 1 || !h().writes || isInner(now.nodes[0]!)) return;
      const id = now.nodes[0]!;
      const element = docOf(now.screen) && nodeElement(docOf(now.screen)!, id);
      const around = siblingsOf(now.screen, id);
      if (!element) return;
      const others = around ? [...around.boxes.filter((_, index) => index !== around.at), ...(around.parentBox ? [around.parentBox] : [])] : [];
      const free = getComputedStyle(element).position === 'absolute';
      dragNow.current = { kind: 'resize', screen: now.screen, id, from: at, element: element as HTMLElement, handle, start: local(element), others, to: null, free };
    };
    const drag = (at: { x: number; y: number }) => {
      const now = dragNow.current;
      if (!now) return;
      const [dx, dy] = [at.x - now.from.x, at.y - now.from.y];
      const within = SNAP / h().view().zoom;
      if (now.kind === 'move') {
        if (!now.started && Math.hypot(dx, dy) * h().view().zoom < 3) return;
        now.started = true;
        const frame = frameAt(now.screen)!;
        if (now.mode === 'free') {
          const box = snapped({ ...now.start, x: now.start.x + dx, y: now.start.y + dy }, { x: 'both', y: 'both' }, now.others, within);
          const parent = now.others.at(-1) ?? { x: 0, y: 0, width: 0, height: 0 };
          now.element.style.left = `${Math.round(box.box.x - parent.x)}px`;
          now.element.style.top = `${Math.round(box.box.y - parent.y)}px`;
          now.to = box.box;
          marks.value = { ...marks.value, guides: offsetGuides(box.guides, frame), gaps: offsetGaps(gaps(box.box, now.others.slice(0, -1)), frame), selected: [{ id: now.id, rect: shifted(box.box, frame), name: nameOf(screenOf(now.screen), now.id) }] };
          return;
        }
        now.element.style.transform = `translate(${dx}px, ${dy}px)`;
        now.element.style.opacity = '0.6';
        const around = siblingsOf(now.screen, now.id);
        if (!around) return;
        const pointer = now.axis === 'x' ? at.x - frame.x : at.y - frame.y;
        const place = placeAmong(pointer, around.boxes, now.axis, now.at);
        now.to = place;
        const rest = around.boxes.filter((_, index) => index !== now.at);
        const before = rest[place - 1];
        const after = rest[place];
        const line = now.axis === 'x'
          ? { x: before ? before.x + before.width + 1 : (after?.x ?? 0) - 2, y: (after ?? before)?.y ?? 0, width: 2, height: (after ?? before)?.height ?? 0 }
          : { x: (after ?? before)?.x ?? 0, y: before ? before.y + before.height + 1 : (after?.y ?? 0) - 2, width: (after ?? before)?.width ?? 0, height: 2 };
        marks.value = { ...marks.value, drop: shifted(line, frame), guides: [], gaps: [] };
        return;
      }
      const start = now.start;
      const side = now.handle;
      const box = { ...start };
      if (side.includes('e')) box.width = Math.max(1, start.width + dx);
      if (side.includes('s')) box.height = Math.max(1, start.height + dy);
      if (side.includes('w')) {
        box.x = start.x + dx;
        box.width = Math.max(1, start.width - dx);
      }
      if (side.includes('n')) {
        box.y = start.y + dy;
        box.height = Math.max(1, start.height - dy);
      }
      const moving = { x: side.includes('e') ? 'end' : side.includes('w') ? 'start' : 'none', y: side.includes('s') ? 'end' : side.includes('n') ? 'start' : 'none' } as const;
      const met = snapped(box, moving, now.others, within);
      const frame = frameAt(now.screen)!;
      now.element.style.width = `${Math.round(met.box.width)}px`;
      now.element.style.height = `${Math.round(met.box.height)}px`;
      if (now.free) {
        const parent = now.others.at(-1) ?? { x: 0, y: 0, width: 0, height: 0 };
        now.element.style.left = `${Math.round(met.box.x - parent.x)}px`;
        now.element.style.top = `${Math.round(met.box.y - parent.y)}px`;
      }
      now.to = met.box;
      marks.value = { ...marks.value, guides: offsetGuides(met.guides, frame), gaps: offsetGaps(gaps(met.box, now.others.slice(0, -1)), frame), selected: [{ id: now.id, rect: shifted(met.box, frame), name: nameOf(screenOf(now.screen), now.id) }] };
    };
    const release = () => {
      const now = dragNow.current;
      dragNow.current = null;
      if (!now) return;
      if (now.kind === 'move') {
        now.element.style.transform = '';
        now.element.style.opacity = '';
        if (!now.started || now.to === null) return mark();
        // What is written is the breakpoint's where the frame is one's (card 910, C10), as the inspector writes it.
        const list = breakpointsOf(h().tokens());
        const there = thereOf(list, breakpointOfKey(now.screen));
        if (now.mode === 'among' && typeof now.to === 'number') {
          const to = now.to;
          if (to === now.at) return mark();
          apply(now.screen, (was) => moved(was, now.id, now.parent, to), [now.id]);
          // A tree has one order: moved in a narrower frame, it is moved at every width.
          if (there) toast('The order is the same at every width: moved here, it is moved in every frame.');
        } else if (typeof now.to === 'object') {
          const parent = now.others.at(-1) ?? { x: 0, y: 0, width: 0, height: 0 };
          const to = now.to;
          apply(now.screen, (was) => styledAt(styledAt(was, now.id, there, 'left', `${Math.round(to.x - parent.x)}px`), now.id, there, 'top', `${Math.round(to.y - parent.y)}px`), [now.id]);
        }
        return;
      }
      if (!now.to) return mark();
      const to = now.to;
      const list = breakpointsOf(h().tokens());
      const there = thereOf(list, breakpointOfKey(now.screen));
      // In flow, a size dragged onto its parent's inner size is Fill, onto what its content needs Hug (card 910, C10).
      const within = SNAP / h().view().zoom;
      const sizeOf = (property: 'width' | 'height', size: number): 'fill' | 'hug' | number => {
        if (now.free) return Math.round(size);
        const holder = now.element.parentElement;
        const room = holder ? getComputedStyle(holder) : null;
        const fill = holder && room
          ? property === 'width'
            ? holder.clientWidth - parseFloat(room.paddingLeft) - parseFloat(room.paddingRight)
            : holder.clientHeight - parseFloat(room.paddingTop) - parseFloat(room.paddingBottom)
          : -1;
        // What its content needs, measured with its size taken off for the measuring.
        const was = now.element.style[property];
        now.element.style[property] = property === 'width' ? 'fit-content' : 'auto';
        const hug = now.element.getBoundingClientRect()[property];
        now.element.style[property] = was;
        return sizedAs(size, fill, hug, within);
      };
      const width = now.handle.match(/[ew]/) ? sizeOf('width', to.width) : null;
      const height = now.handle.match(/[ns]/) ? sizeOf('height', to.height) : null;
      apply(now.screen, (was) => {
        let next = was;
        if (width !== null) next = resized(next, now.id, list, there, 'width', width);
        if (height !== null) next = resized(next, now.id, list, there, 'height', height);
        const parent = now.others.at(-1) ?? { x: 0, y: 0, width: 0, height: 0 };
        if (now.free && now.handle.includes('w')) next = styledAt(next, now.id, there, 'left', `${Math.round(to.x - parent.x)}px`);
        if (now.free && now.handle.includes('n')) next = styledAt(next, now.id, there, 'top', `${Math.round(to.y - parent.y)}px`);
        return next;
      }, [now.id]);
    };
    /** Saves a screen's file after whatever save of it is under way. */
    const save = (screen: string, text: string, was: string) => {
      const before = saving.current.get(screen) ?? Promise.resolve();
      h().saving(screen, true, text);
      const next = before
        // Saved from what it was, so that what somebody else saved meanwhile is merged with it by the daemon.
        .then(() => api.writeFile(h().project, pathOfKey(screen), text, was))
        .catch((error: unknown) => {
          // Refused by the daemon after all: what was there is drawn again.
          h().setText(screen, was);
          refused.value = error instanceof ApiError ? error.message : String(error);
          toast(refused.value, true);
        })
        .finally(() => h().saving(screen, false));
      saving.current.set(screen, next);
    };
    const apply = (frame: string, change: (was: Written) => Written, select_?: string[]): string | null => {
      if (!h().writes) return 'Whoever reads this may not change it.';
      // A frame at a breakpoint changes its screen's file, and stays what is selected.
      const screen = fileKeyOf(frame);
      const text = h().texts()[screen];
      const was = written_(text);
      if (!was || text === undefined) return 'The screen does not read: put it right as a file first.';
      const next = change(was);
      const out = written(next);
      if (out === written(was)) return null;
      // Checked as the daemon checks what it is: a screen, or a component, which may not come back to itself.
      const component = componentOfKey(screen);
      const checked = component === null ? checkedScreen(screen, next, h().tokens()) : checkedComponent(component, next, h().tokens());
      const screens = Object.keys(h().texts()).filter((one) => componentOfKey(one) === null);
      // And what its interactions name, against the screens and components there are (`designprototype.ts`).
      const reach = { screens: screens.includes(screen) || component !== null ? screens : [...screens, screen], components: h().components() };
      const wrong = 'wrong' in checked ? checked.wrong : ((component !== null ? loops(component, next, [...h().components()]) : null) ?? reachesWrong(component ?? screen, next.root, component !== null ? next : null, reach));
      if (wrong !== null) {
        refused.value = wrong;
        toast(wrong, true);
        return wrong;
      }
      refused.value = null;
      histories.current.set(screen, editedBy(histories.current.get(screen) ?? { past: [], future: [] }, text, out));
      h().setText(screen, out);
      save(screen, out, text);
      if (select_) selection.value = { screen: frame, nodes: select_ };
      return null;
    };
    const travel = (back: boolean) => {
      const chosen = selection.value?.screen ?? [...histories.current.keys()].at(-1);
      if (!chosen) return;
      const screen = fileKeyOf(chosen);
      const text = h().texts()[screen];
      const history = histories.current.get(screen);
      if (!history || text === undefined) return;
      const went = back ? undoMine(pathOfKey(screen), history, text) : redoMine(pathOfKey(screen), history, text);
      if (!went) return;
      histories.current.set(screen, went.history);
      h().setText(screen, went.text);
      save(screen, went.text, text);
      const still = written_(went.text);
      const nodes = (selection.value?.nodes ?? []).filter((id) => still && pathTo(still.root, id));
      selection.value = nodes.length ? { screen: chosen, nodes } : null;
    };
    const insert = (node: Record<string, Json>) => {
      const screen = selection.value?.screen ?? h().frames()[0]?.screen;
      const tree = screen ? screenOf(screen) : null;
      if (!screen || !tree) return;
      // Inside an instance is its component's: what is put in goes to the instance.
      const last = selection.value?.nodes.at(-1) ?? null;
      const where = whereToPut(tree, last && isInner(last) ? last.split('/')[0]! : last);
      let id = '';
      const wrong = apply(screen, (was) => {
        const put = inserted(was, where.parent, where.at, node);
        id = put.id;
        return put.screen;
      });
      // What was refused was not put in: what was selected stays so, the refusal said beside it.
      if (id && wrong === null) selection.value = { screen, nodes: [id] };
    };
    const write = () => {
      const now = selection.value;
      if (!now || now.nodes.length !== 1 || !h().writes) return;
      const id = now.nodes[0]!;
      const tree = screenOf(now.screen);
      const node = tree ? nodeAt(tree, id, h().components()) : null;
      const element = docOf(now.screen) && nodeElement(docOf(now.screen)!, id);
      const rect = rectOf(now.screen, id);
      if (node?.kind !== 'text' || !element || !rect) return;
      const style = getComputedStyle(element);
      const font: Record<string, string> = {};
      for (const name of ['font-family', 'font-size', 'font-weight', 'line-height', 'letter-spacing', 'color', 'text-align', 'font-style']) font[name] = style.getPropertyValue(name);
      (element as HTMLElement).style.visibility = 'hidden';
      const text = isMapping(node.props) && typeof node.props.text === 'string' ? node.props.text : '';
      marks.value = { ...marks.value, writing: { screen: now.screen, id, rect, text, font } };
    };
    const wrote = (text: string | null) => {
      const writing = marks.value.writing;
      if (!writing) return;
      marks.value = { ...marks.value, writing: null };
      const element = docOf(writing.screen) && nodeElement(docOf(writing.screen)!, writing.id);
      if (element) (element as HTMLElement).style.visibility = '';
      if (text !== null && text !== writing.text) apply(writing.screen, (was) => withPropAt(was, writing.id, 'text', text), [writing.id]);
      else mark();
    };
    const act = (id: string, more: boolean): boolean => {
      const now = selection.value;
      const tree = now ? screenOf(now.screen) : null;
      const one = now?.nodes.length === 1 ? now.nodes[0]! : null;
      const nudge = (dx: number, dy: number): boolean => {
        if (!now || !tree || !one || isInner(one)) return false;
        // As it is drawn where it is; where its frame is being drawn again after the change before (a key pressed
        // quickly after another), as the file says it: the key once came to nothing then (card 677).
        const element = docOf(now.screen) && nodeElement(docOf(now.screen)!, one);
        const style = element ? getComputedStyle(element) : null;
        const placed = style ? (style.position === 'absolute' ? { left: parseFloat(style.left), top: parseFloat(style.top) } : null) : undefined;
        const by = { dx, dy, step: more ? 10 : 1 };
        if (nudged(tree, one, by, placed)) apply(now.screen, (was) => nudged(was, one, by, placed) ?? was, [one]);
        return true;
      };
      if (id.startsWith('design.') && componentAct(id, { now, tree, host: h(), apply, select, refused })) return true;
      if (id.startsWith('design.') && autoAct(id, { now, tree, host: h(), apply, select, refused })) return true;
      switch (id) {
        case 'design.undo':
          travel(true);
          return true;
        case 'design.redo':
          travel(false);
          return true;
        case 'canvas.left':
          return nudge(-1, 0);
        case 'canvas.right':
          return nudge(1, 0);
        case 'canvas.up':
          return nudge(0, -1);
        case 'canvas.down':
          return nudge(0, 1);
        case 'canvas.remove': {
          if (!now || !tree) return false;
          const root = String((tree.root as Record<string, Json>).id);
          // What is inside an instance is its component's, and stays: what it shows is changed by its overrides.
          apply(now.screen, (was) => removed(was, now.nodes.filter((node) => node !== root && !isInner(node))));
          select(null);
          return true;
        }
        case 'canvas.deselect':
          if (!now) return false;
          select(null);
          return true;
        case 'design.copy':
        case 'design.cut':
          if (!now || !tree) return true;
          copied = now.nodes.flatMap((node) => {
            const found = pathTo(tree.root, node)?.at(-1);
            return found && node !== String((tree.root as Record<string, Json>).id) ? [structuredClone(found)] : [];
          });
          if (id === 'design.cut') act('canvas.remove', false);
          return true;
        case 'design.paste':
        case 'design.duplicate': {
          const from = id === 'design.duplicate' && now && tree ? now.nodes.flatMap((node) => pathTo(tree.root, node)?.slice(-1) ?? []) : copied;
          const screen = now?.screen ?? h().frames()[0]?.screen;
          const target = screen ? screenOf(screen) : null;
          if (!screen || !target || !from.length) return true;
          const put: string[] = [];
          const where = id === 'design.duplicate' && one ? (placeOf(target, one) ? { parent: placeOf(target, one)!.parent, at: placeOf(target, one)!.at + 1 } : whereToPut(target, null)) : whereToPut(target, now?.nodes.at(-1) ?? null);
          apply(screen, (was) => {
            let next = was;
            from.forEach((node, index) => {
              const made = inserted(next, where.parent, where.at + index, node);
              put.push(made.id);
              next = made.screen;
            });
            return next;
          });
          if (put.length) selection.value = { screen, nodes: put };
          mark();
          return true;
        }
        case 'design.select-child': {
          if (!now || !tree || !one) return true;
          const node = pathTo(tree.root, one)?.at(-1);
          if (node?.kind === 'text') write();
          else if (node && Array.isArray(node.children) && isMapping(node.children[0])) select({ screen: now.screen, nodes: [String(node.children[0].id)] });
          return true;
        }
        case 'design.select-parent': {
          const place = now && tree && one ? placeOf(tree, one) : null;
          if (now && place) select({ screen: now.screen, nodes: [place.parent] });
          return true;
        }
        case 'design.next-sibling':
        case 'design.previous-sibling': {
          const place = now && tree && one ? placeOf(tree, one) : null;
          if (!now || !tree || !place) return true;
          const parent = pathTo(tree.root, place.parent)!.at(-1)!;
          const siblings = (parent.children as Json[]).filter(isMapping);
          const next = siblings[(place.at + (id === 'design.next-sibling' ? 1 : -1) + siblings.length) % siblings.length]!;
          select({ screen: now.screen, nodes: [String(next.id)] });
          return true;
        }
        case 'design.edit-text':
          write();
          return true;
        case 'design.insert-frame':
          insert(BLANKS.frame);
          return true;
        case 'design.insert-text':
          insert(BLANKS.text);
          return true;
        case 'design.insert-image':
          insert(BLANKS.image);
          return true;
      }
      return false;
    };
    return {
      selection,
      marks,
      refused,
      rectOf,
      nodeAt: (screen, at) => innerAt(screen, at) ?? chainAt(screen, at)?.at(-1) ?? null,
      press,
      deeper,
      hoverAt,
      resizeFrom,
      dragging: () => dragNow.current !== null,
      drag,
      release,
      mark,
      apply,
      act,
      write,
      wrote,
      insert,
      select,
    };
  }, []);
}

const shifted = (box: Box, frame: { x: number; y: number }): Box => ({ ...box, x: box.x + frame.x, y: box.y + frame.y });
const offsetGuides = (guides: Guide[], frame: { x: number; y: number }): Guide[] =>
  guides.map((guide) => (guide.axis === 'x' ? { ...guide, at: guide.at + frame.x, from: guide.from + frame.y, to: guide.to + frame.y } : { ...guide, at: guide.at + frame.y, from: guide.from + frame.x, to: guide.to + frame.x }));
const offsetGaps = (gaps: Gap[], frame: { x: number; y: number }): Gap[] =>
  gaps.map((gap) => (gap.axis === 'x' ? { ...gap, from: gap.from + frame.x, to: gap.to + frame.x, at: gap.at + frame.y } : { ...gap, from: gap.from + frame.y, to: gap.to + frame.y, at: gap.at + frame.x }));

/** The handles of what is selected, each its side. */
export const HANDLES = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'] as const;

const at = (box: Box) => ({ left: `${box.x}px`, top: `${box.y}px`, width: `${box.width}px`, height: `${box.height}px` });

/** The marks of the editor, drawn on the board's plane. */
export function EditLayer({ editor, writes }: { editor: Editor; writes: boolean }) {
  const marks = editor.marks.value;
  const one = marks.selected.length === 1 ? marks.selected[0]! : null;
  return (
    <div class="edit-layer">
      {marks.hover && (
        <div class="edit-hover" style={at(marks.hover.rect)}>
          <span class="edit-name">{marks.hover.name}</span>
        </div>
      )}
      {marks.selected.map((chosen) => (
        <div key={chosen.id} class="edit-selected" data-selected-node={chosen.id} style={at(chosen.rect)}>
          {one && <span class="edit-name">{chosen.name}</span>}
          {one &&
            writes &&
            // What is inside an instance is sized by its component; its overrides are set in the inspector.
            !isInner(chosen.id) &&
            HANDLES.map((side) => <span key={side} class={`edit-handle edit-${side}`} data-handle={side} aria-label={`Resize from the ${side} side`} />)}
        </div>
      ))}
      {marks.guides.map((guide, index) => (
        <div key={`g${index}`} class="edit-guide" style={guide.axis === 'x' ? { left: `${guide.at}px`, top: `${guide.from}px`, height: `${guide.to - guide.from}px` } : { top: `${guide.at}px`, left: `${guide.from}px`, width: `${guide.to - guide.from}px` }} />
      ))}
      {marks.gaps.map((gap, index) => {
        const size = Math.round(gap.to - gap.from);
        const box = gap.axis === 'x' ? { left: `${gap.from}px`, top: `${gap.at}px`, width: `${size}px` } : { top: `${gap.from}px`, left: `${gap.at}px`, height: `${size}px` };
        return (
          <div key={`d${index}`} class={`edit-gap edit-gap-${gap.axis}`} style={box}>
            <span class="edit-gap-size">{size}</span>
          </div>
        );
      })}
      {marks.drop && <div class="edit-drop" style={at(marks.drop)} />}
      {marks.writing && <Writing editor={editor} writing={marks.writing} />}
    </div>
  );
}

function Writing({ editor, writing }: { editor: Editor; writing: NonNullable<Marks['writing']> }) {
  const done = useRef(false);
  const style: Record<string, string> = { ...at(writing.rect), ...Object.fromEntries(Object.entries(writing.font).map(([name, value]) => [name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase()), value])) };
  return (
    <textarea
      class="edit-text"
      aria-label="The text, written in place"
      style={style}
      value={writing.text}
      ref={(area) => {
        if (area && document.activeElement !== area && !done.current) {
          area.focus();
          area.select();
        }
      }}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === 'Escape') {
          done.current = true;
          editor.wrote(null);
        } else if (event.key === 'Enter' && !event.shiftKey) {
          event.preventDefault();
          done.current = true;
          editor.wrote(event.currentTarget.value);
        }
      }}
      onFocusOut={(event) => !done.current && ((done.current = true), editor.wrote(event.currentTarget.value))}
    />
  );
}

/** Whether a press is on something of the editor's own (a handle, the text being written), which the board leaves to it. */
export const isEditMark = (target: EventTarget | null): boolean => target instanceof Element && !!target.closest('[data-handle], .edit-text');

