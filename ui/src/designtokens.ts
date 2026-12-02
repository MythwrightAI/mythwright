// A project's design tokens (`design/tokens.json`) read and checked as the
// daemon does (`design::tokens`), sentence for sentence and case for case
// (`designcases.json`): groups of tokens, each a `$value` with its `$type`
// (its own or a group's), and its values in other modes in
// `$extensions.modes`. The library page checks what is typed with this
// before anything is drawn or sent, and the daemon checks it again as it
// is written.

import type { Json, TokenType } from './designvalues.ts';
import {
  isColour,
  isDimension,
  isCubicBezier,
  isDuration,
  isFontFamily,
  isFontWeight,
  isMapping,
  isName,
  isType,
  kindOf,
  listed,
  LONGEST_NAME,
  reference,
  shown,
  sortedKeys,
  TYPES,
  WEIGHTS as WEIGHT_NUMBERS,
} from './designvalues.ts';

export const MOST_TOKENS = 4000;
export const DEEPEST = 8;

export interface Token {
  /** Its names from the top, joined by `.`. */
  path: string;
  type: TokenType;
  value: Json;
  /** Its value in each other mode it says. */
  modes: Record<string, Json>;
  description?: string;
}

export interface Tokens {
  /** Every token by its path, in the order of their paths. */
  tokens: Map<string, Token>;
  groups: Set<string>;
}

/** Why `by`, which refers to `to`, refers to no token. */
function missingOf(groups: Set<string>, by: string, to: string): string {
  return groups.has(to) ? `${by} refers to \`${to}\`, which is a group, not a token.` : `${by} refers to \`${to}\`, which is no token.`;
}

/** Why `path`, referred to by `by`, is not a token of `tokens`: null where it is one. */
export const missing = (tokens: Tokens, by: string, path: string): string | null => (tokens.tokens.has(path) ? null : missingOf(tokens.groups, by, path));

class Refused extends Error {}
const refuse = (sentence: string): never => {
  throw new Refused(sentence);
};

const SAID_AT_TOP = ['$description', '$extensions', '$schema'];

interface Found {
  path: string;
  type: TokenType | null;
  value: Json;
  modes: Record<string, Json>;
  description?: string;
}

/** The tokens `text` holds, or why they cannot be read. */
export function readTokens(text: string): Tokens | { wrong: string } {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    return { wrong: `The tokens are not JSON: ${(error as Error).message}.` };
  }
  return checkedTokens(value);
}

/** The tokens `value` holds, every one checked, or the first reason it cannot be. */
export function checkedTokens(value: unknown): Tokens | { wrong: string } {
  try {
    return checking(value);
  } catch (error) {
    if (error instanceof Refused) return { wrong: error.message };
    throw error;
  }
}

