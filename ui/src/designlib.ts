// A project's design library as the Design page works on it: whether a
// project has one, what its files are, and a token changed as the page's
// fields change it. Plain functions, each held to its cases
// (`designlib.test.ts`); what reads, draws and saves is
// `views/design.tsx`.

import type { Token, Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';
import { isMapping, reference } from './designvalues.ts';

/** Where a project's tokens are, and its components. */
export const TOKENS = 'design/tokens.json';
export const COMPONENTS = 'design/components/';

/** The components of a project's tree, by name, in the order of their names: each `design/components/<name>.json`. */
export function componentsIn(entries: readonly { path: string; dir?: boolean }[]): string[] {
  return entries
    .filter((entry) => !entry.dir && entry.path.startsWith(COMPONENTS) && entry.path.endsWith('.json') && !entry.path.slice(COMPONENTS.length).includes('/'))
    .map((entry) => entry.path.slice(COMPONENTS.length, -'.json'.length))
    .sort();
}

/**
 * The tokens as written, with the token at `path` given `value` in `mode`
 * (its own `$value` where the mode is `light`; `$extensions.modes.<mode>`
 * otherwise, taken away where `value` is null). Nothing else of what is
 * written changes, so that what is saved is the file as it was but that.
 */
export function withValue(raw: Record<string, Json>, path: string, mode: string, value: Json | null): Record<string, Json> {
  const copy = structuredClone(raw);
  let at: Json | undefined = copy;
  for (const name of path.split('.')) at = isMapping(at) ? at[name] : undefined;
  if (!isMapping(at)) return copy;
  const token = at;
  if (mode === 'light') {
    if (value !== null) token.$value = value;
    return copy;
  }
  const extensions = isMapping(token.$extensions) ? token.$extensions : {};
  const modes = isMapping(extensions.modes) ? extensions.modes : {};
  if (value === null) delete modes[mode];
  else modes[mode] = value;
  if (Object.keys(modes).length) extensions.modes = modes;
  else delete extensions.modes;
  if (Object.keys(extensions).length) token.$extensions = extensions;
  else delete token.$extensions;
  return copy;
}

/** A token's value as its field shows it: text as it is, a number as it is written, anything else as JSON. */
export function fieldOf(value: Json | undefined): string {
  if (value === undefined || value === null) return '';
  return typeof value === 'string' ? value : JSON.stringify(value);
}

/** What a field says, as the value it is for a token of `type`: a number where the type takes one, JSON where it is a list or a mapping, text otherwise. */
export function valueOf(text: string, type: Token['type']): Json {
  const trimmed = text.trim();
  if ((type === 'number' || type === 'fontWeight') && /^-?[0-9]+(\.[0-9]+)?$/.test(trimmed)) return Number(trimmed);
  if ((trimmed.startsWith('[') || trimmed.startsWith('{')) && reference(trimmed) === null) {
    try {
      return JSON.parse(trimmed) as Json;
    } catch {
      return text;
    }
  }
  return text;
}

/** A token's value in `mode`, following what it refers to until a value is reached: what a swatch is drawn with. */
export function resolved(tokens: Tokens, path: string, mode: string): Json | null {
  const seen = new Set<string>();
  let at = tokens.tokens.get(path);
  while (at && !seen.has(at.path)) {
    seen.add(at.path);
    const value = mode in at.modes ? (at.modes[mode] as Json) : at.value;
    const to = typeof value === 'string' ? reference(value) : null;
    if (to === null) return value;
    at = tokens.tokens.get(to);
  }
  return null;
}

/** What the Tokens panel shows a token under. */
export type Section = 'Colours' | 'Type' | 'Spacing and radii' | 'Shadows' | 'Breakpoints' | 'Motion' | 'Other';
export const SECTIONS: Section[] = ['Colours', 'Type', 'Spacing and radii', 'Shadows', 'Breakpoints', 'Motion', 'Other'];

/** The section a token is shown in, by its type and the group it is in. */
export function sectionOf(token: Token): Section {
  const top = token.path.split('.')[0] ?? '';
  if (token.type === 'color') return 'Colours';
  if (token.type === 'typography' || token.type === 'fontFamily' || token.type === 'fontWeight' || /^(font|type|text)/.test(top)) return 'Type';
  if (token.type === 'shadow') return 'Shadows';
  if (token.type === 'dimension' && /^(breakpoint|screen)/.test(top)) return 'Breakpoints';
  if (token.type === 'dimension') return 'Spacing and radii';
  // How long a prototype's transitions take and how they ease.
  if (token.type === 'duration' || token.type === 'cubicBezier') return 'Motion';
  return 'Other';
}

/** Whether a dimension is drawn as a corner rather than as a length. */
export const isRadius = (token: Token): boolean => /radius|round|corner/.test(token.path);

/** Where a project's screens are, and where they are laid out. */
export const SCREENS = 'design/screens/';
export const CANVAS = 'design/canvas.json';

/** The screens of a project's tree, by name: each `design/screens/<name>.json`. */
export const screensIn = (entries: readonly { path: string; dir?: boolean }[]): string[] =>
  entries
    .filter((entry) => !entry.dir && entry.path.startsWith(SCREENS) && entry.path.endsWith('.json') && !entry.path.slice(SCREENS.length).includes('/'))
    .map((entry) => entry.path.slice(SCREENS.length, -'.json'.length))
    .sort();

/** A name for a new thing that none of `taken` has: `<stem>-1`, `<stem>-2`, … */
export function unused(stem: string, taken: readonly string[]): string {
  for (let n = 1; ; n += 1) if (!taken.includes(`${stem}-${n}`)) return `${stem}-${n}`;
}

/** A screen begun from nothing at `device`: a page on the project's surface with a heading, naming only tokens it has. */
export function newScreen(name: string, title: string, device: string, tokens: Tokens | null): Record<string, Json> {
  const has = (path: string) => tokens?.tokens.has(path) ?? false;
  const style: Record<string, Json> = { display: 'flex', 'flex-direction': 'column', gap: has('space.4') ? '{space.4}' : '16px', 'min-height': '100%', padding: has('space.5') ? '{space.5}' : '24px' };
  if (has('color.surface')) style.background = '{color.surface}';
  if (has('color.text')) style.color = '{color.text}';
  const heading: Record<string, Json> = { id: 'heading', kind: 'text', name: 'Heading', props: { tag: 'h1', text: title } };
  if (tokens?.tokens.get('type.heading')?.type === 'typography') heading.style = { typography: '{type.heading}' };
  return { name, title, device, root: { id: 'root', kind: 'frame', name: 'Screen', props: { tag: 'main' }, style, children: [heading] } };
}
