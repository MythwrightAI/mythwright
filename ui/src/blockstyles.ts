// A page's blocks styled from its design library (card 1221, spec 1246 q5
// and q10, the page builder's P5): a few keys at the top of a section, of
// columns and of cards, each a token of the library, each with an override
// at each of the library's widths, and no free pixels.
//
//   ```section
//   background: color.surface-raised    a colour
//   spacing: space.8                    the room above and below what it holds (and between columns or cards)
//   align: centre                       start, centre or end
//   width: width.reading                how wide what it holds is drawn: a width, or full
//   text: text.large                    a text size (a typography, or a dimension)
//   scheme: scheme.dark                 a colour scheme: a group of colours saying background and text
//   at.phone.spacing: space.5           any of them again at a width of the library (its breakpoints)
//   # Words
//   ```
//
//   columns: 2                          (columns and cards) how many to a row: 1 to 3, cards 1 to 6
//   at.phone.columns: 1
//
// What a key says is read here alike by the client and the daemon
// (`paged::topics::styled`), case for case (`blockstylecases.json`): first
// as it is written (a word where a word is wanted, a token's name where a
// token is), then against the library where there is one (the token is
// there, and of its kind; the width is one of its breakpoints). A key that
// does not read is kept as it is written and said in a sentence (by the
// Design panel, `mw page blocks`, and a site's publish), and drawn as if it
// were not there: the block is drawn, never its code.
//
// **Drawn** as custom properties of the block (`--laid-space: var(--space-8)`,
// `--laid-space-phone: …`), the keys it says listed in `data-keys`
// (`spacing phone:columns`), and one sheet made from the library's
// breakpoints (`laidSheet`) that says which of them holds at the width the
// page is read at (`--laid-space-now`), as a site's screens lay their nodes
// out from the widest down (`designbreakpoints.ts`); each place's own sheet
// (`layoutblocks.css`, a site's `topical.css`) reads those, each with what it
// draws where nothing is said.

import type { Breakpoint } from './designbreakpoints.ts';

/** The keys a block's style is said in, in the order the panel shows them. */
export const STYLE_KEYS = ['background', 'spacing', 'align', 'width', 'columns', 'text', 'scheme'] as const;
export type StyleName = (typeof STYLE_KEYS)[number];

/** The blocks that are styled: those that hold blocks. */
export type Styled = 'section' | 'columns' | 'cards';

/** The keys each block says: a section has no columns. */
export const KEYS_OF: Readonly<Record<Styled, readonly StyleName[]>> = {
  section: ['background', 'spacing', 'align', 'width', 'text', 'scheme'],
  columns: STYLE_KEYS,
  cards: STYLE_KEYS,
};

/** How a block's words are aligned. */
export const ALIGNS = ['start', 'centre', 'end'] as const;
/** The width that is no token: what the block is in, whole. */
export const FULL = 'full';
/** How many to a row each says at most. */
export const MOST_TO_A_ROW: Readonly<Record<'columns' | 'cards', number>> = { columns: 3, cards: 6 };
/** The colours a scheme says, the first two of which it must. */
export const SCHEME_COLOURS = ['background', 'text', 'muted', 'accent', 'on-accent', 'border', 'raised'] as const;

/** A key of a block as it is written, and what is wrong with it where something is. */
export interface StyleKey {
  key: string;
  value: string;
  wrong?: string;
}

/** A key as written, read: which it is, and the width it is said at (none: every width). */
export function keyOf(key: string): { name: StyleName; at: string | null } | null {
  if ((STYLE_KEYS as readonly string[]).includes(key)) return { name: key as StyleName, at: null };
  const found = /^at\.([A-Za-z0-9][A-Za-z0-9_-]*)\.([a-z]+)$/.exec(key);
  return found && (STYLE_KEYS as readonly string[]).includes(found[2]!) ? { name: found[2] as StyleName, at: found[1]! } : null;
}

/** Whether a line's key belongs to a block's head: one of the keys, or anything said at a width. */
export const isStyleKey = (key: string): boolean => (STYLE_KEYS as readonly string[]).includes(key) || key.startsWith('at.');

/** What each key wants, as a sentence says it, and an example of it. */
const WANTS: Readonly<Record<StyleName, [string, string]>> = {
  background: ['a colour of the design library', 'color.surface-raised'],
  spacing: ['a space of the design library', 'space.5'],
  align: ['start, centre or end', 'centre'],
  width: ['a width of the design library, or full', 'width.reading'],
  columns: ['how many to a row', '2'],
  text: ['a text size of the design library', 'text.large'],
  scheme: ['a colour scheme of the design library', 'scheme.dark'],
};

/** A token's name: letters, digits, `.`, `-` and `_`. */
const TOKEN = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;

