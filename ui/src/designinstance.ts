// An instance of a component, anywhere a tree has one, as the daemon has
// it (`design::instance`), held to the same cases (`designcases.json`):
// what it comes to drawn (`resolve`: the component's tree with the
// variant's and the instance's props over its defaults, `if`, `when` and
// `binds` worked out, each override laid over the node its path names, and
// each child given in the slot it says), which overrides name no node of
// it any more (`unused`), and whether a component would hold itself
// (`loops`). Beside those, what the canvas does to an instance as plain
// values, each with its cases (`designinstance.test.ts`): an override set
// or reset, an instance detached into the nodes it comes to, and a
// selection made a component of its own with an instance in its place.
//
// A node inside an instance is selected on the canvas by its instance's id
// and its path joined by `/` (`hero/label`): no id holds a `/`, so such a
// name is never a node of the screen's own.

import type { Written } from './designedit.ts';
import { freshened, idsIn, pathTo, placeOf, withNode, withProp, withStyle } from './designedit.ts';
import { PROPS } from './designtree.ts';
import type { NodeKind } from './designtree.ts';
import type { Json } from './designvalues.ts';
import { isMapping } from './designvalues.ts';

type Raw = Record<string, Json>;
/** The components an instance may name, each as its file holds it (or as `designtree.ts` read it: the same keys). */
export type Components = ReadonlyMap<string, unknown>;

/** What an override sets as it is said, where the node's kind takes it. */
export const TEXTS = ['text', 'src', 'alt', 'href'];
const DEEPEST = 8;

const mapping = (value: unknown): Raw => (isMapping(value) ? { ...value } : {});
const list = (value: unknown): Json[] => (Array.isArray(value) ? (value as Json[]) : []);
const byCode = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);
const matches = (asked: Raw, props: Raw): boolean => Object.entries(asked).every(([name, value]) => name in props && same(props[name], value));
const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

/** The components a tree holds instances of, by name, wherever in it. */
export function instanced(node: unknown, into: Set<string>): Set<string> {
  if (!isMapping(node)) return into;
  if (node.kind === 'instance' && isMapping(node.props) && typeof node.props.component === 'string') into.add(node.props.component);
  for (const child of list(node.children)) instanced(child, into);
  return into;
}

/**
 * Why the component `name`, as `value` has it, would hold an instance of
 * itself, directly or through `others` (each its name and what its file
 * holds): the daemon's sentence naming the loop. None where it would not.
 */