function checking(value: unknown): Tokens {
  if (!isMapping(value)) refuse('The tokens are a mapping of groups and tokens, and this is not one.');
  const top = value as Record<string, Json>;
  const found: Found[] = [];
  const groups = new Set<string>();
  // The top is a group too: a type it says is every token's that says none.
  let type: TokenType | null = null;
  for (const key of sortedKeys(top)) {
    if (key === '$type') {
      const word = top[key];
      if (typeof word !== 'string' || !isType(word)) refuse(`The top of the tokens says \`$type\` \`${shown(word)}\`, which is no type here: a type is ${listed(TYPES, 'or')}.`);
      type = word as TokenType;
    } else if (key.startsWith('$')) {
      if (!SAID_AT_TOP.includes(key)) refuse(`The top of the tokens says \`${key}\`, which it may not: it may say \`$type\`, \`$description\` and \`$extensions\`.`);
    } else walk(top[key] as Json, key, type, 1, found, groups);
  }
  if (found.length > MOST_TOKENS) refuse(`There are more than ${MOST_TOKENS} tokens: keep a library to fewer.`);
  const css = new Map<string, string>();
  for (const token of found) {
    const name = token.path.replaceAll('.', '-');
    const was = css.get(name);
    if (was !== undefined) refuse(`\`${was}\` and \`${token.path}\` would be one name in CSS, \`--${name}\`: call one of them something else.`);
    css.set(name, token.path);
  }
  found.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
  const paths = new Set(found.map((token) => token.path));
  const refers = (token: Found): string[] => {
    const all: string[] = [];
    refs(token.value, all);
    for (const mode of sortedKeys(token.modes)) refs(token.modes[mode] as Json, all);
    return all;
  };
  for (const token of found) {
    for (const to of refers(token)) if (!paths.has(to)) refuse(missingOf(groups, `\`${token.path}\``, to));
  }
  const edges = new Map(found.map((token) => [token.path, refers(token)]));
  const cycle = firstCycle(edges);
  if (cycle) refuse(`\`${cycle[0]}\` comes back to itself: ${cycle.map((path) => `\`${path}\``).join(' → ')}. A token cannot stand for itself.`);
  const byPath = new Map(found.map((token) => [token.path, token]));
  const tokens: Tokens = { tokens: new Map(), groups };
  for (const token of found) {
    let at = token;
    while (at.type === null) {
      const to = typeof at.value === 'string' ? reference(at.value) : null;
      if (to === null) refuse(`\`${token.path}\` says no \`$type\`, and no group it is in says one: say what kind of value it is.`);
      at = byPath.get(to as string)!;
    }
    tokens.tokens.set(token.path, { path: token.path, type: at.type, value: token.value, modes: token.modes, ...(token.description !== undefined ? { description: token.description } : {}) });
  }
  for (const token of tokens.tokens.values()) {
    fits(tokens, `\`${token.path}\``, token.type, token.value);
    for (const mode of sortedKeys(token.modes)) fits(tokens, `\`${token.path}\` in \`${mode}\``, token.type, token.modes[mode] as Json);
  }
  return tokens;
}

function refs(value: Json, into: string[]): void {
  if (typeof value === 'string') {
    const to = reference(value);
    if (to !== null) into.push(to);
  } else if (Array.isArray(value)) value.forEach((one) => refs(one, into));
  else if (isMapping(value)) for (const key of sortedKeys(value)) refs(value[key] as Json, into);
}

function firstCycle(edges: Map<string, string[]>): string[] | null {
  const done = new Set<string>();
  const visit = (at: string, stack: string[]): string[] | null => {
    const from = stack.indexOf(at);
    if (from >= 0) return [...stack.slice(from), at];
    if (done.has(at)) return null;
    stack.push(at);
    for (const to of edges.get(at) ?? []) {
      const cycle = visit(to, stack);
      if (cycle) return cycle;
    }
    stack.pop();
    done.add(at);
    return null;
  };
  for (const start of [...edges.keys()].sort()) {
    const cycle = visit(start, []);
    if (cycle) return cycle;
  }
  return null;
}

