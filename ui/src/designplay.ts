// Play (D5): a flow of a design run as the prototype it is. The pure part,
// each with its cases (`designplay.test.ts`): which drawn element does
// what (`boundIn`, by the marks the renderer gives each element), a screen
// drawn with the variants swapped to while it is played (`withVariants`),
// where the player is (`Played`: the screens gone through, the overlays
// open), how long a transition takes and how it eases (from tokens where
// they are named), what each layer does as one screen gives way to another
// (`layered`), the transition back the way one came (`reversed`), and
// smart animate's tween of a node matched by its id across two screens
// (`tweened`). What draws and listens is `views/designplayer.tsx`.

import type { Written } from './designedit.ts';
import { resolve, withPropAt } from './designinstance.ts';
import { resolved } from './designlib.ts';
import type { Direction, Interaction, Transition, TransitionType } from './designprototype.ts';
import type { Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';
import { isCubicBezier, isMapping, reference } from './designvalues.ts';

type Raw = Record<string, Json>;

/** What a drawn element does: its key (a node's id, or an instance's and the path inside it), its interactions, and the instance a swap of it swaps. */
export interface Bound {
  key: string;
  interactions: Interaction[];
  swaps: string | null;
}

const GIVEN = Symbol('given');
const childrenOf = (node: Raw): Raw[] => (Array.isArray(node.children) ? (node.children.filter(isMapping) as Raw[]) : []);
const actsOf = (node: Raw): Interaction[] => (Array.isArray(node.interactions) ? (node.interactions.filter(isMapping) as unknown as Interaction[]) : []);

/**
 * Every element of a screen drawn by the renderer that does anything, by
 * the key it is found by (`nodeElement`): the screen's own nodes by their
 * ids, what an instance draws by the instance and the path inside it, as
 * the renderer marks them; an instance does what it says, else what its
 * component's top node does. A swap swaps the instance it is said in: an
 * instance of the screen itself, or the one a component's node is drawn in.
 */
export function boundIn(root: unknown, components: ReadonlyMap<string, unknown>): Bound[] {
  const found: Bound[] = [];
  const walk = (node: Raw, owner: string | null, prefix: string, swaps: string | null, within: string[]) => {
    const own = owner === null || (node as { [GIVEN]?: true })[GIVEN];
    const id = String(node.id ?? '');
    const key = own ? id : `${owner}/${prefix}${id}`;
    if (node.kind === 'instance') {
      const name = isMapping(node.props) && typeof node.props.component === 'string' ? node.props.component : '';
      if (within.includes(name) || within.length >= 8) return;
      const drawn = resolve(node, components, (child) => Object.assign({ ...child }, { [GIVEN]: true }) as unknown as Raw).root;
      if (!drawn) return;
      const acts = actsOf(drawn);
      if (acts.length) found.push({ key, interactions: acts, swaps: key });
      const [inner, deeper] = own ? [id, ''] : [owner!, `${prefix}${id}/`];
      for (const child of childrenOf(drawn)) walk(child, (child as { [GIVEN]?: true })[GIVEN] ? null : inner, deeper, key, [...within, name]);
      return;
    }
    const acts = actsOf(node);
    if (acts.length) found.push({ key, interactions: acts, swaps: own ? null : swaps });
    for (const child of childrenOf(node)) walk(child, (child as { [GIVEN]?: true })[GIVEN] || own ? null : owner, prefix, own ? null : swaps, within);
  };
  if (isMapping(root)) walk(root, null, '', null, []);
  return found;
}

/** A screen with the variants swapped to while it is played: each instance's by its key (an instance inside another by its override). */
export function withVariants(screen: Written, swapped: ReadonlyMap<string, string>): Written {
  let out = screen;
  for (const [key, variant] of swapped) out = withPropAt(out, key, 'variant', variant);
  return out;
}

// ---- Where the player is --------------------------------------------------------------

/** An overlay open over the screen: which screen, where, over what, and how it came. */
export interface Overlay {
  screen: string;
  position: 'centre' | 'anchored';
  /** Where it is anchored: the box of what opened it, in the screen's pixels. */
  anchor: { x: number; y: number; width: number; height: number } | null;
  backdrop: string;
  closeOutside: boolean;
  transition: Transition | null;
}

/** The screens gone through, the last shown, each with the transition it came by; and the overlays open over it. */
export interface Played {
  screens: { screen: string; came: Transition | null }[];
  overlays: Overlay[];
}

export const started = (start: string): Played => ({ screens: [{ screen: start, came: null }], overlays: [] });
export const shownOf = (played: Played): string => played.screens.at(-1)!.screen;

/** Gone to `screen`: what was open over the screen is closed, as a link would. */
export const navigated = (played: Played, screen: string, came: Transition | null): Played => ({ screens: [...played.screens, { screen, came }], overlays: [] });

export const opened = (played: Played, overlay: Overlay): Played => ({ ...played, overlays: [...played.overlays, overlay] });

export const closed = (played: Played): Played => ({ ...played, overlays: played.overlays.slice(0, -1) });

/** Back: the overlay on top closed, else the screen before; where there is none, as it is. */
export function backed(played: Played): Played {
  if (played.overlays.length) return closed(played);
  return played.screens.length > 1 ? { ...played, screens: played.screens.slice(0, -1) } : played;
}

// ---- Transitions ------------------------------------------------------------------------

/** How long a transition takes where it says nothing, and what it eases by. */
export const DEFAULT_MS = 300;
export const DEFAULT_EASING = 'ease-out';

/** A duration in milliseconds: a number as it is, `300ms` or `0.3s`, or a duration token followed to its value. */
export function msOf(value: Json | undefined, tokens: Tokens | null, otherwise = DEFAULT_MS): number {
  if (value === undefined || value === null) return otherwise;
  const to = typeof value === 'string' ? reference(value) : null;
  const said = to !== null ? (tokens ? resolved(tokens, to, 'light') : null) : value;
  if (typeof said === 'number') return said;
  if (isMapping(said) && typeof said.value === 'number') return said.unit === 's' ? said.value * 1000 : said.value;
  if (typeof said === 'string') {
    const match = /^(-?[0-9]+(?:\.[0-9]+)?)(ms|s)$/.exec(said);
    if (match) return Number(match[1]) * (match[2] === 's' ? 1000 : 1);
  }
  return otherwise;
}

/** An easing as CSS writes it: a word as it is, four numbers as a cubic Bézier, a `cubicBezier` token followed to its value. */
export function easingOf(value: Json | undefined, tokens: Tokens | null): string {
  if (value === undefined || value === null) return DEFAULT_EASING;
  const to = typeof value === 'string' ? reference(value) : null;
  const said = to !== null ? (tokens ? resolved(tokens, to, 'light') : null) : value;
  if (isCubicBezier(said)) return `cubic-bezier(${(said as number[]).join(', ')})`;
  return typeof said === 'string' && /^(linear|ease|ease-in|ease-out|ease-in-out)$/.test(said) ? said : DEFAULT_EASING;
}

const OPPOSITE: Record<Direction, Direction> = { left: 'right', right: 'left', up: 'down', down: 'up' };

/** The transition that goes back the way `came` came: what moved in moves out the other way, what pushed pushes back. */
export function reversed(came: Transition | null): Transition | null {
  if (!came) return null;
  const direction = OPPOSITE[came.direction ?? 'left'];
  const swapped: Partial<Record<TransitionType, TransitionType>> = { 'move-in': 'move-out', 'move-out': 'move-in', 'slide-in': 'slide-out', 'slide-out': 'slide-in' };
  const moving = ['move-in', 'move-out', 'push', 'slide-in', 'slide-out'].includes(came.type);
  return { ...came, type: swapped[came.type] ?? came.type, ...(moving ? { direction } : {}) };
}

/** Where a layer is put to come in from, or go out to, by the way a transition goes: a fraction of the screen across and down. */
const FROM: Record<Direction, [number, number]> = { left: [1, 0], right: [-1, 0], up: [0, 1], down: [0, -1] };
const at = ([x, y]: [number, number], by: number): string => `translate(${x * by * 100}%, ${y * by * 100}%)`;

/** What the layer of the screen that was and of the one that comes do as one gives way to the other: keyframes of each (none: it stands), and which is on top. */
export interface Layered {
  was: Keyframe[] | null;
  comes: Keyframe[] | null;
  wasOnTop: boolean;
}

/** What each layer does in a transition of `type` going `direction`; smart animate's layers, beside the nodes it tweens. */
export function layered(type: TransitionType, direction: Direction = 'left'): Layered {
  const from = FROM[direction];
  const still = at(from, 0);
  switch (type) {
    case 'instant':
      return { was: null, comes: null, wasOnTop: false };
    case 'dissolve':
      return { was: null, comes: [{ opacity: 0 }, { opacity: 1 }], wasOnTop: false };
    case 'move-in':
      return { was: null, comes: [{ transform: at(from, 1) }, { transform: still }], wasOnTop: false };
    case 'move-out':
      return { was: [{ transform: still }, { transform: at(from, -1) }], comes: null, wasOnTop: true };
    case 'push':
      return { was: [{ transform: still }, { transform: at(from, -1) }], comes: [{ transform: at(from, 1) }, { transform: still }], wasOnTop: false };
    case 'slide-in':
      return { was: [{ transform: still }, { transform: at(from, -0.3) }], comes: [{ transform: at(from, 1) }, { transform: still }], wasOnTop: false };
    case 'slide-out':
      return { was: [{ transform: still }, { transform: at(from, -1) }], comes: [{ transform: at(from, 0.3) }, { transform: still }], wasOnTop: true };
    case 'smart':
      // The screen that was fades as what is matched moves; what only the new one has fades in under it.
      return { was: [{ opacity: 1 }, { opacity: 0 }], comes: null, wasOnTop: true };
  }
}

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** What a node matched across two screens looked like on the one that was. */
export interface Looked {
  box: Box;
  opacity: string;
  background: string;
  color: string;
}

/**
 * Smart animate's frames for a node matched by its id: from where and how
 * large it was (less how far what holds it, matched too, moved: that moves
 * it already), and its opacity and colours, to where it is now.
 */
export function tweened(was: Looked, now: Looked, held: { was: Box; now: Box } | null): Keyframe[] {
  const dx = was.box.x - now.box.x - (held ? held.was.x - held.now.x : 0);
  const dy = was.box.y - now.box.y - (held ? held.was.y - held.now.y : 0);
  const sx = now.box.width > 0 ? was.box.width / now.box.width : 1;
  const sy = now.box.height > 0 ? was.box.height / now.box.height : 1;
  const round = (n: number) => Math.round(n * 1000) / 1000;
  return [
    { transform: `translate(${round(dx)}px, ${round(dy)}px) scale(${round(sx)}, ${round(sy)})`, transformOrigin: '0 0', opacity: was.opacity, backgroundColor: was.background, color: was.color },
    { transform: 'translate(0px, 0px) scale(1, 1)', transformOrigin: '0 0', opacity: now.opacity, backgroundColor: now.background, color: now.color },
  ];
}

/** The interactions of what was pressed, hovered or keyed, first from the element itself up to the screen's top: each with the key it is said of. */
export function chainOf(keys: string[], bound: ReadonlyMap<string, Bound>, on: Interaction['on'], key?: string): { bound: Bound; interaction: Interaction }[] {
  const out: { bound: Bound; interaction: Interaction }[] = [];
  for (const one of keys) {
    const found = bound.get(one);
    for (const interaction of found?.interactions ?? []) if (interaction.on === on && (key === undefined || interaction.key === key)) out.push({ bound: found!, interaction });
    if (out.length) return out;
  }
  return out;
}

/** A key as an interaction names it, from what the keyboard says (`' '` is `Space`). */
export const keyNamed = (key: string): string => (key === ' ' ? 'Space' : key);
