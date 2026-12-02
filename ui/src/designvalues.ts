// What a value of a design token may be, by its type, and what a token
// is referred to by: the daemon's rules (`design::values`), the same case
// for case, so that the library page refuses what the daemon would before
// anything is sent.

/** The types a token may be of, as the design-tokens form writes them. */
export const TYPES = ['color', 'dimension', 'fontFamily', 'fontWeight', 'number', 'duration', 'cubicBezier', 'shadow', 'typography'] as const;
export type TokenType = (typeof TYPES)[number];

export const isType = (word: string): word is TokenType => (TYPES as readonly string[]).includes(word);

/** The most letters a token's, a group's or a node's name has. */
export const LONGEST_NAME = 64;

/** Whether `name` can name a token, a group, a node or a prop: letters, digits, `-` and `_`. */
export const isName = (name: string): boolean => name.length > 0 && name.length <= LONGEST_NAME && /^[A-Za-z0-9_-]+$/.test(name);

/** Whether `path` is names joined by `.`. */
export const isPath = (path: string): boolean => path.length > 0 && path.split('.').every(isName);

/** What `text` refers to where it is one reference and nothing else (`{color.accent}` is `color.accent`). */
export function reference(text: string): string | null {
  if (!text.startsWith('{') || !text.endsWith('}') || text.length < 2) return null;
  const inner = text.slice(1, -1);
  return isPath(inner) ? inner : null;
}

/** A JSON value as JSON writes it. */
export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

export const isMapping = (value: unknown): value is Record<string, Json> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

/** A value as a sentence shows it: text as it is, anything else as JSON. */
export const shown = (value: unknown): string => (typeof value === 'string' ? value : JSON.stringify(value));

/** What a value is, in a word or two. */
export function kindOf(value: unknown): string {
  if (value === null || value === undefined) return 'nothing';
  if (typeof value === 'boolean') return 'true or false';
  if (typeof value === 'number') return 'a number';
  if (typeof value === 'string') return 'text';
  if (Array.isArray(value)) return 'a list';
  return 'a mapping';
}

/** The letters no literal value may hold, so that what is written in CSS stays one value of one declaration. */
export const FORBIDDEN = [';', '{', '}', '<', '>', '\\', '\n', '\r'];
const hasForbidden = (text: string): boolean => FORBIDDEN.some((letter) => text.includes(letter));

const COLOUR_FUNCTIONS = ['rgb', 'rgba', 'hsl', 'hsla', 'hwb', 'lab', 'lch', 'oklab', 'oklch'];

/** Whether `text` is a colour: hex, a colour function or `transparent`. */
export function isColour(text: string): boolean {
  if (text.startsWith('#')) return [3, 4, 6, 8].includes(text.length - 1) && /^[0-9a-fA-F]*$/.test(text.slice(1));
  if (text === 'transparent') return true;
  const open = text.indexOf('(');
  if (open < 0 || !text.endsWith(')')) return false;
  const inside = text.slice(open + 1, -1);
  return COLOUR_FUNCTIONS.includes(text.slice(0, open)) && inside.trim() !== '' && /^[A-Za-z0-9 .,%/+-]*$/.test(inside);
}

export const DIMENSION_UNITS = ['px', 'rem', 'em', '%', 'vw', 'vh', 'ch'];

const isNumber = (text: string): boolean => /^-?[0-9]+(\.[0-9]+)?$/.test(text);
const isMeasure = (text: string, units: string[]): boolean => units.some((unit) => text.endsWith(unit) && isNumber(text.slice(0, -unit.length)));

function measure(value: unknown, units: string[]): boolean {
  if (typeof value === 'string') return isMeasure(value, units);
  if (!isMapping(value)) return false;
  const unit = value.unit;
  return Object.keys(value).length === 2 && typeof value.value === 'number' && typeof unit === 'string' && units.includes(unit);
}

/** Whether `value` is a dimension: `16px`, `1.5rem`, `50%`, `0`, or `{ "value": 16, "unit": "px" }`. */
export const isDimension = (value: unknown): boolean => value === '0' || measure(value, DIMENSION_UNITS);

/** Whether `value` is a duration: `200ms`, `0.2s`, or the form's mapping. */
export const isDuration = (value: unknown): boolean => measure(value, ['ms', 's']);

/** Whether `value` is a cubic Bézier curve as the form writes one: `[x1, y1, x2, y2]`, the two `x` from 0 to 1 (time only goes forward). */
export const isCubicBezier = (value: unknown): boolean =>
  Array.isArray(value) && value.length === 4 && value.every((one) => typeof one === 'number' && Number.isFinite(one)) && (value[0] as number) >= 0 && (value[0] as number) <= 1 && (value[2] as number) >= 0 && (value[2] as number) <= 1;

const isFont = (text: string): boolean => text.trim() !== '' && !hasForbidden(text) && !text.includes('"');

/** Whether `value` is a font family: a name, or a list of names to fall back on. */
export function isFontFamily(value: unknown): boolean {
  if (typeof value === 'string') return isFont(value);
  return Array.isArray(value) && value.length > 0 && value.every((one) => typeof one === 'string' && isFont(one));
}

/** The names of a font weight the form allows, each with its number. */
export const WEIGHTS: Record<string, number> = {
  thin: 100,
  hairline: 100,
  'extra-light': 200,
  'ultra-light': 200,
  light: 300,
  normal: 400,
  regular: 400,
  book: 400,
  medium: 500,
  'semi-bold': 600,
  'demi-bold': 600,
  bold: 700,
  'extra-bold': 800,
  'ultra-bold': 800,
  black: 900,
  heavy: 900,
  'extra-black': 950,
  'ultra-black': 950,
};

/** Whether `value` is a font weight: a number from 1 to 1000, or a name of one. */
export function isFontWeight(value: unknown): boolean {
  if (typeof value === 'number') return value >= 1 && value <= 1000;
  return typeof value === 'string' && Object.hasOwn(WEIGHTS, value);
}

/** Every reference written in `text`, in order, where it is literal parts and references; null where it is not. */
export function referencesIn(text: string): string[] | null {
  const found: string[] = [];
  let rest = text;
  for (;;) {
    const open = rest.indexOf('{');
    if (open < 0) break;
    const close = rest.indexOf('}', open);
    if (close < 0) return null;
    const inner = rest.slice(open + 1, close);
    if (!isPath(inner) || hasForbidden(rest.slice(0, open))) return null;
    found.push(inner);
    rest = rest.slice(close + 1);
  }
  return hasForbidden(rest) ? null : found;
}

/** `words` in backticks, joined as a sentence does, the last by `last`. */
export function listed(words: readonly string[], last: string): string {
  const quoted = words.map((word) => `\`${word}\``);
  if (quoted.length <= 1) return quoted.join('');
  return `${quoted.slice(0, -1).join(', ')} ${last} ${quoted.at(-1)}`;
}

/** `map`'s keys in the order of their letters, as the daemon looks at them. */
export const sortedKeys = (map: object): string[] => Object.keys(map).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