function walk(value: Json, path: string, inherited: TokenType | null, depth: number, found: Found[], groups: Set<string>): void {
  const name = path.slice(path.lastIndexOf('.') + 1);
  if (!isName(name)) refuse(`\`${path}\` is no token's or group's name: a name is letters, digits, \`-\` and \`_\`, ${LONGEST_NAME} at most.`);
  if (!isMapping(value)) refuse(`\`${path}\` is ${kindOf(value)}, and a group holds groups and tokens, each a mapping.`);
  if (depth > DEEPEST) refuse(`\`${path}\` is more than ${DEEPEST} groups deep.`);
  const map = value as Record<string, Json>;
  const isToken = '$value' in map;
  let type = inherited;
  let modes: Record<string, Json> = {};
  let description: string | undefined;
  for (const key of sortedKeys(map)) {
    const said = map[key] as Json;
    if (key === '$type') {
      if (typeof said !== 'string') refuse(`\`${path}\` says a \`$type\` that is not a word.`);
      if (!isType(said as string)) refuse(`\`${path}\` says \`$type\` \`${said}\`, which is no type here: a type is ${listed(TYPES, 'or')}.`);
      type = said as TokenType;
    } else if (key === '$description') {
      if (typeof said !== 'string') refuse(`\`${path}\` says a \`$description\` that is not text.`);
      description = said as string;
    } else if (key === '$extensions') modes = modesOf(path, said);
    else if (key === '$value' || key === '$deprecated') continue;
    else if (key.startsWith('$'))
      refuse(`\`${path}\` says \`${key}\`, which no token or group says: a token says \`$value\`, and either may say \`$type\`, \`$description\` and \`$extensions\`.`);
    else if (isToken) refuse(`\`${path}\` is a token, with \`$value\`, and holds \`${key}\` too: a token holds no tokens.`);
    else walk(said, `${path}.${key}`, type, depth + 1, found, groups);
  }
  if (isToken) found.push({ path, type, value: map.$value as Json, modes, ...(description !== undefined ? { description } : {}) });
  else groups.add(path);
}

function modesOf(path: string, extensions: Json): Record<string, Json> {
  if (!isMapping(extensions)) refuse(`\`${path}\` says \`$extensions\` that is not a mapping.`);
  const modes = (extensions as Record<string, Json>).modes;
  if (modes === undefined) return {};
  if (!isMapping(modes)) refuse(`\`${path}\` says \`modes\` that is not a mapping of each mode to its value.`);
  const kept: Record<string, Json> = {};
  for (const mode of sortedKeys(modes as object)) {
    if (!/^[a-z0-9-]{1,32}$/.test(mode)) refuse(`\`${path}\` has a mode called \`${mode}\`: a mode is called by a word of small letters, digits and \`-\`.`);
    kept[mode] = (modes as Record<string, Json>)[mode] as Json;
  }
  return kept;
}

const WANTED: Record<TokenType, string> = {
  color: 'is a colour, and {} is not one: write `#rrggbb`, `#rrggbbaa`, or `rgb(…)`, `hsl(…)` or `oklch(…)`.',
  dimension: 'is a dimension, and {} is not one: write a number with `px`, `rem`, `em` or `%`, like `16px`.',
  fontFamily: 'is a font family, and {} is not one: write its name, or a list of names to fall back on.',
  fontWeight: 'is a font weight, and {} is not one: write a number from 1 to 1000, or `normal`, `bold` and the like.',
  number: 'is a number, and {} is not one.',
  duration: 'is a duration, and {} is not one: write a number with `ms` or `s`.',
  cubicBezier: 'is a cubic Bézier, and {} is not one: write its four numbers, `[x1, y1, x2, y2]`, each `x` from 0 to 1.',
  shadow: 'is a shadow, and a shadow is a mapping of `color`, `offsetX`, `offsetY`, `blur` and `spread`, or a list of them.',
  typography: 'is a typography, and a typography is a mapping of `fontFamily`, `fontSize`, `fontWeight`, `lineHeight` and `letterSpacing`.',
};

