// A tree of nodes, and a component drawn from one, read and checked as
// the daemon does (`design::tree`, `design::component`), sentence for
// sentence and case for case (`designcases.json`). A component now and a
// screen later are each one such tree: what the library page, the canvas
// and Play draw (`designrender.ts`), and what a person and an agent edit.

import { dataOf } from './designbound.ts';
import type { Role } from './designborder.ts';
import { BORDER_STYLES, CORNERS, partsOf, roleOfLiteral, roleOfToken, roleWord, SIDES } from './designborder.ts';
import { breakpointsOf } from './designbreakpoints.ts';
import { formPropsWrong, formPropWrong } from './designforms.ts';
import { interactionsWrong } from './designprototype.ts';
import type { Tokens } from './designtokens.ts';
import { missing } from './designtokens.ts';
import type { Json, TokenType } from './designvalues.ts';
import { FORBIDDEN, isMapping, isName, kindOf, listed, LONGEST_NAME, reference, referencesIn, shown, sortedKeys } from './designvalues.ts';

export const DEEPEST = 32;
export const MOST_NODES = 2000;

export const KINDS = ['frame', 'text', 'image', 'instance', 'slot', 'form', 'input', 'select', 'checkbox', 'submit'] as const;
export type NodeKind = (typeof KINDS)[number];

/** The props a node of each kind takes. */
export const PROPS: Record<NodeKind, string[]> = {
  frame: ['tag', 'href', 'label', 'placeholder', 'type'],
  text: ['text', 'tag', 'href'],
  image: ['src', 'alt'],
  instance: ['component', 'props', 'variant', 'overrides'],
  slot: ['name'],
  form: ['name', 'url', 'table', 'sent'],
  input: ['name', 'label', 'type', 'placeholder', 'required', 'minLength', 'maxLength', 'pattern'],
  select: ['name', 'label', 'options', 'placeholder', 'required'],
  checkbox: ['name', 'label', 'required'],
  submit: ['text'],
};

/** The kinds of node that hold others. */
export const HOLDS: NodeKind[] = ['frame', 'instance', 'slot', 'form'];
const FORMED: string[] = ['form', 'input', 'select', 'checkbox'];

/** The elements a node of each kind may be drawn as, the first where it says none. */
export const TAGS: Record<NodeKind, string[]> = {
  frame: ['div', 'section', 'header', 'footer', 'nav', 'main', 'aside', 'article', 'form', 'button', 'a', 'ul', 'ol', 'li', 'label', 'input', 'textarea'],
  text: ['span', 'p', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'label', 'strong', 'em', 'small', 'a', 'li', 'code'],
  image: [],
  instance: [],
  slot: [],
  form: [],
  input: [],
  select: [],
  checkbox: [],
  submit: [],
};

export const INPUT_TYPES = ['text', 'email', 'password', 'search', 'number', 'tel', 'url'];
/** What a form's input may be: an input's, or a box of several lines. */
export const FIELD_TYPES = [...INPUT_TYPES, 'textarea'];
export const SAID = ['id', 'kind', 'name', 'props', 'binds', 'style', 'at', 'when', 'if', 'slot', 'repeat', 'interactions', 'children'];

/** What a style property takes: tokens of these types (or literals), one of these words, literal CSS, one typography token, or a border as CSS's shorthand says one. */
export type Takes = { tokens: TokenType[] } | { words: string[] } | { free: true } | { typography: true } | { border: true };

const COLOUR: Takes = { tokens: ['color'] };
const SIZE: Takes = { tokens: ['dimension'] };
const ALIGNED: Takes = { words: ['start', 'end', 'center', 'stretch', 'baseline', 'flex-start', 'flex-end'] };
const FREE: Takes = { free: true };
const BORDER: Takes = { border: true };
const BORDER_STYLE: Takes = { words: BORDER_STYLES };

