// What the Library of a project's Design page shows of its tokens and does
// to them (card 811): the tokens in the groups they are written in, each
// called by its name within its group; a value said in a few words (a
// type style as "Sans · 16 / 1.5 · Regular"); and a token added, renamed
// or removed in what is written, nothing else of it changing. Plain
// functions, each held to its cases (`designedits.test.ts`); what draws
// them is `views/designtokens.tsx`.

import type { Token, Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';
import { isMapping, isName, reference, WEIGHTS } from './designvalues.ts';
import { resolved } from './designlib.ts';

/** What a group of tokens is headed, by the name it is written under: the usual names in words, any other as it is. */
const HEADINGS: Record<string, string> = {
  color: 'Colours',
  colour: 'Colours',
  colors: 'Colours',
  space: 'Spacing',
  spacing: 'Spacing',
  size: 'Sizes',
  width: 'Widths',
  radius: 'Radius',
  font: 'Fonts',
  type: 'Type styles',
  typography: 'Type styles',
  text: 'Text sizes',
  scheme: 'Colour schemes',
  shadow: 'Shadows',
  motion: 'Motion',
  breakpoint: 'Breakpoints',
  opacity: 'Opacity',
};

export interface Group {
  /** The name it is written under, at the top of the tokens. */
  name: string;
  heading: string;
  tokens: Token[];
}

/** The tokens in the groups at the top of what is written, in the order they are written; each group's tokens in the order of their paths. */
export function groupsOf(raw: Record<string, Json>, tokens: Tokens): Group[] {
  const all = [...tokens.tokens.values()];
  return Object.keys(raw)
    .filter((key) => !key.startsWith('$'))
    .map((name) => ({ name, heading: HEADINGS[name] ?? name.charAt(0).toUpperCase() + name.slice(1), tokens: all.filter((token) => token.path === name || token.path.startsWith(`${name}.`)) }))
    .filter((group) => group.tokens.length > 0);
}

/** A token's name within its group (`accent` of `color.accent`): its whole path where it is one name. */
export const shortName = (path: string): string => (path.includes('.') ? path.slice(path.indexOf('.') + 1) : path);

/** What a reference is called beside a value: its name within its group, or its whole path where it is of another group than `from`. */
export function referenceName(to: string, from: string): string {
  return to.split('.')[0] === from.split('.')[0] ? shortName(to) : to;
}

/** A weight in a word: the usual name of its number, or the number. */
function weightWord(value: Json | null): string {
  if (typeof value === 'string') return value.charAt(0).toUpperCase() + value.slice(1);
  const names: Record<number, string> = { 100: 'Thin', 200: 'Extra light', 300: 'Light', 400: 'Regular', 500: 'Medium', 600: 'Semi-bold', 700: 'Bold', 800: 'Extra bold', 900: 'Black' };
  return typeof value === 'number' ? (names[value] ?? String(value)) : '';
}

/** One field of a composite, followed to what it comes to in `mode`. */
function fieldIn(tokens: Tokens, value: Json | undefined, mode: string): Json | null {
  if (typeof value !== 'string') return value ?? null;
  const to = reference(value);
  return to === null ? value : resolved(tokens, to, mode);
}

/** A type style in a few words: its family's name, its size over its line height, its weight, and its letter spacing where it has one. */
export function typeSummary(tokens: Tokens, value: Json | undefined, mode: string): string {
  if (!isMapping(value)) return '';
  const family = value.fontFamily;
  const to = typeof family === 'string' ? reference(family) : null;
  const shown = fieldIn(tokens, family, mode);
  const named = to ? to.split('.').at(-1)! : Array.isArray(shown) ? String(shown[0] ?? '') : String(shown ?? '');
  const familyWord = named.charAt(0).toUpperCase() + named.slice(1);
  const size = String(fieldIn(tokens, value.fontSize, mode) ?? '').replace(/px$/, '');
  const line = fieldIn(tokens, value.lineHeight, mode);
  const weight = typeof value.fontWeight === 'string' && reference(value.fontWeight) ? weightWord(value.fontWeight.slice(1, -1).split('.').at(-1)!) : weightWord(fieldIn(tokens, value.fontWeight, mode));
  const spacing = fieldIn(tokens, value.letterSpacing, mode);
  return [familyWord, line === null ? size : `${size} / ${String(line).replace(/px$/, '')}`, weight, spacing === null ? '' : String(spacing)].filter(Boolean).join(' · ');
}

/** A shadow in a few words: its offsets, blur and spread, and its colour. */
export function shadowSummary(tokens: Tokens, value: Json | undefined, mode: string): string {
  const one = Array.isArray(value) ? value[0] : value;
  if (!isMapping(one)) return '';
  const lengths = ['offsetX', 'offsetY', 'blur', 'spread'].map((name) => String(fieldIn(tokens, one[name], mode) ?? '0').replace(/px$/, '')).join(' ');
  const more = Array.isArray(value) && value.length > 1 ? ` (+${value.length - 1})` : '';
  return `${lengths} · ${String(fieldIn(tokens, one.color, mode) ?? '')}${more}`;
}

/** The mapping a path names in what is written, made where `make` is said and it is not there. */
function mappingAt(raw: Record<string, Json>, names: string[]): Record<string, Json> | null {
  let at: Json | undefined = raw;
  for (const name of names) at = isMapping(at) ? at[name] : undefined;
  return isMapping(at) ? at : null;
}

/** Why `name` cannot be a new token's name in the group at `parent`: none where it can. */
export function badName(raw: Record<string, Json>, parent: string, name: string): string | null {
  if (!isName(name)) return `A token's name is letters, digits, \`-\` and \`_\`, and \`${name}\` is not one.`;
  const group = mappingAt(raw, parent.split('.'));
  if (group && Object.hasOwn(group, name)) return `There is already a \`${parent}.${name}\`: call it something else.`;
  return null;
}

/** A name for a new token in the group at `parent` that none of its has: `new`, `new-2`, … */
export function newName(raw: Record<string, Json>, parent: string): string {
  const group = mappingAt(raw, parent.split('.')) ?? {};
  for (let n = 1; ; n += 1) if (!Object.hasOwn(group, n === 1 ? 'new' : `new-${n}`)) return n === 1 ? 'new' : `new-${n}`;
}

/** What is written with a token `name` added to the group at `parent`, after its others, its value `value`. */
export function withToken(raw: Record<string, Json>, parent: string, name: string, value: Json): Record<string, Json> {
  const copy = structuredClone(raw);
  const group = mappingAt(copy, parent.split('.'));
  if (group) group[name] = { $value: value };
  return copy;
}

/** What is written with the token at `path` taken out, and nothing else. */
export function withoutToken(raw: Record<string, Json>, path: string): Record<string, Json> {
  const copy = structuredClone(raw);
  const names = path.split('.');
  const group = mappingAt(copy, names.slice(0, -1));
  if (group) delete group[names.at(-1)!];
  return copy;
}

/** Every string of `value` that is a reference to `from` made one to `to`, whatever is in it. */
function referring(value: Json, from: string, to: string): Json {
  if (typeof value === 'string') return value === `{${from}}` ? `{${to}}` : value;
  if (Array.isArray(value)) return value.map((one) => referring(one, from, to));
  if (isMapping(value)) return Object.fromEntries(Object.entries(value).map(([key, one]) => [key, referring(one, from, to)]));
  return value;
}

/**
 * What is written with the token at `path` called `name` instead, where it
 * stands among its group's, and every token that referred to it referring
 * to it by its new name.
 */
export function renamed(raw: Record<string, Json>, path: string, name: string): Record<string, Json> {
  const names = path.split('.');
  const parent = names.slice(0, -1);
  const to = [...parent, name].join('.');
  const copy = referring(structuredClone(raw), path, to) as Record<string, Json>;
  const group = mappingAt(copy, parent);
  if (!group || !Object.hasOwn(group, names.at(-1)!)) return copy;
  const entries = Object.entries(group).map(([key, one]): [string, Json] => [key === names.at(-1) ? name : key, one]);
  for (const key of Object.keys(group)) delete group[key];
  Object.assign(group, Object.fromEntries(entries));
  return copy;
}

/** The group a token is in: its path less its own name. */
export const parentOf = (path: string): string => path.split('.').slice(0, -1).join('.');

/** What a weight's names are offered as in its editor: the usual ones, each with its number. */
export const WEIGHT_CHOICES: [number, string][] = [100, 200, 300, 400, 500, 600, 700, 800, 900].map((n) => [n, weightWord(n)]);
export const isWeightName = (word: string): boolean => Object.hasOwn(WEIGHTS, word);

/** A length as its number and its unit (`16px` is 16 and `px`; `0` is 0 and none). */
export function lengthOf(value: Json | undefined): { number: string; unit: string } | null {
  if (typeof value === 'number') return { number: String(value), unit: '' };
  if (typeof value !== 'string') return null;
  const read = /^(-?[0-9]*\.?[0-9]+)(px|rem|em|%|ms|s)?$/.exec(value.trim());
  return read ? { number: read[1]!, unit: read[2] ?? '' } : null;
}
