// A screen's tree changed one edit at a time, as plain values: what the
// visual editor does to the file (`views/designedit.tsx`), each edit a
// function of the screen as it is written to the screen as it is to be,
// with nothing of the page. A node is found by its id; a new one, or one
// pasted, is given ids no node of the screen has. Each with its cases
// (`designedit.test.ts`).

import type { Json } from './designvalues.ts';
import { isMapping } from './designvalues.ts';

/** A screen as it is written: a mapping with its `root`. */
export type Written = Record<string, Json>;
type Raw = Record<string, Json>;

const childrenOf = (node: Raw): Raw[] => (Array.isArray(node.children) ? (node.children.filter(isMapping) as Raw[]) : []);

/** The nodes from the root to the node `id`, the root first; none where there is no such node. */
export function pathTo(root: Json | undefined, id: string): Raw[] | null {
  if (!isMapping(root)) return null;
  if (root.id === id) return [root];
  for (const child of childrenOf(root)) {
    const below = pathTo(child, id);
    if (below) return [root, ...below];
  }
  return null;
}

/** Every id of the tree under `root`, `root`'s own too. */
export function idsIn(root: Json | undefined): string[] {
  if (!isMapping(root)) return [];
  return [...(typeof root.id === 'string' ? [root.id] : []), ...childrenOf(root).flatMap(idsIn)];
}

/** An id no node of `taken` has: `<stem>`, else `<stem>-2`, `<stem>-3`, … */
export function freshId(stem: string, taken: readonly string[]): string {
  const base = stem.replace(/[^A-Za-z0-9_-]/g, '-').replace(/^-+|-+$/g, '') || 'node';
  if (!taken.includes(base)) return base;
  for (let n = 2; ; n += 1) if (!taken.includes(`${base}-${n}`)) return `${base}-${n}`;
}

/** `node` and everything in it with ids none of `taken` has, and none of each other's. */
export function freshened(node: Raw, taken: readonly string[]): Raw {
  const used = [...taken];
  const walk = (one: Raw): Raw => {
    const id = freshId(typeof one.id === 'string' ? one.id.replace(/-[0-9]+$/, '') : 'node', used);
    used.push(id);
    const copy: Raw = { ...one, id };
    if (Array.isArray(one.children)) copy.children = childrenOf(one).map(walk);
    return copy;
  };
  return walk(structuredClone(node));
}

/** `screen` with the node `id` changed by `change`: the screen as it was where there is no such node. */
export function withNode(screen: Written, id: string, change: (node: Raw) => Raw): Written {
  const copy = structuredClone(screen);
  const path = pathTo(copy.root, id);
  if (!path) return screen;
  const node = path.at(-1)!;
  const changed = change(node);
  if (path.length === 1) copy.root = changed;
  else {
    const parent = path.at(-2)!;
    parent.children = childrenOf(parent).map((child) => (child === node ? changed : child));
  }
  return copy;
}

/** A node's style with `property` set to `value`, or taken away where it is null. */
export function withStyle(screen: Written, id: string, property: string, value: Json | null): Written {
  return withNode(screen, id, (node) => {
    const style = isMapping(node.style) ? { ...node.style } : {};
    if (value === null || value === '') delete style[property];
    else style[property] = value;
    const { style: _was, ...rest } = node;
    return Object.keys(style).length ? { ...rest, style } : rest;
  });
}

/**
 * A node's style at the breakpoint `at` with `property` set to `value`, or
 * taken away where it is null: what is laid over its own style there and
 * narrower (`designbreakpoints.ts`). Nothing left at a breakpoint, it says nothing there.
 */
export function withStyleThere(screen: Written, id: string, at: string, property: string, value: Json | null): Written {
  return withNode(screen, id, (node) => {
    const all = isMapping(node.at) ? { ...node.at } : {};
    const there = isMapping(all[at]) ? { ...(all[at] as Record<string, Json>) } : {};
    if (value === null || value === '') delete there[property];
    else there[property] = value;
    if (Object.keys(there).length) all[at] = there;
    else delete all[at];
    const { at: _was, ...rest } = node;
    return Object.keys(all).length ? { ...rest, at: all } : rest;
  });
}

/** A node's props with `prop` set to `value`, or taken away where it is null. */
export function withProp(screen: Written, id: string, prop: string, value: Json | null): Written {
  return withNode(screen, id, (node) => {
    const props = isMapping(node.props) ? { ...node.props } : {};
    if (value === null) delete props[prop];
    else props[prop] = value;
    const { props: _was, ...rest } = node;
    return Object.keys(props).length ? { ...rest, props } : rest;
  });
}

/** A node called `name` in the layers, or by its id again where `name` is empty. */
export const withName = (screen: Written, id: string, name: string): Written =>
  withNode(screen, id, (node) => {
    const { name: _was, ...rest } = node;
    return name.trim() ? { ...rest, name: name.trim() } : rest;
  });