/** Every style property a node may set, and what each takes. */
export const PROPERTIES: Record<string, Takes> = {
  color: COLOUR,
  background: COLOUR,
  'border-color': COLOUR,
  'outline-color': COLOUR,
  ...Object.fromEntries(
    [
      'width', 'height', 'min-width', 'max-width', 'min-height', 'max-height',
      'padding', 'padding-top', 'padding-right', 'padding-bottom', 'padding-left', 'padding-inline', 'padding-block',
      'margin', 'margin-top', 'margin-right', 'margin-bottom', 'margin-left', 'margin-inline', 'margin-block',
      'gap', 'row-gap', 'column-gap', 'border-width', 'border-radius', 'outline-width', 'outline-offset',
      'font-size', 'letter-spacing', 'top', 'right', 'bottom', 'left',
      ...SIDES.map((side) => `border-${side}-width`),
      ...CORNERS.map((corner) => `border-${corner}-radius`),
    ].map((name) => [name, SIZE]),
  ),
  border: BORDER,
  ...Object.fromEntries(SIDES.map((side) => [`border-${side}`, BORDER])),
  ...Object.fromEntries(SIDES.map((side) => [`border-${side}-style`, BORDER_STYLE])),
  ...Object.fromEntries(SIDES.map((side) => [`border-${side}-color`, COLOUR])),
  'font-family': { tokens: ['fontFamily'] },
  'font-weight': { tokens: ['fontWeight'] },
  'box-shadow': { tokens: ['shadow'] },
  'line-height': { tokens: ['number', 'dimension'] },
  opacity: { tokens: ['number'] },
  'flex-grow': { tokens: ['number'] },
  'flex-shrink': { tokens: ['number'] },
  'z-index': { tokens: ['number'] },
  display: { words: ['block', 'inline', 'inline-block', 'flex', 'inline-flex', 'grid', 'inline-grid', 'none', 'contents'] },
  'flex-direction': { words: ['row', 'column', 'row-reverse', 'column-reverse'] },
  'flex-wrap': { words: ['nowrap', 'wrap', 'wrap-reverse'] },
  'align-items': ALIGNED,
  'align-self': ALIGNED,
  'justify-content': { words: ['start', 'end', 'center', 'space-between', 'space-around', 'space-evenly', 'flex-start', 'flex-end', 'stretch'] },
  'text-align': { words: ['left', 'right', 'center', 'justify', 'start', 'end'] },
  'border-style': BORDER_STYLE,
  position: { words: ['static', 'relative', 'absolute', 'sticky', 'fixed'] },
  overflow: { words: ['visible', 'hidden', 'auto', 'scroll', 'clip'] },
  cursor: { words: ['default', 'pointer', 'text', 'not-allowed', 'grab'] },
  'white-space': { words: ['normal', 'nowrap', 'pre', 'pre-wrap', 'pre-line'] },
  'text-decoration': { words: ['none', 'underline', 'line-through'] },
  'font-style': { words: ['normal', 'italic'] },
  'text-transform': { words: ['none', 'uppercase', 'lowercase', 'capitalize'] },
  'box-sizing': { words: ['border-box', 'content-box'] },
  'object-fit': { words: ['fill', 'contain', 'cover', 'none', 'scale-down'] },
  'grid-template-columns': FREE,
  'grid-template-rows': FREE,
  'grid-column': FREE,
  'grid-row': FREE,
  flex: FREE,
  'flex-basis': FREE,
  'aspect-ratio': FREE,
  transition: FREE,
  transform: FREE,
  typography: { typography: true },
};

export type Style = Record<string, string | number>;

export interface Node {
  id: string;
  kind: NodeKind;
  name?: string;
  props: Record<string, Json>;
  binds: Record<string, string>;
  style: Style;
  /** What is laid over its style at each breakpoint, by the breakpoint's name (`designbreakpoints.ts`), where it says any. */
  at?: Record<string, Style>;
  when: { if: Record<string, Json>; style: Style }[];
  if: Record<string, Json>;
  /** Which slot of the component it is given to, where it is a child of an instance and says. */
  slot?: string;
  /** What it does as a prototype is played, as it is written (`designprototype.ts`). */
  interactions?: Json[];
  /** The table it is drawn once for each record of, as it is written (`designbound.ts`). */
  repeat?: Record<string, Json>;
  children: Node[];
}

export type PropType = 'text' | 'flag' | 'choice' | 'number';
export const PROP_TYPES: PropType[] = ['text', 'flag', 'choice', 'number'];

export interface Prop {
  name: string;
  type: PropType;
  of: string[];
  default: Json;
  says?: string;
}

