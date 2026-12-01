// A design as a prototype (D5, `docs/working/design.md`, *Prototypes*):
// what a node does as it is tapped, hovered, pressed, waited on or keyed
// (its `interactions`), how one screen gives way to another (a
// `transition`), each checked as the daemon checks it
// (`design::prototype`), sentence for sentence and case for case
// (`designcases.json`): the form with the tree (`interactionsWrong`), and
// what an interaction names (a screen, a node, a variant) against the
// project (`reachesWrong`). The edits the Prototype tab makes of them are
// `designinteract.ts`; Play is `designplay.ts`.

import type { Tokens } from './designtokens.ts';
import { missing } from './designtokens.ts';
import type { Against } from './designtree.ts';
import type { Json, TokenType } from './designvalues.ts';
import { isColour, isCubicBezier, isDuration, isMapping, isName, listed, reference, shown, sortedKeys } from './designvalues.ts';
import { routeWrong } from './designsite.ts';

export const TRIGGERS = ['tap', 'hover', 'press', 'after', 'key'] as const;
export const ACTIONS = ['navigate', 'overlay', 'close', 'back', 'scroll', 'swap', 'link'] as const;
export const SAID = ['on', 'delay', 'key', 'do', 'to', 'route', 'variant', 'url', 'position', 'backdrop', 'closeOutside', 'transition'];
export const TRANSITIONS = ['instant', 'dissolve', 'move-in', 'move-out', 'push', 'slide-in', 'slide-out', 'smart'] as const;
export const MOVING = ['move-in', 'move-out', 'push', 'slide-in', 'slide-out'];
export const DIRECTIONS = ['left', 'right', 'up', 'down'] as const;
export const TRANSITION_SAID = ['type', 'direction', 'duration', 'easing'];
export const EASINGS = ['linear', 'ease', 'ease-in', 'ease-out', 'ease-in-out'];
export const POSITIONS = ['centre', 'anchored'] as const;
export const KEYS = ['Escape', 'Enter', 'Tab', 'Space', 'Backspace', 'Delete', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown'];
export const LONGEST = 60_000;

export type Trigger = (typeof TRIGGERS)[number];
export type Action = (typeof ACTIONS)[number];
export type TransitionType = (typeof TRANSITIONS)[number];
export type Direction = (typeof DIRECTIONS)[number];

/** A transition as it is written. */
export interface Transition {
  type: TransitionType;
  direction?: Direction;
  duration?: Json;
  easing?: Json;
}

/** An interaction as it is written. */
export interface Interaction {
  on: Trigger;
  delay?: Json;
  key?: string;
  do: Action;
  to?: string;
  /** Where `navigate` goes as a page of the site: its route, drawn as the screen that page draws (`designsite.ts`). */
  route?: string;
  variant?: string;
  url?: string;
  position?: 'centre' | 'anchored';
  backdrop?: string;
  closeOutside?: boolean;
  transition?: Transition;
}

/** What an interaction that does `action` may say beside `on` and `do`. */
export function takes(action: string): string[] {
  switch (action) {
    case 'navigate':
      return ['to', 'route', 'transition'];
    case 'overlay':
      return ['to', 'position', 'backdrop', 'closeOutside', 'transition'];
    case 'close':
    case 'back':
      return ['transition'];
    case 'scroll':
      return ['to'];
    case 'swap':
      return ['variant'];
    case 'link':
      return ['url'];
  }
  return [];
}

/** Whether `text` is a key an interaction may be on. */
export const isKey = (text: string): boolean => ([...text].length === 1 && !/[\s\p{Cc}]/u.test(text)) || KEYS.includes(text);

/** Whether `text` is an address a link may open. */
export const isLink = (text: string): boolean =>
  ['https://', 'http://', 'mailto:'].some((start) => text.length > start.length && text.startsWith(start)) && !/[\s\p{Cc}<>"\\]/u.test(text);

class Wrong extends Error {}
const refuse = (sentence: string): never => {
  throw new Wrong(sentence);
};
function caught(work: () => void): string | null {
  try {
    work();
    return null;
  } catch (error) {
    if (error instanceof Wrong) return error.message;
    throw error;
  }
}

function token(by: string, to: string, type: TokenType, tokens: Tokens | null): void {
  if (!tokens) return;
  const gone = missing(tokens, by, to);
  if (gone !== null) refuse(gone);
  const is = tokens.tokens.get(to)!.type;
  if (is !== type) refuse(`${by} refers to \`${to}\`, which is a \`${is}\`, where a \`${type}\` is wanted.`);
}

function timed(by: string, value: Json, tokens: Tokens | null): void {
  const to = typeof value === 'string' ? reference(value) : null;
  if (to !== null) return token(by, to, 'duration', tokens);
  const fine = typeof value === 'number' ? value >= 0 && value <= LONGEST : isDuration(value);
  if (!fine) refuse(`${by} is \`${shown(value)}\`, which is no duration: write milliseconds, a duration like \`300ms\`, or a duration token.`);
}

function transition(who: string, value: Json, tokens: Tokens | null): void {
  if (!isMapping(value)) refuse(`${who}'s \`transition\` is a mapping of its \`type\`, \`direction\`, \`duration\` and \`easing\`.`);
  const map = value as Record<string, Json>;
  const other = sortedKeys(map).find((key) => !TRANSITION_SAID.includes(key));
  if (other !== undefined) refuse(`${who}'s transition says \`${other}\`, which a transition does not: it says ${listed(TRANSITION_SAID, 'and')}.`);
  const type = map.type === undefined ? '' : shown(map.type);
  if (!(TRANSITIONS as readonly string[]).includes(type)) refuse(`${who}'s transition is \`${type}\`, which is none here: it is ${listed(TRANSITIONS, 'or')}.`);
  if (map.direction !== undefined) {
    if (!MOVING.includes(type)) refuse(`${who}'s transition is \`${type}\`, which goes no way, and says \`direction\`.`);
    const way = shown(map.direction);
    if (!(DIRECTIONS as readonly string[]).includes(way)) refuse(`${who}'s transition goes \`${way}\`, which is no way: it goes ${listed(DIRECTIONS, 'or')}.`);
  }
  if (map.duration !== undefined) timed(`${who}'s \`duration\``, map.duration, tokens);
  if (map.easing !== undefined) {
    const by = `${who}'s \`easing\``;
    const easing = map.easing;
    const to = typeof easing === 'string' ? reference(easing) : null;
    if (to !== null) return token(by, to, 'cubicBezier', tokens);
    const fine = (typeof easing === 'string' && EASINGS.includes(easing)) || isCubicBezier(easing);
    if (!fine) refuse(`${by} is \`${shown(easing)}\`, which is no easing: write ${listed(EASINGS, 'or')}, the four numbers of a cubic Bézier, or a \`cubicBezier\` token.`);
  }
}

function interaction(who: string, map: Record<string, Json>, tokens: Tokens | null): void {
  const keys = sortedKeys(map);
  const other = keys.find((key) => !SAID.includes(key));
  if (other !== undefined) refuse(`${who} says \`${other}\`, which an interaction does not: it says ${listed(SAID, 'and')}.`);
  const on = map.on === undefined ? '' : shown(map.on);
  if (!(TRIGGERS as readonly string[]).includes(on)) refuse(`${who} is on \`${on}\`, which is none here: it is on ${listed(TRIGGERS, 'or')}.`);
  for (const [key, trigger] of [['delay', 'after'], ['key', 'key']] as const) if (key in map && on !== trigger) refuse(`${who} says \`${key}\`, which an interaction on \`${on}\` does not.`);
  if (on === 'after') {
    if (map.delay === undefined) refuse(`${who} is after a delay, and says no \`delay\`: say it in milliseconds, or as a duration.`);
    timed(`${who}'s \`delay\``, map.delay as Json, tokens);
  }
  if (on === 'key') {
    if (map.key === undefined) refuse(`${who} is on a key, and says no \`key\`: say which, like \`Escape\` or \`a\`.`);
    if (!(typeof map.key === 'string' && isKey(map.key))) refuse(`${who} is on the key \`${shown(map.key)}\`, which is none: a key is one letter, figure or sign, or ${listed(KEYS, 'or')}.`);
  }
  const action = map.do === undefined ? '' : shown(map.do);
  if (!(ACTIONS as readonly string[]).includes(action)) refuse(`${who} does \`${action}\`, which is nothing here: it does ${listed(ACTIONS, 'or')}.`);
  const own = takes(action);
  const extra = keys.find((key) => !['on', 'do', 'delay', 'key'].includes(key) && !own.includes(key));
  if (extra !== undefined) refuse(`${who} says \`${extra}\`, which an interaction that does \`${action}\` does not.`);
  if (action === 'navigate' && map.route !== undefined) {
    if (map.to !== undefined) refuse(`${who} goes to \`${shown(map.to)}\` and to the route \`${shown(map.route)}\`: say one, the screen in \`to\` or the page's route in \`route\`.`);
    if (!(typeof map.route === 'string' && routeWrong(map.route) === null && !map.route.includes(':')))
      refuse(`${who}'s \`route\` is \`${shown(map.route)}\`, which is no page's route: write one with no param, like \`/pricing\`.`);
  } else if (own.includes('to')) {
    if (map.to === undefined) refuse(`${who} does \`${action}\` to nothing: say where in \`to\`.`);
    if (!(typeof map.to === 'string' && isName(map.to))) refuse(`${who}'s \`to\` is \`${shown(map.to)}\`, which names nothing: it is a screen's name, or a node's id.`);
  }
  if (action === 'swap' && !(typeof map.variant === 'string' && map.variant.trim() !== '')) refuse(`${who} swaps to no variant: say which in \`variant\`.`);
  if (action === 'link') {
    if (map.url === undefined) refuse(`${who} opens no link: say its address in \`url\`.`);
    if (!(typeof map.url === 'string' && isLink(map.url))) refuse(`${who} opens \`${shown(map.url)}\`, which is no link: write an address beginning \`https://\`, \`http://\` or \`mailto:\`.`);
  }
  if (map.position !== undefined && !(POSITIONS as readonly string[]).includes(shown(map.position)))
    refuse(`${who} puts its overlay \`${shown(map.position)}\`, which is nowhere: it is ${listed(POSITIONS, 'or')}.`);
  if (map.backdrop !== undefined) {
    const by = `${who}'s \`backdrop\``;
    const text = map.backdrop;
    const to = typeof text === 'string' ? reference(text) : null;
    if (to !== null) token(by, to, 'color', tokens);
    else if (!(typeof text === 'string' && (text === 'none' || isColour(text)))) refuse(`${by} is \`${shown(text)}\`, which is no colour: write a colour, a colour token, or \`none\`.`);
  }
  if (map.closeOutside !== undefined && typeof map.closeOutside !== 'boolean') refuse(`${who}'s \`closeOutside\` is true or false.`);
  if (map.transition !== undefined) transition(who, map.transition, tokens);
}

/** Why the `interactions` a node (or an override of one inside an instance, as `id`) says are not what interactions are: none where they are. */
export const interactionsWrong = (id: string, said: Json | undefined, against: Against): string | null =>
  caught(() => {
    if (said === undefined) return;
    if (!Array.isArray(said)) refuse(`\`${id}\`'s \`interactions\` is a list, each with \`on\` and \`do\`.`);
    (said as Json[]).forEach((one, at) => {
      if (!isMapping(one)) refuse(`\`${id}\`'s \`interactions\` is a list, each with \`on\` and \`do\`.`);
      interaction(`\`${id}\`'s interaction ${at + 1}`, one as Record<string, Json>, against.tokens);
    });
  });

// ---- What an interaction names --------------------------------------------------------

type Raw = Record<string, Json>;
const childrenOf = (node: unknown): Raw[] => (isMapping(node) && Array.isArray(node.children) ? (node.children.filter(isMapping) as Raw[]) : []);

/** What the interactions of a file are checked against, where known: its screens, and its components by name. */
export interface Reach {
  screens: string[] | null;
  components: ReadonlyMap<string, unknown> | null;
}

const variantsOf = (component: unknown): string[] =>
  isMapping(component) && Array.isArray(component.variants) ? component.variants.flatMap((one) => (isMapping(one) && typeof one.name === 'string' ? [one.name] : [])) : [];

function idsIn(node: unknown, into: Set<string>): Set<string> {
  if (isMapping(node) && typeof node.id === 'string') into.add(node.id);
  for (const child of childrenOf(node)) idsIn(child, into);
  return into;
}

/** The component the node at `path` inside an instance of `component` is a node of, where every component on the way is known. */
function holder(component: string, path: string, reach: Reach): [string, unknown] | null {
  const all = reach.components;
  if (!all) return null;
  let name = component;
  let held = all.get(name);
  if (held === undefined) return null;
  for (const part of path.split('/').slice(0, -1)) {
    const stack: unknown[] = isMapping(held) && held.root !== undefined ? [held.root] : [];
    let found: Raw | null = null;
    while (stack.length) {
      const node = stack.pop();
      if (isMapping(node) && node.id === part) {
        found = node;
        break;
      }
      stack.push(...childrenOf(node));
    }
    const next = found && isMapping(found.props) && typeof found.props.component === 'string' ? found.props.component : null;
    if (next === null || !all.has(next)) return null;
    name = next;
    held = all.get(name);
  }
  return [name, held];
}

/**
 * Why what the interactions of the file `name` name is not there: a screen
 * gone to or opened that the project has not, a node scrolled to that the
 * tree has not, a variant swapped to that its component has not. `component`
 * is the component's file where the tree is one's. None where all is there.
 */
export const reachesWrong = (name: string, root: unknown, component: unknown | null, reach: Reach): string | null =>
  caught(() => {
    const ids = idsIn(root, new Set());
    const what = component === null ? `the screen \`${name}\`` : `the component \`${name}\``;
    const stack: unknown[] = [root];
    while (stack.length) {
      const node = stack.pop();
      if (!isMapping(node)) continue;
      const id = typeof node.id === 'string' ? node.id : '';
      const props = isMapping(node.props) ? node.props : {};
      const of = typeof props.component === 'string' ? props.component : null;
      const instance = node.kind === 'instance';
      const swaps: [string, unknown] | null =
        component !== null ? [name, component] : instance && of !== null ? [of, reach.components?.get(of)] : null;
      named(id, node.interactions, swaps, ids, what, reach);
      if (instance && of !== null && isMapping(props.overrides)) {
        for (const path of sortedKeys(props.overrides)) {
          const held = holder(of, path, reach) ?? [of, undefined];
          const change = props.overrides[path];
          named(`${id}/${path}`, isMapping(change) ? change.interactions : undefined, held, ids, what, reach);
        }
      }
      stack.push(...childrenOf(node).reverse());
    }
  });

function named(id: string, said: Json | undefined, swaps: [string, unknown] | null, ids: Set<string>, what: string, reach: Reach): void {
  (Array.isArray(said) ? said : []).forEach((one, at) => {
    if (!isMapping(one)) return;
    const who = `\`${id}\`'s interaction ${at + 1}`;
    const to = typeof one.to === 'string' ? one.to : '';
    const gone = reach.screens !== null && !reach.screens.includes(to);
    switch (one.do) {
      case 'navigate':
        // A route is the site's, which is checked as it is published.
        if (gone && one.route === undefined) refuse(`${who} goes to \`${to}\`, which is no screen of the project.`);
        break;
      case 'overlay':
        if (gone) refuse(`${who} opens \`${to}\` as an overlay, and \`${to}\` is no screen of the project.`);
        break;
      case 'scroll':
        if (!ids.has(to)) refuse(`${who} scrolls to \`${to}\`, which is no node of ${what}.`);
        break;
      case 'swap': {
        const variant = typeof one.variant === 'string' ? one.variant : '';
        if (swaps === null) refuse(`${who} swaps a variant, and \`${id}\` is no instance: put it on an instance, or on a node of its component.`);
        else if (swaps[1] !== undefined && !variantsOf(swaps[1]).includes(variant)) refuse(`${who} swaps to \`${variant}\`, which is no variant of \`${swaps[0]}\`.`);
        break;
      }
    }
  });
}
