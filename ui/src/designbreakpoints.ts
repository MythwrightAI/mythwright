// A project's breakpoints, as the daemon has them (`design::breakpoints`),
// case for case (`designsitecases.json`): the widths its screens are laid
// out again at, named as tokens under `breakpoint`, and a node's style at
// each. From the widest down, as Webflow and Framer: a node's own style is
// the widest's, and what it says `at` a narrower breakpoint is laid over
// that below the next wider one's width, the narrowest last.

import type { Tokens } from './designtokens.ts';
import type { Style } from './designtree.ts';
import type { Json } from './designvalues.ts';
import { isMapping, reference } from './designvalues.ts';

export const GROUP = 'breakpoint';

export interface Breakpoint {
  name: string;
  width: number;
}

function pixels(tokens: Tokens, value: Json, depth: number): number | null {
  if (depth > 8) return null;
  if (typeof value === 'string') {
    const to = reference(value);
    if (to !== null) {
      const token = tokens.tokens.get(to);
      return token ? pixels(tokens, token.value, depth + 1) : null;
    }
    if (!value.endsWith('px')) return null;
    const said = value.slice(0, -2).trim();
    const n = said === '' ? NaN : Number(said);
    return Number.isFinite(n) ? n : null;
  }
  if (isMapping(value) && value.unit === 'px' && typeof value.value === 'number') return value.value;
  return null;
}

/** The breakpoints `tokens` name, narrowest first (by name where two are as wide). */
export function breakpointsOf(tokens: Tokens | null): Breakpoint[] {
  if (!tokens) return [];
  const found: Breakpoint[] = [];
  for (const token of tokens.tokens.values()) {
    if (token.type !== 'dimension' || !token.path.startsWith(`${GROUP}.`)) continue;
    const name = token.path.slice(GROUP.length + 1);
    const width = pixels(tokens, token.value, 0);
    if (name.includes('.') || width === null || width < 0) continue;
    found.push({ name, width: Math.round(width) });
  }
  return found.sort((a, b) => a.width - b.width || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}

/** The breakpoint a frame `width` pixels wide is drawn at: the widest that begins at or under it, else the narrowest. */
export const breakpointAt = (list: Breakpoint[], width: number): Breakpoint | null => [...list].reverse().find((one) => one.width <= width) ?? list[0] ?? null;

/** The width below which what is said at `name` applies: the next wider breakpoint's; none for the widest. */
export function below(list: Breakpoint[], name: string): number | null {
  const at = list.findIndex((one) => one.name === name);
  return at < 0 ? null : (list[at + 1]?.width ?? null);
}

/** The media query what is said at `name` is drawn under, where there is one. */
export function queryOf(list: Breakpoint[], name: string): string | null {
  const width = below(list, name);
  return width === null ? null : `(max-width: ${Math.max(0, width - 1)}.98px)`;
}

/** The breakpoints a node says something at, widest first: the order they are laid over its style in. */
export const widestFirst = (list: Breakpoint[], at: Record<string, unknown>): Breakpoint[] => [...list].reverse().filter((one) => Object.hasOwn(at, one.name));

/** Whether a frame at `name` edits the style itself: the widest, or where there are no breakpoints. */
export const isBase = (list: Breakpoint[], name: string | null): boolean => name === null || list.length === 0 || list.at(-1)?.name === name;

/** A node's style at the breakpoint `name` (none: its own): what it says at each as wide or wider laid over it, the widest first. */
export function styleAt(style: Style, at: Record<string, Style>, list: Breakpoint[], name: string | null): Style {
  const width = name === null ? null : (list.find((one) => one.name === name)?.width ?? null);
  if (width === null) return { ...style };
  return widestFirst(list, at)
    .filter((one) => one.width >= width)
    .reduce<Style>((out, one) => ({ ...out, ...(isMapping(at[one.name]) ? at[one.name] : {}) }), { ...style });
}