const refused = (what: string, type: TokenType, value: Json): string => `${what} ${WANTED[type].replace('{}', `\`${shown(value)}\``)}`;

type Fields = [string, TokenType, boolean][];
/** The fields of a shadow and of a typography: each its name, its type, and whether it must be said. */
export const SHADOW: Fields = [
  ['color', 'color', true],
  ['offsetX', 'dimension', true],
  ['offsetY', 'dimension', true],
  ['blur', 'dimension', true],
  ['spread', 'dimension', false],
];
export const TYPOGRAPHY: Fields = [
  ['fontFamily', 'fontFamily', true],
  ['fontSize', 'dimension', true],
  ['fontWeight', 'fontWeight', false],
  ['lineHeight', 'number', false],
  ['letterSpacing', 'dimension', false],
];

function fits(tokens: Tokens, what: string, type: TokenType, value: Json): void {
  const to = typeof value === 'string' ? reference(value) : null;
  if (to !== null) {
    const is = tokens.tokens.get(to)!.type;
    if (is !== type && !(type === 'number' && is === 'dimension' && what.endsWith('`lineHeight`')))
      refuse(`${what} refers to \`${to}\`, which is a \`${is}\`, where a \`${type}\` is wanted.`);
    return;
  }
  let fine: boolean;
  switch (type) {
    case 'color':
      fine = typeof value === 'string' && isColour(value);
      break;
    case 'dimension':
      fine = isDimension(value);
      break;
    case 'fontFamily':
      fine = isFontFamily(value);
      break;
    case 'fontWeight':
      fine = isFontWeight(value);
      break;
    case 'number':
      fine = typeof value === 'number';
      break;
    case 'duration':
      fine = isDuration(value);
      break;
    case 'cubicBezier':
      fine = isCubicBezier(value);
      break;
    case 'shadow':
      if (Array.isArray(value) && value.length > 0) {
        for (const one of value) composite(tokens, what, type, one, SHADOW);
        return;
      }
      if (isMapping(value)) return composite(tokens, what, type, value, SHADOW);
      fine = false;
      break;
    case 'typography':
      if (isMapping(value)) return composite(tokens, what, type, value, TYPOGRAPHY);
      fine = false;
      break;
  }
  if (!fine) refuse(refused(what, type, value));
}

function composite(tokens: Tokens, what: string, type: TokenType, value: Json, fields: Fields): void {
  if (!isMapping(value)) refuse(refused(what, type, value));
  const map = value as Record<string, Json>;
  for (const key of sortedKeys(map)) {
    if (!fields.some(([name]) => name === key) && !(type === 'shadow' && key === 'inset')) refuse(`${what} says \`${key}\`, which a ${type} does not say.`);
  }
  for (const [name, field, needed] of fields) {
    const said = map[name];
    if (said === undefined) {
      if (needed) refuse(`${what} is a ${type} without \`${name}\`.`);
      continue;
    }
    const inner = `${what}'s \`${name}\``;
    if (name === 'lineHeight' && isDimension(said)) continue;
    try {
      fits(tokens, inner, field, said);
    } catch (error) {
      if (error instanceof Refused && name === 'lineHeight' && !(typeof said === 'string' && reference(said) !== null))
        refuse(`${inner} is a line height, and \`${shown(said)}\` is not one: write a number, like \`1.5\`, or a dimension.`);
      throw error;
    }
  }
}

// ---- As CSS ------------------------------------------------------------------

/** A token's name in CSS: its path with `-` for `.`, after `prefix` (`--color-accent`). */
export const cssName = (path: string, prefix = '--'): string => `${prefix}${path.replaceAll('.', '-')}`;

/** What a typography token sets, each a property of CSS and the field of the token it comes from. */
export const TYPOGRAPHY_CSS: [string, string][] = [
  ['font-family', 'fontFamily'],
  ['font-size', 'fontSize'],
  ['font-weight', 'fontWeight'],
  ['line-height', 'lineHeight'],
  ['letter-spacing', 'letterSpacing'],
];

/** What a typography token's property is where it says none. */
const UNSAID: Record<string, string> = { 'font-family': 'inherit', 'font-size': 'inherit', 'font-weight': '400', 'line-height': 'normal', 'letter-spacing': 'normal' };