/** Whether `value` is something `prop` can be. */
export function fitsProp(prop: Prop, value: unknown): boolean {
  switch (prop.type) {
    case 'text':
      return typeof value === 'string';
    case 'flag':
      return typeof value === 'boolean';
    case 'number':
      return typeof value === 'number';
    case 'choice':
      return typeof value === 'string' && prop.of.includes(value);
  }
}

export interface Variant {
  name: string;
  props: Record<string, Json>;
}

export interface Component {
  name: string;
  title?: string;
  notes?: string;
  props: Prop[];
  variants: Variant[];
  root: Node;
}

/** Whether `name` can be a component's: small letters, digits and `-`, beginning with a letter. */
export const isComponentName = (name: string): boolean => name.length <= LONGEST_NAME && /^[a-z][a-z0-9-]*$/.test(name);

class Refused extends Error {}
const refuse = (sentence: string): never => {
  throw new Refused(sentence);
};
function caught<T>(work: () => T): T | { wrong: string } {
  try {
    return work();
  } catch (error) {
    if (error instanceof Refused) return { wrong: error.message };
    throw error;
  }
}

/** What a tree is checked against: its component's props (none for a screen) and the tokens, where known. */
export interface Against {
  props: Prop[];
  tokens: Tokens | null;
}

/** The tree `value` is, checked, or the first reason it is not one. */
export const checkedTree = (value: unknown, against: Against): Node | { wrong: string } =>
  caught(() => node(value, 'The top node', 1, null, against, { ids: new Set(), count: 0 }));

interface Seen {
  ids: Set<string>;
  count: number;
}

function node(value: unknown, called: string, depth: number, parent: NodeKind | null, against: Against, seen: Seen): Node {
  if (!isMapping(value)) refuse(`${called} is ${kindOf(value)}, and a node is a mapping with its \`id\` and \`kind\`.`);
  const map = value as Record<string, Json>;
  const id = map.id;
  if (typeof id !== 'string') refuse(`${called} has no \`id\`: every node is called by an id of letters, digits, \`-\` and \`_\`.`);
  if (!isName(id as string)) refuse(`\`${id}\` is no node's id: an id is letters, digits, \`-\` and \`_\`.`);
  const me = id as string;
  if (seen.ids.has(me)) refuse(`Two nodes are called \`${me}\`: an id is one node's.`);
  seen.ids.add(me);
  seen.count += 1;
  if (seen.count > MOST_NODES) refuse(`The tree has more than ${MOST_NODES} nodes.`);
  if (depth > DEEPEST) refuse(`\`${me}\` is more than ${DEEPEST} nodes deep.`);
  const said = map.kind === undefined ? '' : shown(map.kind);
  if (!(KINDS as readonly string[]).includes(said)) refuse(`\`${me}\` is of kind \`${said}\`, which is none here: a node is a ${listed(KINDS, 'or')}.`);
  const kind = said as NodeKind;
  const other = sortedKeys(map).find((key) => !SAID.includes(key));
  if (other !== undefined) refuse(`\`${me}\` says \`${other}\`, which a node does not say: it says ${listed(SAID, 'and')}.`);
  if (map.name !== undefined && typeof map.name !== 'string') refuse(`\`${me}\`'s \`name\` is text.`);
  const props = propsOf(me, kind, map.props, against);
  const binds = bindsOf(me, kind, map.binds, against);
  const style = styleOf(me, map.style, against);
  const at = atOf(me, map.at, against);
  const when: Node['when'] = [];
  if (map.when !== undefined) {
    if (!Array.isArray(map.when)) refuse(`\`${me}\`'s \`when\` is a list, each with \`if\` and \`style\`.`);
    for (const one of map.when as Json[]) {
      const fine = isMapping(one) && Object.keys(one).length === 2 && isMapping(one.if) && 'style' in one;
      if (!fine) refuse(`\`${me}\`'s \`when\` is a list, each with \`if\` and \`style\`.`);
      const pair = one as Record<string, Json>;
      when.push({ if: ifOf(me, pair.if, against), style: styleOf(me, pair.style, against) });
    }
  }
  const shownIf = ifOf(me, map.if, against);
  if (map.slot !== undefined && (typeof map.slot !== 'string' || !isName(map.slot))) refuse(`\`${me}\`'s \`slot\` is the name of a slot of the component it is given to.`);
  if (map.slot !== undefined && parent !== 'instance') refuse(`\`${me}\` says which slot it goes in, and is no child of an instance.`);
  if (map.repeat !== undefined) {
    const repeat = dataOf(`\`${me}\``, 'repeat', map.repeat, false);
    if ('wrong' in repeat) refuse(repeat.wrong);
  }
  const acts = interactionsWrong(me, map.interactions, against);
  if (acts !== null) refuse(acts);
  if (map.children !== undefined && !Array.isArray(map.children)) refuse(`\`${me}\`'s \`children\` is a list of nodes.`);
  const list = (map.children ?? []) as Json[];
  if (list.length > 0) {
    if (!HOLDS.includes(kind)) refuse(`\`${me}\` is a ${kind}, which holds no other nodes.`);
    const tag = props.tag;
    if (tag === 'input' || tag === 'textarea') refuse(`\`${me}\` is drawn as \`${tag}\`, which holds no other nodes.`);
  }
  const children = list.map((child, at) => node(child, `Node ${at + 1} of \`${me}\``, depth + 1, kind, against, seen));
  return {
    id: me,
    kind,
    ...(typeof map.name === 'string' ? { name: map.name } : {}),
    props,
    binds,
    style,
    ...(Object.keys(at).length ? { at } : {}),
    when,
    if: shownIf,
    ...(typeof map.slot === 'string' ? { slot: map.slot } : {}),
    ...(isMapping(map.repeat) ? { repeat: map.repeat } : {}),
    ...(Array.isArray(map.interactions) ? { interactions: map.interactions } : {}),
    children,
  };
}

