// Auto-layout first on the canvas (card 910, C10), as plain values: what a resize comes to (Fill, Hug or pixels),
// what taking a size or a placing away writes at a breakpoint, and the selection wrapped in a frame that lays it out
// or a frame's children put in its place. What is designed is a web page, not a drawing: flow is the default, and
// placing at a point is asked for by name. Each with its cases (`designauto.test.ts`).
//
// **At a breakpoint, taking a value away writes one.** A narrower breakpoint's style is laid over every wider one's
// (`styleAt`), so deleting its own value there lays the wider value back: Hug writes `auto`, and Place in flow
// `position: static`, where a wider style sets them; at the base, or where nothing wider does, the value goes.

import type { Breakpoint } from './designbreakpoints.ts';
import { isBase, styleAt } from './designbreakpoints.ts';
import { freshId, idsIn, pathTo, placeOf, withNode, withStyle, withStyleThere } from './designedit.ts';
import type { Written } from './designedit.ts';
import type { Style } from './designtree.ts';
import type { Json } from './designvalues.ts';
import { isMapping } from './designvalues.ts';

type Raw = Record<string, Json>;

/** How near, in the screen's pixels, a resize comes onto Fill or Hug to be taken as it. */
export const SNAPPED = 6;

/** What a resize of a node in flow comes to: its parent's inner size (Fill), what its content needs (Hug), or pixels. */
export function sizedAs(size: number, fill: number, hug: number, snap = SNAPPED): 'fill' | 'hug' | number {
  if (Math.abs(size - fill) <= snap) return 'fill';
  if (Math.abs(size - hug) <= snap) return 'hug';
  return Math.round(size);
}

/** The node `id`'s style and what it says at each breakpoint, from the screen as written. */
function styleOf(screen: Written, id: string): { style: Style; at: Record<string, Style> } {
  const node = pathTo(screen.root, id)?.at(-1);
  const style = (isMapping(node?.style) ? node.style : {}) as Style;
  const at = (isMapping(node?.at) ? node.at : {}) as Record<string, Style>;
  return { style, at };
}

/** Whether a style wider than the breakpoint `there` says `property` of the node `id`: what deleting its own would lay back. */
export function widerSays(screen: Written, id: string, list: Breakpoint[], there: string, property: string): boolean {
  const { style, at } = styleOf(screen, id);
  const { [there]: _own, ...wider } = at;
  const said = styleAt(style, wider, list, there)[property];
  return said !== undefined && said !== null && said !== '';
}

/** Where a change is written: the node's own style, or what it says at the breakpoint `there`. */
export function styledAt(screen: Written, id: string, there: string | null, property: string, value: Json | null): Written {
  return there ? withStyleThere(screen, id, there, property, value) : withStyle(screen, id, property, value);
}

/** The breakpoint edited in a frame at `name`: none for the screen's own frame, or the widest. */
export const thereOf = (list: Breakpoint[], name: string | null): string | null => (name !== null && !isBase(list, name) ? name : null);

/** `property` (`width`, `height`) taken away, as Hug: `auto` at a breakpoint where a wider style says it, else gone. */
export function hugged(screen: Written, id: string, list: Breakpoint[], there: string | null, property: string): Written {
  const value = there && widerSays(screen, id, list, there, property) ? 'auto' : null;
  return styledAt(screen, id, there, property, value);
}

/** A resize written: Fill as `100%`, Hug as taken away, or pixels. */
export function resized(screen: Written, id: string, list: Breakpoint[], there: string | null, property: string, as: 'fill' | 'hug' | number): Written {
  if (as === 'hug') return hugged(screen, id, list, there, property);
  return styledAt(screen, id, there, property, as === 'fill' ? '100%' : `${as}px`);
}

/** The node placed freely where it is drawn: `position: absolute` with its edges, at the breakpoint edited. */
export function placedFreely(screen: Written, id: string, there: string | null, edges: { left: number; top: number }): Written {
  let next = styledAt(screen, id, there, 'position', 'absolute');
  next = styledAt(next, id, there, 'left', `${Math.round(edges.left)}px`);
  return styledAt(next, id, there, 'top', `${Math.round(edges.top)}px`);
}

/** The node put back in flow: its placing taken away, or `static` and edges `auto` at a breakpoint where a wider style places it. */
export function inFlow(screen: Written, id: string, list: Breakpoint[], there: string | null): Written {
  const wider = there !== null && widerSays(screen, id, list, there, 'position');
  let next = styledAt(screen, id, there, 'position', wider ? 'static' : null);
  for (const edge of ['left', 'top', 'right', 'bottom']) {
    next = styledAt(next, id, there, edge, wider && widerSays(screen, id, list, there!, edge) ? 'auto' : null);
  }
  return next;
}

