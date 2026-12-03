// A border said on one side, or all four in one value: the daemon's rules
// (`design::border`), case for case.
//
// A node says its border as CSS does: the whole box's `border-width`,
// `border-style` and `border-color`, each side's own (`border-bottom-width`
// and the rest), and, as CSS's shorthand, `border` or a side's
// `border-bottom` holding a width, a style and a colour in one value
// (`1px solid {color.border}`). The shorthand is what a person or an agent
// writes for a separator; the longhands are what the inspector edits, a
// field each. What a node says is drawn in the order of the properties'
// names, but that a side's own comes after the whole box's (`order`), so
// that `border-color` never undoes what `border-bottom` says.

import type { Tokens } from './designtokens.ts';
import type { Json, TokenType } from './designvalues.ts';
import { isColour, isDimension, reference } from './designvalues.ts';

/** The sides a border may be said on, as CSS names them. */
export const SIDES = ['top', 'right', 'bottom', 'left'] as const;
export type Side = (typeof SIDES)[number];
/** The corners a radius may be said on. */
export const CORNERS = ['top-left', 'top-right', 'bottom-right', 'bottom-left'] as const;
/** What a border's style may be. */
export const BORDER_STYLES = ['none', 'solid', 'dashed', 'dotted', 'double'];
/** The words CSS has for a border's width. */
const WIDTHS = ['thin', 'medium', 'thick'];

/** What a part of a shorthand is: its longhand's last word (`color`), and the word a sentence says (`colour`). */
export type Role = 'width' | 'style' | 'color';
export const ROLES: Role[] = ['width', 'style', 'color'];
export const roleWord = (role: Role): string => (role === 'color' ? 'colour' : role);

/** What a part of a shorthand is, where it is not a token: null where it is no width, style or colour. */
export function roleOfLiteral(part: string): Role | null {
  if (BORDER_STYLES.includes(part)) return 'style';
  if (WIDTHS.includes(part) || isDimension(part)) return 'width';
  // A colour's name (`red`, `currentColor`) is letters; any word that is no style or width is taken for one.
  if (isColour(part) || /^[A-Za-z]+$/.test(part)) return 'color';
  return null;
}

/** What a token of `type` stands for in a shorthand. */
export const roleOfToken = (type: TokenType): Role | null => (type === 'dimension' ? 'width' : type === 'color' ? 'color' : null);

/** A shorthand's parts: split where there is a space or a tab, but not inside brackets (`rgb(0 0 0 / 50%)` is one part). */
export function partsOf(text: string): string[] {
  const found: string[] = [];
  let depth = 0;
  let start: number | null = null;
  for (let at = 0; at < text.length; at += 1) {
    const letter = text[at]!;
    if ((letter === ' ' || letter === '\t') && depth === 0) {
      if (start !== null) found.push(text.slice(start, at));
      start = null;
      continue;
    }
    if (letter === '(') depth += 1;
    else if (letter === ')') depth = Math.max(0, depth - 1);
    if (start === null) start = at;
  }
  if (start !== null) found.push(text.slice(start));
  return found;
}

/** Whether `property` is a border said of one side or corner: drawn after the whole box's. */
const ofOneSide = (property: string): boolean => {
  if (!property.startsWith('border-')) return false;
  const rest = property.slice('border-'.length);
  return SIDES.some((side) => rest === side || rest.startsWith(`${side}-`));
};

/** What a property is put in order by as it is drawn: its name, but that a side's or a corner's border comes after the whole box's. */
export const order = (property: string): string => (ofOneSide(property) ? `border-~${property.slice('border-'.length)}` : property);

/** A style's properties in the order they are drawn, as the daemon draws them. */
export const drawnOrder = (properties: string[]): string[] =>
  properties
    .map((property) => [order(property), property] as const)
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([, property]) => property);

// ---- What the inspector reads and writes of one side -------------------------

/** The shorthand of `side` (null: every side): `border-bottom`, or `border`. */
export const shorthandOf = (side: Side | null): string => (side ? `border-${side}` : 'border');
/** The longhand of `role` on `side` (null: every side): `border-bottom-width`, or `border-width`. */
export const longhandOf = (side: Side | null, role: Role): string => (side ? `border-${side}-${role}` : `border-${role}`);

/** The parts of a shorthand as the inspector shows them: null where it does not read as one. */
export function shorthandParts(value: Json | undefined, tokens: Tokens | null): Partial<Record<Role, string>> | null {
  if (typeof value !== 'string') return null;
  const said: Partial<Record<Role, string>> = {};
  for (const part of partsOf(value)) {
    const to = reference(part);
    const type = to !== null ? tokens?.tokens.get(to)?.type : undefined;
    const role = to !== null ? (type ? roleOfToken(type) : null) : roleOfLiteral(part);
    if (role === null || said[role] !== undefined) return null;
    said[role] = part;
  }
  return said;
}

/** What `side` says of `role` itself: its longhand, else its shorthand's part. */
export function sideSays(style: Record<string, Json>, side: Side | null, role: Role, tokens: Tokens | null): Json | undefined {
  const own = style[longhandOf(side, role)];
  if (own !== undefined) return own;
  return shorthandParts(style[shorthandOf(side)], tokens)?.[role];
}

/** Whether `side` says anything of its border. */
export const sideSaysAny = (style: Record<string, Json>, side: Side | null): boolean =>
  style[shorthandOf(side)] !== undefined || ROLES.some((role) => style[longhandOf(side, role)] !== undefined);

/**
 * What is written as `role` of `side` is set to `value` (null: taken
 * away): its longhand; or, where the side says it in its shorthand, the
 * shorthand taken away and each of its parts said as its longhand, so that
 * each field is the side's own value from then on.
 */
export function sideWrites(style: Record<string, Json>, side: Side | null, role: Role, value: Json | null, tokens: Tokens | null): [string, Json | null][] {
  const short = shorthandOf(side);
  const parts = style[short] !== undefined ? shorthandParts(style[short], tokens) : null;
  if (!parts) return [[longhandOf(side, role), value]];
  const writes: [string, Json | null][] = [[short, null]];
  for (const one of ROLES) {
    const long = longhandOf(side, one);
    if (one === role) writes.push([long, value]);
    else if (style[long] === undefined && parts[one] !== undefined) writes.push([long, parts[one]!]);
  }
  return writes;
}