const takesNo = (id: string, kind: NodeKind, key: string): string => `\`${id}\` is a ${kind}, which takes no \`${key}\`: a ${kind} takes ${listed(PROPS[kind], 'and')}.`;

function propsOf(id: string, kind: NodeKind, said: Json | undefined, against: Against): Record<string, Json> {
  if (said === undefined) return needed(id, kind, {});
  if (!isMapping(said)) refuse(`\`${id}\`'s \`props\` is a mapping.`);
  const props = said as Record<string, Json>;
  for (const key of sortedKeys(props)) {
    const value = props[key];
    if (!PROPS[kind].includes(key)) refuse(takesNo(id, kind, key));
    if (key === 'props') {
      if (!isMapping(value)) refuse(`\`${id}\`'s \`props\` is a mapping of the component's props to their values.`);
      continue;
    }
    if (key === 'overrides') {
      overridesChecked(id, value as Json, against);
      continue;
    }
    if (FORMED.includes(kind)) {
      const wrong = formPropWrong(id, kind, key, value as Json);
      if (wrong) refuse(wrong);
      if (wrong === null) continue;
    }
    if (typeof value !== 'string') refuse(`\`${id}\`'s \`${key}\` is text.`);
    const text = value as string;
    if (key === 'tag' && !TAGS[kind].includes(text)) refuse(`\`${id}\` is drawn as \`${text}\`, which a ${kind} is not: it is one of ${listed(TAGS[kind], 'or')}.`);
    if (key === 'type' && kind === 'input' && !FIELD_TYPES.includes(text)) refuse(`\`${id}\`'s \`type\` is \`${text}\`, which an input is not: it is one of ${listed(FIELD_TYPES, 'or')}.`);
    if (key === 'type' && kind !== 'input' && !INPUT_TYPES.includes(text)) refuse(`\`${id}\`'s \`type\` is \`${text}\`, which an input is not: it is one of ${listed(INPUT_TYPES, 'or')}.`);
    if (key === 'component' && !isComponentName(text))
      refuse(`\`${id}\` is an instance of \`${text}\`, which is no component's name: a name is small letters, digits and \`-\`.`);
  }
  return needed(id, kind, props);
}

function needed(id: string, kind: NodeKind, props: Record<string, Json>): Record<string, Json> {
  if (kind === 'instance' && !('component' in props)) refuse(`\`${id}\` is an instance of nothing: say which component in \`component\`.`);
  if (kind === 'slot' && !('name' in props)) refuse(`\`${id}\` is a slot with no \`name\`: say what is put in it.`);
  if (FORMED.includes(kind)) {
    const wrong = formPropsWrong(id, kind, props);
    if (wrong !== null) refuse(wrong);
  }
  return props;
}