/** What is wrong with a key of a block in `lang` as it is written, where something is; nothing where it reads. */
export function writtenWrong(lang: Styled, key: string, value: string): string | null {
  const said = keyOf(key);
  if (!said) return `${key} is no key: a block says ${STYLE_KEYS.slice(0, -1).join(', ')} and scheme, each at a width as at.phone.columns.`;
  const { name } = said;
  if (!KEYS_OF[lang].includes(name)) return `A section says no ${name}: columns and cards say how many to a row.`;
  const [wants, example] = WANTS[name];
  if (value === '') return `${key} says nothing: say ${wants}, as ${key}: ${example}.`;
  if (name === 'align') return (ALIGNS as readonly string[]).includes(value) ? null : `${value} is no alignment: say start, centre or end.`;
  if (name === 'columns') {
    const most = MOST_TO_A_ROW[lang === 'cards' ? 'cards' : 'columns'];
    return /^[1-9]$/.test(value) && Number(value) <= most ? null : `${value} is no number to a row: say 1 to ${most}.`;
  }
  if (name === 'width' && value === FULL) return null;
  return TOKEN.test(value) ? null : `${value} is no token: say ${wants}, as ${key}: ${example}.`;
}

/** What a block knows of its project's design library: each token's type by its path, and its widths, narrowest first. */
export interface StyleLibrary {
  kindOf(path: string): string | null;
  breakpoints: readonly string[];
}

/** `words` joined as a sentence does, the last by `last`. */
const listed = (words: readonly string[], last: string): string => (words.length < 2 ? (words[0] ?? '') : `${words.slice(0, -1).join(', ')} ${last} ${words.at(-1)}`);

/** What is wrong with a key that reads as written, held to the library; nothing where the library has what it names. */
export function libraryWrong(key: string, value: string, library: StyleLibrary): string | null {
  const said = keyOf(key);
  if (!said) return null;
  if (said.at !== null && !library.breakpoints.includes(said.at)) {
    return library.breakpoints.length
      ? `${said.at} is no width of the design library: its widths are ${listed(library.breakpoints, 'and')}.`
      : `${said.at} is no width of the design library: it has none, and a width is a token under breakpoint.`;
  }
  const kind = (wanted: readonly string[], called: string): string | null => {
    const is = library.kindOf(value);
    if (is === null) return `${value} is no ${called} of the design library.`;
    return wanted.includes(is) ? null : `${value} is a ${is} of the design library, not a ${called}.`;
  };
  switch (said.name) {
    case 'background':
      return kind(['color'], 'colour');
    case 'spacing':
      return kind(['dimension'], 'space');
    case 'width':
      return value === FULL ? null : kind(['dimension'], 'width');
    case 'text':
      return kind(['typography', 'dimension'], 'text size');
    case 'scheme':
      return library.kindOf(`${value}.background`) === 'color' && library.kindOf(`${value}.text`) === 'color'
        ? null
        : `${value} is no colour scheme of the design library: a scheme is a group of colours saying background and text, as scheme.dark.`;
    default:
      return null;
  }
}

/** A block's keys in `lang` read: each with what is wrong with it as written, else against `library` where there is one. */
export function keysRead(lang: Styled, pairs: readonly { key: string; value: string }[], library: StyleLibrary | null = null): StyleKey[] {
  return pairs.map(({ key, value }) => {
    const wrong = writtenWrong(lang, key, value) ?? (library ? libraryWrong(key, value, library) : null);
    return wrong === null ? { key, value } : { key, value, wrong };
  });
}

/** The keys a block's style is held in, each that a key sets: the custom properties `--laid-<prop>`. */
export const PROPS: Readonly<Record<StyleName, readonly string[]>> = {
  background: ['bg'],
  spacing: ['space'],
  align: ['align', 'place'],
  width: ['width'],
  columns: ['columns', 'least'],
  text: ['text-size', 'text-leading', 'text-weight', 'text-tracking'],
  scheme: SCHEME_COLOURS.map((colour) => `scheme-${colour === 'background' ? 'bg' : colour}`),
};

/** What a key's value sets each of its properties to, a token being the variable `variable` names it by where it is drawn. */
function valuesOf(name: StyleName, value: string, variable: (path: string) => string): string[] {
  const of = (path: string) => `var(${variable(path)})`;
  switch (name) {
    case 'align':
      return value === 'centre' ? ['center', 'center'] : [value, value === 'start' ? 'flex-start' : 'flex-end'];
    case 'columns':
      return [value, '0px'];
    case 'width':
      return [value === FULL ? 'none' : of(value)];
    case 'text': {
      const said = variable(value);
      return [`var(${said}-font-size, var(${said}))`, `var(${said}-line-height)`, `var(${said}-font-weight)`, `var(${said}-letter-spacing)`];
    }
    case 'scheme':
      return SCHEME_COLOURS.map((colour) => of(`${value}.${colour}`));
    default:
      return [of(value)];
  }
}