export function loops(name: string, value: unknown, others: [string, unknown][]): string | null {
  const uses = new Map<string, string[]>();
  for (const [other, held] of others) if (other !== name) uses.set(other, [...instanced(mapping(held).root, new Set())].sort(byCode));
  uses.set(name, [...instanced(mapping(value).root, new Set())].sort(byCode));
  const path = [name];
  const seen = new Set<string>();
  const back = (): boolean => {
    for (const next of uses.get(path.at(-1)!) ?? []) {
      if (next === name) {
        path.push(next);
        return true;
      }
      if (seen.has(next)) continue;
      seen.add(next);
      path.push(next);
      if (back()) return true;
      path.pop();
    }
    return false;
  };
  if (!back()) return null;
  return `The component \`${name}\` would hold itself: ${path.map((one) => `\`${one}\``).join(' → ')}. An instance cannot be inside the component it is an instance of.`;
}

/** The names of the slots of a tree, in the order they come in it. */
export function slotsIn(node: unknown, into: string[] = []): string[] {
  if (!isMapping(node)) return into;
  const name = isMapping(node.props) ? node.props.name : undefined;
  if (node.kind === 'slot' && typeof name === 'string' && !into.includes(name)) into.push(name);
  for (const child of list(node.children)) slotsIn(child, into);
  return into;
}

/** Every path an override of an instance of the tree `node` may name: each node's id, and below each instance in it the paths of its component. */
export function pathsIn(node: unknown, components: Components, within: string[], into: Set<string> = new Set()): Set<string> {
  if (!isMapping(node) || typeof node.id !== 'string') return into;
  const id = node.id;
  into.add(id);
  const name = isMapping(node.props) ? node.props.component : undefined;
  const root = typeof name === 'string' ? mapping(components.get(name)).root : undefined;
  if (node.kind === 'instance' && typeof name === 'string' && root !== undefined && !within.includes(name) && within.length < DEEPEST)
    for (const path of pathsIn(root, components, [...within, name])) into.add(`${id}/${path}`);
  for (const child of list(node.children)) pathsIn(child, components, within, into);
  return into;
}

/** One override laid over another: its style and props over theirs, the rest in their place. */
function laid(under: unknown, over: Raw): Raw {
  const out = mapping(under);
  for (const [key, value] of Object.entries(over)) out[key] = (key === 'style' || key === 'props') && isMapping(out[key]) && isMapping(value) ? { ...out[key], ...value } : value;
  return out;
}

interface Flattening {
  props: Raw;
  overrides: Raw;
  given: Map<string, Raw[]>;
}

/** A value of a prop as a node's own prop says it: text as it is, anything else as JSON writes it. */
const asText = (value: Json): string => (typeof value === 'string' ? value : JSON.stringify(value));

function flat(node: unknown, w: Flattening): Raw | null {
  if (!isMapping(node)) return null;
  if (!matches(mapping(node.if), w.props)) return null;
  const id = typeof node.id === 'string' ? node.id : '';
  const said = typeof node.kind === 'string' ? node.kind : 'frame';
  const kind = (said in PROPS ? said : 'frame') as NodeKind;
  let style = mapping(node.style);
  for (const one of list(node.when)) if (isMapping(one) && matches(mapping(one.if), w.props)) style = { ...style, ...mapping(one.style) };
  const props = mapping(node.props);
  for (const [key, to] of Object.entries(mapping(node.binds))) {
    const value = typeof to === 'string' && to in w.props ? w.props[to] : undefined;
    if (value === undefined || value === null) delete props[key];
    else props[key] = asText(value);
  }
  const change = w.overrides[id];
  if (isMapping(change)) {
    for (const key of TEXTS) if (PROPS[kind].includes(key) && key in change) props[key] = change[key] as Json;
    style = { ...style, ...mapping(change.style) };
    if (kind === 'instance') {
      if (isMapping(change.props)) props.props = { ...mapping(props.props), ...change.props };
      if ('variant' in change) props.variant = change.variant as Json;
    }
  }
  if (kind === 'instance') {
    // What is said of the nodes inside an instance inside the component is carried down to it.
    const inner = mapping(props.overrides);
    for (const path of Object.keys(w.overrides).sort(byCode)) {
      const one = w.overrides[path];
      if (path.startsWith(`${id}/`) && isMapping(one)) inner[path.slice(id.length + 1)] = laid(inner[path.slice(id.length + 1)], one);
    }
    if (Object.keys(inner).length) props.overrides = inner;
  }
  const slot = kind === 'slot' && typeof props.name === 'string' ? props.name : null;
  const given = slot !== null ? w.given.get(slot) : undefined;
  const children = given?.length ? given : list(node.children).flatMap((child) => flat(child, w) ?? []);
  const out: Raw = { id, kind: kind === 'slot' ? 'frame' : said };
  if (typeof node.name === 'string') out.name = node.name;
  if (kind !== 'slot' && Object.keys(props).length) out.props = props;
  if (Object.keys(style).length) out.style = style;
  // What it says at each breakpoint, and the table it is repeated for, go with it as they are.
  for (const key of ['at', 'repeat']) if (isMapping(node[key])) out[key] = node[key];
  if (typeof node.slot === 'string') out.slot = node.slot;
  // What a node does as a prototype is played: an override's, else its own.
  const acts = isMapping(change) && 'interactions' in change ? change.interactions : node.interactions;
  if (Array.isArray(acts)) out.interactions = acts;
  if (children.length) out.children = children;
  return out;
}

/** What an instance comes to. */
export interface Resolved {
  /** Its component's tree as plain nodes, with its id; none where its component is none known, or is not drawn with its props. */
  root: Raw | null;
  /** The paths of its overrides that name no node of its component. */
  unused: string[];
  /** The ids of the children it is given that go in no slot of its component. */
  unplaced: string[];
}

/**
 * What the instance `instance` comes to with `components`. `given`, where
 * said, is what each child given to a slot is put in as: the renderer marks
 * them so, to draw them as the screen's own nodes.
 */
export function resolve(instance: unknown, components: Components, given: (child: Raw) => Raw = (child) => child): Resolved {
  const node = mapping(instance);
  const said = mapping(node.props);
  const overrides = mapping(said.overrides);
  const children = list(node.children).filter(isMapping) as Raw[];
  const ids = (nodes: Raw[]) => nodes.flatMap((one) => (typeof one.id === 'string' ? [one.id] : []));
  const name = typeof said.component === 'string' ? said.component : '';
  const component = components.get(name);
  if (!isMapping(component)) return { root: null, unused: Object.keys(overrides).sort(byCode), unplaced: ids(children) };
  let props: Raw = Object.fromEntries(list(component.props).flatMap((prop) => (isMapping(prop) && typeof prop.name === 'string' && 'default' in prop ? [[prop.name, prop.default as Json]] : [])));
  const variant = list(component.variants).find((one) => isMapping(one) && typeof said.variant === 'string' && one.name === said.variant);
  if (isMapping(variant)) props = { ...props, ...mapping(variant.props) };
  props = { ...props, ...mapping(said.props) };
  const root = component.root;
  const slots = slotsIn(root);
  const placed = new Map<string, Raw[]>();
  const unplaced: string[] = [];
  for (const child of children) {
    const slot = typeof child.slot === 'string' ? child.slot : slots[0];
    if (slot === undefined || !slots.includes(slot)) {
      unplaced.push(...ids([child]));
      continue;
    }
    const { slot: _said, ...rest } = child;
    placed.set(slot, [...(placed.get(slot) ?? []), given(rest)]);
  }
  const known = pathsIn(root, components, [name]);
  const unused = Object.keys(overrides).filter((path) => !known.has(path)).sort(byCode);
  const drawn = flat(root, { props, overrides, given: placed });
  if (drawn) {
    drawn.id = node.id ?? null;
    if (typeof node.name === 'string') drawn.name = node.name;
    const style = { ...mapping(drawn.style), ...mapping(node.style) };
    if (Object.keys(style).length) drawn.style = style;
    // The instance's own style at each breakpoint over its component's top node's there.
    const at = mapping(drawn.at);
    for (const [name, said] of Object.entries(mapping(node.at))) at[name] = { ...mapping(at[name]), ...mapping(said) };
    if (Object.keys(at).length) drawn.at = at;
    if (isMapping(node.repeat)) drawn.repeat = node.repeat;
    if (typeof node.slot === 'string') drawn.slot = node.slot;
    else delete drawn.slot;
    // An instance's own interactions are what it does; else its component's top node's.
    if (Array.isArray(node.interactions)) drawn.interactions = node.interactions;
  }
  return { root: drawn, unused, unplaced };
}

// ---- What the canvas does to an instance -------------------------------------------

/** Whether a selected name is a node inside an instance (`hero/label`), not one of the screen's own. */
export const isInner = (id: string): boolean => id.includes('/');

/** A name inside an instance, as its instance's id and the path below it. */
export function innerOf(id: string): { owner: string; path: string } {
  const at = id.indexOf('/');
  return { owner: id.slice(0, at), path: id.slice(at + 1) };
}

/** The instance of the screen `owner` names, as written. */
export const instanceIn = (screen: Written, owner: string): Raw | null => {
  const node = pathTo(screen.root, owner)?.at(-1);
  return node && node.kind === 'instance' ? node : null;
};

/**
 * The node a name inside an instance comes to, as it is drawn: the
 * component's node with every override laid over it, and the override
 * said of it at its own path. None where the path names nothing drawn.
 */
export function innerNode(screen: Written, id: string, components: Components): { node: Raw; override: Raw; component: string } | null {
  const { owner, path } = innerOf(id);
  let instance: Raw | null = instanceIn(screen, owner);
  const override = mapping(mapping(mapping(instance?.props).overrides)[path]);
  const parts = path.split('/');
  for (const [depth, part] of parts.entries()) {
    if (!instance) return null;
    const component = String(mapping(instance.props).component ?? '');
    const drawn = resolve(instance, components).root;
    if (!drawn) return null;
    // The component's top node is drawn as the instance, under the instance's id.
    const top = mapping(components.get(component)).root;
    const found = isMapping(top) && top.id === part ? drawn : pathTo(drawn, part)?.at(-1);
    if (!found) return null;
    if (depth === parts.length - 1) return { node: found, override, component };
    instance = found.kind === 'instance' ? found : null;
  }
  return null;
}

/** `screen` with the override of the node inside an instance named by `id` changed by `change`; one that comes to nothing is taken away. */
export function withOverride(screen: Written, id: string, change: (override: Raw) => Raw): Written {
  const { owner, path } = innerOf(id);
  return withNode(screen, owner, (node) => {
    const props = mapping(node.props);
    const overrides = mapping(props.overrides);
    const next = change(mapping(overrides[path]));
    if (isMapping(next.style) && Object.keys(next.style).length === 0) delete next.style;
    if (isMapping(next.props) && Object.keys(next.props).length === 0) delete next.props;
    if (Object.keys(next).length) overrides[path] = next;
    else delete overrides[path];
    if (Object.keys(overrides).length) props.overrides = overrides;
    else delete props.overrides;
    return { ...node, props };
  });
}

/** An override with `key` (a style property, where `style` is said) set to `value`, or taken away where it is null. */
export function overriding(override: Raw, key: string, value: Json | null, style = false): Raw {
  const next = { ...override };
  if (style) {
    const sheet = mapping(next.style);
    if (value === null || value === '') delete sheet[key];
    else sheet[key] = value;
    next.style = sheet;
  } else if (value === null) delete next[key];
  else next[key] = value;
  return next;
}

/** `screen` with a style property of the node `id` set (null: taken away): of the screen's own node, or overridden of one inside an instance. */
export const withStyleAt = (screen: Written, id: string, property: string, value: Json | null): Written =>
  isInner(id) ? withOverride(screen, id, (one) => overriding(one, property, value, true)) : withStyle(screen, id, property, value);

/** `screen` with a prop of the node `id` set (null: taken away), as `withStyleAt` sets a style property. */
export const withPropAt = (screen: Written, id: string, prop: string, value: Json | null): Written =>
  isInner(id) ? withOverride(screen, id, (one) => overriding(one, prop, value)) : withProp(screen, id, prop, value);

/** An instance with nothing of its component's changed: no overrides, and its props as its variant has them. */
export function reset(screen: Written, id: string): Written {
  return withNode(screen, id, (node) => {
    const { overrides: _o, props: _p, ...rest } = mapping(node.props);
    return { ...node, props: rest };
  });
}

/**
 * `screen` with the instance `id` made the plain nodes it comes to, its
 * overrides laid in and its children in its slots; each node given an id
 * no other node of the screen has. Where it comes to nothing, the sentence why.
 */
export function detached(screen: Written, id: string, components: Components): { screen: Written } | { wrong: string } {
  const instance = instanceIn(screen, id);
  if (!instance) return { wrong: `\`${id}\` is no instance to detach.` };
  const name = String(mapping(instance.props).component ?? '');
  if (!components.has(name)) return { wrong: `There is no component called ${name} to detach \`${id}\` from.` };
  const drawn = resolve(instance, components).root;
  if (!drawn) return { wrong: `\`${id}\` draws nothing with the props it is given, so there is nothing to detach it into.` };
  const mine = new Set(idsIn(instance));
  const fresh = freshened(drawn, idsIn(screen.root).filter((one) => !mine.has(one)));
  return { screen: withNode(screen, id, () => fresh) };
}