/** What a node says at each breakpoint: the project's (where its tokens are known), each a style checked as its own is. */
function atOf(id: string, said: Json | undefined, against: Against): Record<string, Style> {
  if (said === undefined) return {};
  if (!isMapping(said)) refuse(`\`${id}\`'s \`at\` is a mapping of breakpoints to the style laid over its own there.`);
  const map = said as Record<string, Json>;
  const known = against.tokens ? breakpointsOf(against.tokens) : null;
  const kept: Record<string, Style> = {};
  for (const key of sortedKeys(map)) {
    if (known && known.length === 0)
      refuse(`\`${id}\` has a style at \`${key}\`, and the project has no breakpoints: name them as \`breakpoint\` tokens, like \`breakpoint.tablet\`.`);
    if (known && !known.some((one) => one.name === key))
      refuse(`\`${id}\` has a style at \`${key}\`, which is no breakpoint of the project: they are ${listed(known.map((one) => one.name), 'and')}.`);
    if (!known && !isName(key)) refuse(`\`${id}\` has a style at \`${key}\`, which is no breakpoint's name.`);
    kept[key] = styleOf(id, map[key], against);
  }
  return kept;
}

function bindsOf(id: string, kind: NodeKind, said: Json | undefined, against: Against): Record<string, string> {
  if (said === undefined) return {};
  if (!isMapping(said)) refuse(`\`${id}\`'s \`binds\` is a mapping of its props to the component's.`);
  const binds = said as Record<string, Json>;
  const kept: Record<string, string> = {};
  for (const key of sortedKeys(binds)) {
    if (!PROPS[kind].includes(key) || key === 'props') refuse(takesNo(id, kind, key));
    const to = binds[key];
    if (typeof to !== 'string' || !against.props.some((prop) => prop.name === to))
      refuse(
        against.props.length === 0
          ? `\`${id}\` shows \`${shown(to)}\` as its \`${key}\`, and there are no props here to show: \`binds\` are a component's.`
          : `\`${id}\` shows \`${shown(to)}\` as its \`${key}\`, which is none of the component's props.`,
      );
    kept[key] = to as string;
  }
  return kept;
}

function ifOf(id: string, said: Json | undefined, against: Against): Record<string, Json> {
  if (said === undefined) return {};
  if (!isMapping(said)) refuse(`\`${id}\`'s \`if\` is a mapping of the component's props to their values.`);
  const asked = said as Record<string, Json>;
  for (const key of sortedKeys(asked)) {
    const prop = against.props.find((one) => one.name === key);
    if (!prop)
      refuse(
        against.props.length === 0
          ? `\`${id}\` asks after \`${key}\`, and there are no props here to ask after: \`if\` and \`when\` are a component's.`
          : `\`${id}\` asks after \`${key}\`, which is none of the component's props.`,
      );
    if (!fitsProp(prop as Prop, asked[key])) refuse(`\`${id}\` asks whether \`${key}\` is \`${shown(asked[key])}\`, which it can never be.`);
  }
  return asked;
}

function styleOf(id: string, said: Json | undefined, against: Against): Style {
  if (said === undefined) return {};
  if (!isMapping(said)) refuse(`\`${id}\`'s \`style\` is a mapping of properties to values.`);
  const style = said as Record<string, Json>;
  for (const key of sortedKeys(style)) styled(id, key, style[key] as Json, against);
  return style as Style;
}

/** Why `value` is not something `property` may be set to on the node `id`: null where it is. */
export const styleWrong = (id: string, property: string, value: unknown, against: Against): string | null => {
  const came = caught(() => styled(id, property, value as Json, against));
  return came && typeof came === 'object' && 'wrong' in came ? came.wrong : null;
};