/** How a block wears its keys: the keys it says that read (`data-keys`), and the custom properties they set. */
export interface StyleMarks {
  keys: string;
  style: Record<string, string>;
}

/** The marks of a block's keys that read, a token drawn as the variable `variable` names (`--page-color-accent` in the factory, `--color-accent` on a site). */
export function styleMarks(keys: readonly StyleKey[], variable: (path: string) => string): StyleMarks {
  const said: string[] = [];
  const style: Record<string, string> = {};
  for (const one of keys) {
    const read = one.wrong === undefined ? keyOf(one.key) : null;
    if (!read) continue;
    said.push(read.at === null ? read.name : `${read.at}:${read.name}`);
    const values = valuesOf(read.name, one.value, variable);
    PROPS[read.name].forEach((prop, at) => (style[`--laid-${prop}${read.at === null ? '' : `-${read.at}`}`] = values[at]!));
  }
  return { keys: said.join(' '), style };
}

/** The widths the library that ships has, narrowest first: what a page of no library is laid out at. */
export const SHIPPED_BREAKPOINTS: readonly Breakpoint[] = [
  { name: 'phone', width: 390 },
  { name: 'tablet', width: 768 },
  { name: 'desktop', width: 1280 },
];

/** A rule of CSS on one line. */
const rule = (selector: string, pairs: readonly [string, string][]): string => `${selector} { ${pairs.map(([name, value]) => `${name}: ${value};`).join(' ')} }`;

/** Every property the keys set, in order. */
const ALL_PROPS = STYLE_KEYS.flatMap((name) => PROPS[name]);

/** What each property is at the breakpoint `from` of `widths` (narrowest first): what is said there, else at each wider, else everywhere. */
function nowAt(widths: readonly Breakpoint[], from: number): [string, string][] {
  return ALL_PROPS.map((prop) => {
    let value = `var(--laid-${prop})`;
    for (let at = widths.length - 1; at >= from; at -= 1) value = `var(--laid-${prop}-${widths[at]!.name}, ${value})`;
    return [`--laid-${prop}-now`, value];
  });
}

/**
 * The sheet that says which of a block's keys holds at the width it is read at, for the library's breakpoints
 * (`widths`, narrowest first), as a site's nodes are laid out (the widest's everywhere, a narrower's below the next
 * wider's width): what a block does not say is nothing (so that it is never the block's it is in), and each property's
 * `-now` is what holds. `previews` are places drawn as if at a width whatever the window's (the Design panel's Preview).
 * The daemon writes the same for a site (`paged::topics::styled::sheet`), held to it by `blockstylecases.json`.
 */
export function laidSheet(widths: readonly Breakpoint[], previews: readonly { selector: string; width: number }[] = []): string {
  const lines: string[] = [];
  for (const name of STYLE_KEYS) {
    for (const at of [null, ...widths.map((one) => one.name)]) {
      const said = at === null ? name : `${at}:${name}`;
      lines.push(rule(`.laid:not([data-keys~="${said}"])`, PROPS[name].map((prop) => [`--laid-${prop}${at === null ? '' : `-${at}`}`, 'initial'])));
    }
  }
  lines.push(rule('.laid', nowAt(widths, Math.max(0, widths.length - 1))));
  for (let at = widths.length - 2; at >= 0; at -= 1) lines.push(`@media (max-width: ${widths[at + 1]!.width - 1}.98px) { ${rule('.laid', nowAt(widths, at))} }`);
  for (const preview of previews) {
    // The widest that begins at or under its width, else the narrowest (`breakpoints::at_width`).
    let at = 0;
    widths.forEach((one, n) => (one.width <= preview.width ? (at = n) : undefined));
    lines.push(rule(`${preview.selector} .laid`, nowAt(widths, at)));
  }
  return `${lines.join('\n')}\n`;
}

/** A line `key: value` at a block's top, as its keys and its id are written. */
const KEYED = /^([A-Za-z][\w.-]*)[ \t]*:(?:[ \t]+(.*)|[ \t]*)$/;

/**
 * A block's text (what it holds, or its keys alone) saying `value` for `key`: the line that says it changed where one
 * does, else one put after the keys at its top; taken out where `value` is nothing. What the Design panel writes, the
 * rest of the text as it was.
 */
export function withKey(text: string, key: string, value: string | null): string {
  const lines = text === '' ? [] : text.split('\n');
  let end = 0;
  let at = -1;
  for (; end < lines.length; end += 1) {
    const said = KEYED.exec(lines[end]!.trim())?.[1];
    if (said === undefined || !(said === 'id' || isStyleKey(said))) break;
    if (said === key && at < 0) at = end;
  }
  if (at >= 0) {
    if (value === null) lines.splice(at, 1);
    else lines[at] = `${key}: ${value}`;
  } else if (value !== null) lines.splice(end, 0, `${key}: ${value}`);
  return lines.join('\n');
}