/** Whether boxes sit across, side by side, rather than down: each begins right of where the one before it ends. */
export function across(boxes: { x: number; y: number; width: number; height: number }[]): boolean {
  if (boxes.length < 2) return false;
  const sorted = [...boxes].sort((a, b) => a.x - b.x);
  return sorted.every((one, at) => at === 0 || one.x >= sorted[at - 1]!.x + sorted[at - 1]!.width - 1);
}

/** The room between boxes laid out along a line, rounded: what a frame wrapping them keeps as its gap. */
export function gapOf(boxes: { x: number; y: number; width: number; height: number }[], row: boolean): number {
  const sorted = [...boxes].sort((a, b) => (row ? a.x - b.x : a.y - b.y));
  const room = sorted.slice(1).map((one, at) => (row ? one.x - (sorted[at]!.x + sorted[at]!.width) : one.y - (sorted[at]!.y + sorted[at]!.height)));
  const kept = room.filter((one) => one > 0);
  return kept.length ? Math.round(kept.reduce((sum, one) => sum + one, 0) / kept.length) : 8;
}

/**
 * The siblings `ids` put in a new frame at the first's place, in their order there: a row that wraps where they sit
 * across, a column where they sit down, its gap what was between them. With the new frame's id; or why not.
 */
export function wrapped(screen: Written, ids: string[], row: boolean, gap: number): { screen: Written; id: string } | { wrong: string } {
  const places = ids.map((id) => placeOf(screen, id));
  if (!ids.length || places.some((place) => place === null)) return { wrong: 'Select one or more nodes of a frame to wrap them in auto layout.' };
  const parent = places[0]!.parent;
  if (places.some((place) => place!.parent !== parent)) return { wrong: 'Wrap in auto layout takes nodes side by side in one frame: select those of one parent.' };
  const holder = pathTo(screen.root, parent)!.at(-1)!;
  const children = (Array.isArray(holder.children) ? holder.children : []).filter(isMapping) as Raw[];
  const taken = children.filter((child) => ids.includes(String(child.id)));
  const first = Math.min(...places.map((place) => place!.at));
  const id = freshId('frame', idsIn(screen.root));
  const style: Raw = row ? { display: 'flex', 'flex-direction': 'row', 'flex-wrap': 'wrap', gap: `${gap}px` } : { display: 'flex', 'flex-direction': 'column', gap: `${gap}px` };
  const frame: Raw = { id, kind: 'frame', name: 'Frame', style, children: structuredClone(taken) };
  const next = withNode(screen, parent, (node) => {
    const rest = children.filter((child) => !ids.includes(String(child.id)));
    const at = children.slice(0, first).filter((child) => !ids.includes(String(child.id))).length;
    return { ...node, children: [...rest.slice(0, at), frame, ...rest.slice(at)] };
  });
  return { screen: next, id };
}

/** The frame `id`'s children put in its place, in their order, the frame taken out; or why not. */
export function unwrapped(screen: Written, id: string): { screen: Written } | { wrong: string } {
  const place = placeOf(screen, id);
  const node = pathTo(screen.root, id)?.at(-1);
  if (!place || !node) return { wrong: 'Select a frame inside another to remove its auto layout.' };
  if (node.kind !== 'frame') return { wrong: 'Remove auto layout takes a frame, whose children are put in its place.' };
  const inside = (Array.isArray(node.children) ? node.children : []).filter(isMapping) as Raw[];
  const next = withNode(screen, place.parent, (holder) => {
    const children = (Array.isArray(holder.children) ? holder.children : []).filter(isMapping) as Raw[];
    return { ...holder, children: [...children.slice(0, place.at), ...inside, ...children.slice(place.at + 1)] };
  });
  return { screen: next };
}

/** What the inspector notes of a node's style at the breakpoint edited, never refusing it. */
export function notesOf(style: Style, list: Breakpoint[]): string[] {
  const notes: string[] = [];
  if (style.position === 'absolute') notes.push('Placed freely: it does not move as the page narrows.');
  const narrowest = list[0];
  const width = typeof style.width === 'string' ? /^(\d+(?:\.\d+)?)px$/.exec(style.width) : null;
  if (narrowest && width && Number(width[1]) > narrowest.width) notes.push(`Wider than ${narrowest.name} (${narrowest.width}px).`);
  return notes;
}