function styled(id: string, property: string, value: Json, against: Against): void {
  const takes = PROPERTIES[property];
  if (!Object.hasOwn(PROPERTIES, property) || !takes) return refuse(`\`${id}\` sets \`${property}\`, which is no style property here.`);
  const show = shown(value);
  if (typeof value !== 'string' && typeof value !== 'number')
    refuse(`\`${id}\` sets \`${property}\` to ${kindOf(value)}, which is no value: write text, a number, or a token like \`{color.accent}\`.`);
  const text = typeof value === 'string' ? value : '';
  const forbidden = (): string => `\`${id}\` sets \`${property}\` to \`${show}\`, which may not hold \`;\`, \`{\`, \`}\`, \`<\`, \`>\` or \`\\\` outside a token.`;
  if ('words' in takes) {
    if (!takes.words.includes(text)) refuse(`\`${id}\` sets \`${property}\` to \`${show}\`, which it cannot be: it is one of ${listed(takes.words, 'or')}.`);
  } else if ('free' in takes) {
    if (FORBIDDEN.some((letter) => text.includes(letter))) refuse(forbidden());
  } else if ('border' in takes) {
    bordered(id, property, value, against);
  } else if ('typography' in takes) {
    const to = reference(text);
    if (to === null) refuse(`\`${id}\` sets \`typography\` to \`${show}\`: it is one token of \`typography\`, like \`{type.body}\`.`);
    referred(id, property, to as string, ['typography'], against);
  } else {
    if (typeof value === 'number') {
      const measured = takes.tokens.some((type) => type === 'dimension' || type === 'number' || type === 'fontWeight');
      if (!measured) refuse(`\`${id}\` sets \`${property}\` to \`${show}\`, which a \`${takes.tokens[0]}\` is not.`);
      return;
    }
    const found = referencesIn(text);
    if (found === null) refuse(forbidden());
    for (const to of found as string[]) referred(id, property, to, takes.tokens, against);
  }
}

/** What an override of a node inside an instance may change, in the order a sentence says them. */
export const OVERRIDDEN = ['text', 'src', 'alt', 'href', 'style', 'props', 'variant', 'interactions'];
/** How many components deep a path or a drawing goes inside others. */
export const DEEPEST_INSTANCE = 8;

/** Whether `path` names a node inside an instance: ids joined by `/`. */
export const isPath = (path: string): boolean => {
  const parts = path.split('/');
  return parts.length <= DEEPEST_INSTANCE && parts.every(isName);
};

/** Whether an instance's `overrides` are what overrides are, as the daemon checks them (`design::instance`). */
function overridesChecked(id: string, said: Json, against: Against): void {
  if (!isMapping(said)) refuse(`\`${id}\`'s \`overrides\` is a mapping of the paths of its component's nodes to what is changed of each.`);
  const map = said as Record<string, Json>;
  for (const path of sortedKeys(map)) {
    if (!isPath(path)) refuse(`\`${id}\` overrides \`${path}\`, which is no path of a component's nodes: a path is their ids joined by \`/\`.`);
    const change = map[path];
    if (!isMapping(change)) refuse(`\`${id}\`'s override of \`${path}\` is a mapping of what is changed of that node.`);
    for (const key of sortedKeys(change as object)) {
      const value = (change as Record<string, Json>)[key] as Json;
      if (key === 'style') {
        if (!isMapping(value)) refuse(`\`${id}\`'s override of \`${path}\` sets \`style\`, which is a mapping of properties to values.`);
        for (const property of sortedKeys(value as object)) styled(`${id}/${path}`, property, (value as Record<string, Json>)[property] as Json, against);
      } else if (key === 'props') {
        if (!isMapping(value)) refuse(`\`${id}\`'s override of \`${path}\` sets \`props\`, which is a mapping of a component's props to their values.`);
      } else if (key === 'interactions') {
        const acts = interactionsWrong(`${id}/${path}`, value, against);
        if (acts !== null) refuse(acts);
      } else if (OVERRIDDEN.includes(key)) {
        if (typeof value !== 'string') refuse(`\`${id}\`'s override of \`${path}\` sets \`${key}\` to something that is not text.`);
      } else refuse(`\`${id}\`'s override of \`${path}\` says \`${key}\`, which an override does not: it says ${listed(OVERRIDDEN, 'and')}.`);
    }
  }
}

