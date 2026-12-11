// What the Design panel offers for each key of the chosen block's style
// (card 1221, the page builder's P5): the tokens of the page's project's
// library that the key takes, each called as people read it, and what is
// added to a library made before the text sizes and colour schemes shipped.
// Plain values with nothing of the page in them (`blockchoices.test.ts`).

import { FULL, MOST_TO_A_ROW, keyOf } from './blockstyles.ts';
import type { StyleKey, StyleLibrary, StyleName, Styled } from './blockstyles.ts';
import { breakpointsOf } from './designbreakpoints.ts';
import type { Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';
import SHIPPED from '../../crates/design/starter/tokens.json' with { type: 'json' };

/** What a key is called in the panel. */
export const KEY_LABELS: Readonly<Record<StyleName, string>> = {
  background: 'Background',
  spacing: 'Spacing',
  align: 'Align',
  width: 'Width',
  columns: 'Columns',
  text: 'Text',
  scheme: 'Scheme',
};

/** One choice: what is written, and what it is called. */
export interface Choice {
  value: string;
  label: string;
}

/** A name as people read it: `surface-raised` is Surface raised. */
const said = (name: string): string => {
  const words = name.replace(/[-_]+/g, ' ').trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
};

/** A token's value where it is a few words of its own (`64px`); nothing where it refers to another or is more. */
const shownValue = (value: Json): string | null => (typeof value === 'string' && !value.startsWith('{') ? value : typeof value === 'number' ? String(value) : null);

/** The library as a block's keys are held to it. */
export function styleLibrary(tokens: Tokens): StyleLibrary {
  return { kindOf: (path) => tokens.tokens.get(path)?.type ?? null, breakpoints: breakpointsOf(tokens).map((one) => one.name) };
}

/** The tokens of `type` under `group` (every one of the type where the group has none), each called by its name within it. */
function tokensOf(tokens: Tokens, type: string, group: string | null, leaving: string[] = []): Choice[] {
  const all = [...tokens.tokens.values()].filter((one) => one.type === type && !leaving.some((left) => one.path.startsWith(`${left}.`)));
  const under = group === null ? [] : all.filter((one) => one.path.startsWith(`${group}.`));
  return (under.length ? under : all).map((one) => {
    const name = under.length ? one.path.slice(group!.length + 1) : one.path;
    const value = type === 'dimension' ? shownValue(one.value) : null;
    return { value: one.path, label: value ? `${said(name)} · ${value}` : said(name) };
  });
}

/** The colour schemes of a library: each group directly under `scheme` saying a background and a text colour. */
function schemesOf(tokens: Tokens): Choice[] {
  const names = new Set<string>();
  for (const path of tokens.tokens.keys()) {
    const found = /^scheme\.([^.]+)\.background$/.exec(path);
    if (found && tokens.tokens.get(path)?.type === 'color' && tokens.tokens.get(`scheme.${found[1]}.text`)?.type === 'color') names.add(found[1]!);
  }
  return [...names].map((name) => ({ value: `scheme.${name}`, label: said(name) }));
}

/** What the panel offers for `name` on a block in `lang`, from the library (none where the page has no library). */
export function choicesFor(name: StyleName, lang: Styled, tokens: Tokens | null): Choice[] {
  switch (name) {
    case 'align':
      return [
        { value: 'start', label: 'Start' },
        { value: 'centre', label: 'Centre' },
        { value: 'end', label: 'End' },
      ];
    case 'columns':
      return Array.from({ length: MOST_TO_A_ROW[lang === 'cards' ? 'cards' : 'columns'] }, (_, at) => ({ value: String(at + 1), label: String(at + 1) }));
    default:
      break;
  }
  if (!tokens) return name === 'width' ? [{ value: FULL, label: 'Full' }] : [];
  switch (name) {
    case 'background':
      return tokensOf(tokens, 'color', 'color', ['scheme']);
    case 'spacing':
      return tokensOf(tokens, 'dimension', 'space');
    case 'width':
      return [...tokensOf(tokens, 'dimension', 'width'), { value: FULL, label: 'Full' }];
    case 'text':
      return tokensOf(tokens, 'typography', 'text');
    default:
      return schemesOf(tokens);
  }
}

/** The widths a key may be said at besides every width, widest first: each breakpoint but the widest, whose say is every width's. */
export function widthsOf(tokens: Tokens | null, shipped: readonly { name: string }[]): string[] {
  const widths = tokens ? breakpointsOf(tokens) : shipped;
  return widths
    .slice(0, -1)
    .map((one) => one.name)
    .reverse();
}

/** The key written for `name` at `at` (none: every width). */
export const keyAt = (name: StyleName, at: string | null): string => (at === null ? name : `at.${at}.${name}`);

/** What a block says for `name` at `at`, and what holds there where it says nothing (what a wider width says). */
export function saidAt(keys: readonly StyleKey[], name: StyleName, at: string | null, widths: readonly string[]): { own: StyleKey | null; held: string | null } {
  const own = keys.find((one) => one.key === keyAt(name, at)) ?? null;
  if (at === null) return { own, held: null };
  // What holds where it says nothing: each wider width's, the widest first said last.
  const wider = widths.slice(0, widths.indexOf(at)).reverse();
  let held: string | null = null;
  for (const width of [...wider, null]) {
    const one = keys.find((key) => key.key === keyAt(name, width) && key.wrong === undefined);
    if (one) {
      held = one.value;
      break;
    }
  }
  return { own, held };
}

/** The keys a block says that the panel shows no row for: those that are no key, or one its kind does not say. */
export function strayKeys(keys: readonly StyleKey[], names: readonly StyleName[]): StyleKey[] {
  return keys.filter((one) => {
    const read = keyOf(one.key);
    return !read || !names.includes(read.name);
  });
}

/** The groups of the library that ships that a library made before them has not: what Add them puts in. */
export const SCALES = ['text', 'scheme'] as const;

/**
 * A library's tokens as written (`raw`) with the text sizes and colour schemes that ship put in where it has no group of
 * that name: the file's text again, and what was added; nothing where it has both. They refer to the shipped library's
 * fonts and accent (`{font.size.md}`, `{color.accent}`); a library without those is refused as the file is written,
 * in the daemon's sentence.
 */
export function withShippedScales(raw: Record<string, Json>): { text: string; added: string[] } | null {
  const shipped = SHIPPED as unknown as Record<string, Json>;
  const next: Record<string, Json> = { ...raw };
  const added: string[] = [];
  for (const group of SCALES) {
    if (next[group] !== undefined) continue;
    next[group] = shipped[group]!;
    added.push(group);
  }
  return added.length ? { text: `${JSON.stringify(next, null, 2)}\n`, added } : null;
}