/** A literal or a reference as CSS writes it: a reference is the variable of the token it names. */
export function cssOf(type: TokenType, value: Json, prefix = '--'): string {
  const to = typeof value === 'string' ? reference(value) : null;
  if (to !== null) return `var(${cssName(to, prefix)})`;
  if (isMapping(value) && typeof value.value === 'number' && typeof value.unit === 'string') return `${value.value}${value.unit}`;
  switch (type) {
    case 'fontFamily':
      return (Array.isArray(value) ? value : [value]).map((name) => (/^[A-Za-z-]+$/.test(String(name)) ? String(name) : `"${String(name)}"`)).join(', ');
    case 'fontWeight':
      return typeof value === 'string' ? String(WEIGHT_NUMBERS[value] ?? 400) : String(value);
    case 'cubicBezier':
      return Array.isArray(value) ? `cubic-bezier(${value.join(', ')})` : String(value);
    case 'shadow': {
      const one = (shadow: Json): string => {
        const map = shadow as Record<string, Json>;
        const part = (field: string): string => (map[field] === undefined ? '0px' : cssOf(field === 'color' ? 'color' : 'dimension', map[field] as Json, prefix));
        return `${map.inset === true ? 'inset ' : ''}${part('offsetX')} ${part('offsetY')} ${part('blur')} ${part('spread')} ${part('color')}`;
      };
      return Array.isArray(value) ? value.map(one).join(', ') : one(value);
    }
    default:
      return String(value);
  }
}

/** Every variable a token is written as in `mode` (its own value where it says none there), name and value. */
function variables(token: Token, mode: string | null, prefix: string): [string, string][] {
  const value = mode !== null && mode in token.modes ? (token.modes[mode] as Json) : token.value;
  const name = cssName(token.path, prefix);
  if (token.type !== 'typography') return [[name, cssOf(token.type, value, prefix)]];
  const to = typeof value === 'string' ? reference(value) : null;
  return TYPOGRAPHY_CSS.map(([property, field]): [string, string] => {
    const own = `${name}-${property}`;
    if (to !== null) return [own, `var(${cssName(to, prefix)}-${property})`];
    const said = (value as Record<string, Json>)[field];
    if (said === undefined) return [own, UNSAID[property] ?? 'inherit'];
    const type = TYPOGRAPHY.find(([one]) => one === field)![1];
    // A line height may be a number or a dimension.
    const measured = field === 'lineHeight' && typeof said !== 'number' && !(typeof said === 'string' && reference(said));
    return [own, cssOf(measured ? 'dimension' : type, said, prefix)];
  });
}

/** Where the variables are put: under `:root` for a page of its own, or under any selector for a part of a page. */
export interface CssPlace {
  /** The selector of the first mode (`:root`). */
  light: string;
  /** The selector of the dark mode (`:root[data-theme="dark"]`), and where the system's dark is followed, the selector that does (`:root:not([data-theme="light"])`). */
  dark: string;
  system: string | null;
  prefix: string;
}

export const PAGE_PLACE: CssPlace = { light: ':root', dark: ':root[data-theme="dark"]', system: ':root:not([data-theme="light"])', prefix: '--' };

/**
 * The tokens as CSS: every token a custom property in its first mode, and
 * those that say another value in dark again under the dark selector, and
 * under the system's dark where the page says no theme. A reference is the
 * variable it names, so a token that stands for another follows it in
 * every mode.
 */
export function tokensCss(tokens: Tokens, place: CssPlace = PAGE_PLACE): string {
  const block = (selector: string, pairs: [string, string][]): string => (pairs.length ? `${selector} {\n${pairs.map(([name, value]) => `  ${name}: ${value};`).join('\n')}\n}\n` : '');
  const all = [...tokens.tokens.values()];
  const light = all.flatMap((token) => variables(token, 'light', place.prefix));
  const dark = all.filter((token) => 'dark' in token.modes).flatMap((token) => variables(token, 'dark', place.prefix));
  const system = place.system && dark.length ? `@media (prefers-color-scheme: dark) {\n${block(place.system, dark)}}\n` : '';
  return `${block(place.light, light)}${block(place.dark, dark)}${system}`;
}

/** Every mode the tokens say a value in beside the first, by name. */
export function modesIn(tokens: Tokens): string[] {
  return [...new Set([...tokens.tokens.values()].flatMap((token) => Object.keys(token.modes)))].sort();
}