/** Whether `value` is a border as CSS's shorthand says one: a width, a style and a colour, each at most once and in any order, the style always (`designborder.ts`). */
function bordered(id: string, property: string, value: Json, against: Against): void {
  const show = shown(value);
  if (typeof value !== 'string') refuse(`\`${id}\` sets \`${property}\` to \`${show}\`, which is no border: a border is its width, style and colour, like \`1px solid {color.border}\`.`);
  const text = value as string;
  if (referencesIn(text) === null) refuse(`\`${id}\` sets \`${property}\` to \`${show}\`, which may not hold \`;\`, \`{\`, \`}\`, \`<\`, \`>\` or \`\\\` outside a token.`);
  const unread = (part: string): string => `\`${id}\` sets \`${property}\` to \`${show}\`: \`${part}\` is no width, style or colour of a border, which is written like \`1px solid {color.border}\`.`;
  const said: Role[] = [];
  for (const part of partsOf(text)) {
    let role: Role | null;
    if (part.includes('{')) {
      const to = reference(part);
      if (to === null) return refuse(unread(part));
      referred(id, property, to, ['dimension', 'color'], against);
      // With no tokens known, what a token stands for is not known either.
      const type = against.tokens?.tokens.get(to)?.type;
      role = type ? roleOfToken(type) : null;
    } else {
      role = roleOfLiteral(part);
      if (role === null) return refuse(unread(part));
    }
    if (role === null) continue;
    if (said.includes(role)) refuse(`\`${id}\` sets \`${property}\` to \`${show}\`, which says its ${roleWord(role)} twice: a border is one width, one style and one colour, like \`1px solid {color.border}\`.`);
    said.push(role);
  }
  if (!said.includes('style')) refuse(`\`${id}\` sets \`${property}\` to \`${show}\`, which says no style, and a border with none is not drawn: say \`solid\`, \`dashed\`, \`dotted\` or \`double\` in it, or \`none\`.`);
}

function referred(id: string, property: string, to: string, types: TokenType[], against: Against): void {
  if (!against.tokens) return;
  const by = `\`${id}\`'s \`${property}\``;
  const gone = missing(against.tokens, by, to);
  if (gone !== null) refuse(gone);
  const is = against.tokens.tokens.get(to)!.type;
  if (!types.includes(is)) refuse(`${by} refers to \`${to}\`, which is a \`${is}\`, where a ${listed(types, 'or')} is wanted.`);
}

// ---- A component -------------------------------------------------------------

export const COMPONENT_SAID = ['name', 'title', 'notes', 'props', 'variants', 'root'];

/** The component `text` holds, kept as `name`, or why it cannot be read. */
export function readComponent(name: string, text: string, tokens: Tokens | null): Component | { wrong: string } {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    return { wrong: `The component \`${name}\` is not JSON: ${(error as Error).message}.` };
  }
  return checkedComponent(name, value, tokens);
}

/** The component `value` is, kept under `name`, checked against `tokens` where they are known. */
export const checkedComponent = (name: string, value: unknown, tokens: Tokens | null): Component | { wrong: string } => caught(() => component(name, value, tokens));

function component(name: string, value: unknown, tokens: Tokens | null): Component {
  if (!isMapping(value)) refuse('A component is a mapping with its `name`, its `props` and its `root`, and this is not one.');
  const map = value as Record<string, Json>;
  const other = sortedKeys(map).find((key) => !COMPONENT_SAID.includes(key));
  if (other !== undefined) refuse(`The component says \`${other}\`, which a component does not: it says ${listed(COMPONENT_SAID, 'and')}.`);
  const called = map.name === undefined ? '' : shown(map.name);
  if (!isComponentName(called)) refuse(`\`${called}\` is no component's name: a name is small letters, digits and \`-\`, beginning with a letter.`);
  if (called !== name) refuse(`The component is called \`${called}\` and is kept as \`${name}\`: its name is its file's.`);
  for (const key of ['title', 'notes']) if (map[key] !== undefined && typeof map[key] !== 'string') refuse(`The component's \`${key}\` is text.`);
  const props = propsList(map.props);
  const variants = variantsOf(map.variants, props);
  if (map.root === undefined) refuse('The component has no `root`: the node it is drawn from.');
  const root = node(map.root, 'The top node', 1, null, { props, tokens }, { ids: new Set(), count: 0 });
  return {
    name: called,
    ...(typeof map.title === 'string' ? { title: map.title } : {}),
    ...(typeof map.notes === 'string' ? { notes: map.notes } : {}),
    props,
    variants,
    root,
  };
}