/** What makes a node's place in its parent rather than what it is: kept by the instance left in its place. */
const PLACING = ['position', 'left', 'top', 'right', 'bottom', 'margin', 'margin-top', 'margin-right', 'margin-bottom', 'margin-left', 'margin-inline', 'margin-block', 'flex', 'flex-grow', 'flex-shrink', 'flex-basis', 'align-self', 'grid-column', 'grid-row', 'z-index'];

/** A component's name from what a node is called: small letters, digits and `-`, beginning with a letter. */
export function componentName(said: string): string {
  const name = said.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^[^a-z]+|-+$/g, '').slice(0, 40);
  return name || 'component';
}

/**
 * The nodes `ids` of `screen` (siblings, in their order) made the component
 * `name`: its file, and the screen with an instance of it in their place.
 * One node is the component's root, several a frame holding them.
 */
export function madeComponent(screen: Written, ids: string[], name: string, title: string): { component: Raw; screen: Written; instance: string } | { wrong: string } {
  const root = String(mapping(screen.root).id ?? '');
  const places = ids.map((one) => placeOf(screen, one));
  if (!ids.length || ids.includes(root) || places.some((one) => one === null)) return { wrong: 'Select one node, or nodes side by side, inside a frame to make a component of them.' };
  const parent = places[0]!.parent;
  if (places.some((one) => one!.parent !== parent)) return { wrong: 'The nodes of a component are side by side, under one parent: select nodes of one parent.' };
  const holder = pathTo(screen.root, parent)!.at(-1)!;
  const nodes = list(holder.children).filter((child) => isMapping(child) && ids.includes(String(child.id))) as Raw[];
  const placing: Raw = {};
  const strip = (node: Raw): Raw => {
    const { slot: _slot, ...rest } = node;
    if (!isMapping(rest.style)) return rest;
    const style = { ...rest.style };
    for (const key of PLACING) if (key in style) (placing[key] = style[key] as Json), delete style[key];
    return Object.keys(style).length ? { ...rest, style } : (({ style: _s, ...bare }) => bare)(rest);
  };
  const body: Raw = nodes.length === 1 ? strip(structuredClone(nodes[0]!)) : { id: 'root', kind: 'frame', name: title, style: { display: 'flex', 'flex-direction': 'column', gap: '8px' }, children: nodes.map((one) => (({ slot: _slot, ...rest }) => rest)(structuredClone(one))) };
  const component: Raw = { name, title, root: { ...body, name: typeof body.name === 'string' ? body.name : title } };
  const slot = typeof nodes[0]!.slot === 'string' ? nodes[0]!.slot : undefined;
  const taken = idsIn(screen.root).filter((one) => !ids.includes(one) && !nodes.some((node) => idsIn(node).includes(one)));
  const instance = freshened({ id: name, kind: 'instance', name: title, props: { component: name }, ...(Object.keys(placing).length ? { style: placing } : {}), ...(slot ? { slot } : {}) }, taken);
  const at = Math.min(...places.map((one) => one!.at));
  const next = withNode(screen, parent, (one) => {
    const kept = list(one.children).filter((child) => !(isMapping(child) && ids.includes(String(child.id))));
    return { ...one, children: [...kept.slice(0, at), instance, ...kept.slice(at)] };
  });
  return { component, screen: next, instance: String(instance.id) };
}

/** The overrides of an instance of `screen`, each its path and whether it names a node of its component still. */
export function overridesOf(instance: Raw, components: Components): { path: string; unused: boolean }[] {
  const unused = new Set(resolve(instance, components).unused);
  return Object.keys(mapping(mapping(instance.props).overrides))
    .sort(byCode)
    .map((path) => ({ path, unused: unused.has(path) }));
}