/** The parent of the node `id`, and where it is among its children: none for the root and for what is not there. */
export function placeOf(screen: Written, id: string): { parent: string; at: number; count: number } | null {
  const path = pathTo(screen.root, id);
  if (!path || path.length < 2) return null;
  const parent = path.at(-2)!;
  const siblings = childrenOf(parent);
  return { parent: String(parent.id), at: siblings.indexOf(path.at(-1)!), count: siblings.length };
}

/** `screen` with the node `id` taken out of where it is and put among `parent`'s children at `at` (counted without it). */
export function moved(screen: Written, id: string, parent: string, at: number): Written {
  const node = pathTo(screen.root, id)?.at(-1);
  if (!node || id === String((screen.root as Raw | undefined)?.id) || pathTo(node, parent)) return screen;
  const without = removed(screen, [id]);
  return withNode(without, parent, (holder) => {
    const children = childrenOf(holder);
    const index = Math.max(0, Math.min(at, children.length));
    return { ...holder, children: [...children.slice(0, index), structuredClone(node), ...children.slice(index)] };
  });
}

/** `screen` with each of the nodes `ids` taken out, the root never. */
export function removed(screen: Written, ids: readonly string[]): Written {
  const copy = structuredClone(screen);
  const walk = (node: Raw): Raw => {
    if (!Array.isArray(node.children)) return node;
    return { ...node, children: childrenOf(node).filter((child) => !ids.includes(String(child.id))).map(walk) };
  };
  if (isMapping(copy.root)) copy.root = walk(copy.root);
  return copy;
}

/** `screen` with `node` put among `parent`'s children at `at` (at the end where `at` is past it), its ids made fresh. */
export function inserted(screen: Written, parent: string, at: number, node: Raw): { screen: Written; id: string } {
  const fresh = freshened(node, idsIn(screen.root));
  const next = withNode(screen, parent, (holder) => {
    const children = childrenOf(holder);
    const index = Math.max(0, Math.min(at, children.length));
    return { ...holder, children: [...children.slice(0, index), fresh, ...children.slice(index)] };
  });
  return { screen: next, id: String(fresh.id) };
}

/** Whether a node of `kind` may hold others: a frame (but an input), a slot, an instance (what fills its slot). */
export const holds = (node: Raw): boolean =>
  (node.kind === 'frame' && !['input', 'textarea'].includes(String(isMapping(node.props) ? node.props.tag : ''))) || node.kind === 'slot' || node.kind === 'instance';

/** Where something put in beside the selection goes: into it where it holds others, else after it in its parent; into the root where nothing is selected. */
export function whereToPut(screen: Written, selected: string | null): { parent: string; at: number } {
  const root = screen.root as Raw;
  const node = selected ? pathTo(root, selected)?.at(-1) : null;
  if (!node || holds(node)) {
    const into = node ?? root;
    return { parent: String(into.id), at: childrenOf(into).length };
  }
  const place = placeOf(screen, String(node.id))!;
  return { parent: place.parent, at: place.at + 1 };
}

/** What the insert panel puts in, each a node with an id it will be made fresh from. */
export const BLANKS: Record<'frame' | 'text' | 'image', Raw> = {
  frame: { id: 'frame', kind: 'frame', name: 'Frame', style: { display: 'flex', 'flex-direction': 'column', gap: '8px', padding: '16px', 'min-height': '48px' } },
  text: { id: 'text', kind: 'text', name: 'Text', props: { tag: 'p', text: 'Text' } },
  image: { id: 'image', kind: 'image', name: 'Image', props: { alt: 'A picture' }, style: { width: '160px', height: '120px', background: '#d0d4dc' } },
};

/** An instance of the component `name`, with no props of its own yet. */
export const instanceOf = (name: string, title: string): Raw => ({ id: name, kind: 'instance', name: title, props: { component: name, props: {} } });

/** A screen as its file is written. */
export const written = (screen: Written): string => `${JSON.stringify(screen, null, 2)}\n`;

/**
 * What one screen's edits were and could be again: each text it had
 * before an edit (the newest last), and each it had before an undo.
 */
export interface History {
  past: string[];
  future: string[];
}

/** The most edits a screen's history keeps. */
export const KEPT = 200;

/** `history` after an edit from `was`: what was is kept, and nothing can be done again. */
export const edited = (history: History, was: string): History => ({ past: [...history.past, was].slice(-KEPT), future: [] });

/** `history` after an undo from `now`: the text to put back, and the history after it; none where there is nothing to undo. */
export function undone(history: History, now: string): { text: string; history: History } | null {
  const text = history.past.at(-1);
  return text === undefined ? null : { text, history: { past: history.past.slice(0, -1), future: [...history.future, now] } };
}

/** `history` after a redo from `now`, as `undone` the other way. */
export function redone(history: History, now: string): { text: string; history: History } | null {
  const text = history.future.at(-1);
  return text === undefined ? null : { text, history: { past: [...history.past, now], future: history.future.slice(0, -1) } };
}