function propsList(said: Json | undefined): Prop[] {
  const wrong = 'The component\'s `props` is a list, each with its `name`, `type` and `default`.';
  if (said === undefined) return [];
  if (!Array.isArray(said)) refuse(wrong);
  const props: Prop[] = [];
  for (const one of said as Json[]) {
    if (!isMapping(one)) refuse(wrong);
    const map = one as Record<string, Json>;
    const name = map.name;
    if (typeof name !== 'string' || !isName(name)) refuse('A prop of the component has no `name` of letters, digits, `-` and `_`.');
    if (props.some((prop) => prop.name === name)) refuse(`Two props are called \`${name}\`.`);
    const other = sortedKeys(map).find((key) => !['name', 'type', 'default', 'of', 'says'].includes(key));
    if (other !== undefined) refuse(`The prop \`${name}\` says \`${other}\`, which a prop does not: it says \`name\`, \`type\`, \`default\`, \`of\` and \`says\`.`);
    const type = map.type === undefined ? '' : shown(map.type);
    if (!(PROP_TYPES as string[]).includes(type)) refuse(`The prop \`${name}\` is of type \`${type}\`, which is none here: a prop is ${listed(PROP_TYPES, 'or')}.`);
    let of: string[] = [];
    if (type === 'choice') {
      const said = map.of;
      if (!Array.isArray(said) || said.length === 0 || !said.every((word) => typeof word === 'string'))
        refuse(`The prop \`${name}\` is a choice with nothing to choose: say its choices in \`of\`.`);
      of = said as string[];
    } else if (map.of !== undefined) refuse(`The prop \`${name}\` is no choice, and says \`of\`.`);
    if (map.says !== undefined && typeof map.says !== 'string') refuse(`The prop \`${name}\`'s \`says\` is text.`);
    if (map.default === undefined) refuse(`The prop \`${name}\` has no \`default\`: say what it is where nothing says.`);
    const prop: Prop = { name: name as string, type: type as PropType, of, default: map.default as Json, ...(typeof map.says === 'string' ? { says: map.says } : {}) };
    if (!fitsProp(prop, prop.default)) refuse(`The prop \`${name}\`'s default, \`${shown(prop.default)}\`, is not what a ${type} can be.`);
    props.push(prop);
  }
  return props;
}

function variantsOf(said: Json | undefined, props: Prop[]): Variant[] {
  const wrong = 'The component\'s `variants` is a list, each with its `name` and `props`.';
  if (said === undefined) return [];
  if (!Array.isArray(said)) refuse(wrong);
  const variants: Variant[] = [];
  for (const one of said as Json[]) {
    const fine = isMapping(one) && Object.keys(one).every((key) => key === 'name' || key === 'props') && (one.props === undefined || isMapping(one.props));
    if (!fine) refuse(wrong);
    const map = one as Record<string, Json>;
    const name = typeof map.name === 'string' ? map.name.trim() : '';
    if (name === '') refuse('A variant of the component has no `name`.');
    if (variants.some((variant) => variant.name === name)) refuse(`Two variants are called \`${name}\`.`);
    const set = (map.props ?? {}) as Record<string, Json>;
    for (const key of sortedKeys(set)) {
      const prop = props.find((one) => one.name === key);
      if (!prop) refuse(`The variant \`${name}\` sets \`${key}\`, which is none of the component's props.`);
      if (!fitsProp(prop as Prop, set[key])) refuse(`The variant \`${name}\` sets \`${key}\` to \`${shown(set[key])}\`, which it can never be.`);
    }
    variants.push({ name, props: set });
  }
  return variants;
}

/** The props a variant is drawn with: each prop's default, with what the variant sets over it. */
export function variantProps(component: Component, variant: Variant | null): Record<string, Json> {
  const props: Record<string, Json> = Object.fromEntries(component.props.map((prop) => [prop.name, prop.default]));
  return { ...props, ...(variant?.props ?? {}) };
}

/**
 * Why `tokens`, to be written over `was`, would leave a component wrong
 * that was right: the first, by name, that checked against `was` and would
 * not against `tokens`, in the daemon's sentence (`design::leaves`). None
 * where every component is as right as it was.
 */
export function leaves(was: Tokens | null, tokens: Tokens, components: [string, unknown][]): string | null {
  for (const [name, value] of [...components].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) {
    if ('wrong' in checkedComponent(name, value, was)) continue;
    const after = checkedComponent(name, value, tokens);
    if ('wrong' in after) return `These tokens would leave the component \`${name}\` wrong: ${after.wrong} Change \`${name}\` first, or keep the token.`;
  }
  return null;
}
