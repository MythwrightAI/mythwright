// Every action of the client is a command: an id (`format.bold`), a name
// and the context it applies in. Keys are bound to commands per context, as
// an editor's `keymap.json` binds them, in layers: the client's own, then a
// package's, then the person's own, kept with their account
// (`people::keymap`, `keymapkept.ts`). This is the pure part, with its cases
// (`commands.test.ts`): what keys are, what a press is, which binding a
// press comes to here, the layers, clashes, the palette's filter, and a
// keymap checked as the daemon checks it (`keymapcases.json`). What each
// command does is `commandlist.ts`; who hears a press is `keyed.ts`.

/**
 * Where a command applies and keys are bound, from the widest to the narrowest: anywhere; a page (the workbench,
 * whatever is in it) or the side panel; a board, a table or a design canvas showing in the pane that has the keyboard (a
 * canvas: where the keyboard is on it and nothing is being typed); a prototype being played, in its player; a card that has
 * it; a message of a channel or a thread that has it (`messagekeys.ts`); a box being written in; words chosen in one; a line of a tree in the side panel that has the keyboard; the
 * drawer, where the keyboard is in it. Then Vim mode's, where it is on (`vimkeys.ts`): outside a box
 * written in (`vim`), and in one, in each of its modes. A graph (`graph`) is where the keyboard is on a workspace's graph, or on a chart's plot. The same words, in the same order, as the daemon keeps.
 */
export const CONTEXTS = ['anywhere', 'page', 'side', 'board', 'table', 'card', 'message', 'editor', 'selection', 'canvas', 'player', 'visual', 'graph', 'tree', 'drawer', 'vim', 'vim_normal', 'vim_visual', 'vim_insert'] as const;
export type Context = (typeof CONTEXTS)[number];

/** Each context as a person reads it. */
export const CONTEXT_NAMES: Record<Context, string> = {
  anywhere: 'Anywhere',
  page: 'On a page',
  side: 'In the side panel',
  board: 'On a board',
  table: 'In a table',
  card: 'On a card',
  message: 'On a message',
  editor: 'Writing',
  selection: 'Words chosen',
  canvas: 'On a design canvas',
  player: 'Playing a prototype',
  visual: 'Playing a visual or a simulation',
  graph: 'On a graph or a chart',
  tree: 'On a line of a tree in the side panel',
  drawer: 'In the drawer',
  vim: 'Vim, outside a box',
  vim_normal: 'Vim: Normal',
  vim_visual: 'Vim: Visual',
  vim_insert: 'Vim: Insert',
};

/** Vim mode's contexts: heard only while it is on, and before the box's own keys and Vim's. */
export const VIM_CONTEXTS: ReadonlySet<Context> = new Set(['vim', 'vim_normal', 'vim_visual', 'vim_insert']);
/** Where keys that write are bound to be heard in a box being written in. */
const TYPED_IN: ReadonlySet<Context> = new Set(['editor', 'selection', 'vim_normal', 'vim_visual', 'vim_insert']);

/** How narrow each context is: of two bindings of the same keys, the narrower is heard. */
// Vim's keys outside a box are the page's (j and k move it): a tree, a board and a table, narrower, answer the same letters as theirs.
const DEPTH: Record<Context, number> = { anywhere: 0, page: 1, side: 1, vim: 1, board: 2, table: 2, canvas: 2, player: 3, visual: 3, graph: 3, tree: 2, drawer: 2, card: 3, message: 3, editor: 4, selection: 5, vim_normal: 6, vim_visual: 6, vim_insert: 6 };

/** What may be held with a key, in the order a press is written with them. `mod` is Ctrl, or ⌘ on a Mac. */
export const MODIFIERS = ['mod', 'ctrl', 'alt', 'shift', 'meta'] as const;
/** The keys named by a word, beside a key that is one letter, figure or sign. */
export const NAMED = ['escape', 'enter', 'tab', 'space', 'backspace', 'delete', 'insert', 'home', 'end', 'pageup', 'pagedown', 'up', 'down', 'left', 'right', 'plus'];
/** How many presses keys may be, one after another, and how many keys a keymap may bind. */
export const PRESSES = 4;
export const MOST = 1000;

/** A command as it is listed: what runs it is the client's (`commandlist.ts`). */
export interface CommandSpec {
  id: string;
  name: string;
  context: Context;
  /** Where keys given it are bound, where that is not its context: Bold applies to words chosen, and its keys are heard in any box. */
  bindIn?: Context;
}

/** Whose a binding is: the client's, a package's, or the person's own, each heard before the one before it. */
export type Layer = 'client' | 'package' | 'own';
const LAYERS: Layer[] = ['client', 'package', 'own'];

export interface Binding {
  /** As they are kept: `ctrl+shift+p`, `g g`. */
  keys: string;
  /** The command's id; `null` unbinds the keys in this context, whatever a layer before bound to them. */
  command: string | null;
  context: Context;
  layer: Layer;
  /**
   * The keys are answered by what has the keyboard itself (a box's Ctrl and B, a card's Enter): the binding says so,
   * and nothing runs the command for them. With `orRun`, what does not answer them has the command run.
   */
  native?: boolean;
  orRun?: boolean;
  /** Listed only in the desktop app: a browser keeps these keys for itself, or they turn tabs, which only the window has. */
  desktop?: boolean;
}

const KEYS_SAID = 'is no keys to press: a press is a key after any of ctrl, alt, shift, meta and mod, joined by `+` (`ctrl+shift+p`), and presses one after another are written apart (`g g`).';

function isKey(key: string): boolean {
  if (NAMED.includes(key)) return true;
  const nth = /^f([1-9][0-9]?)$/.exec(key);
  if (nth) return Number(nth[1]) <= 24;
  return [...key].length === 1 && key.trim() !== '' && key !== '+' && !/\p{Cc}/u.test(key);
}

/** One press as it is kept, in small letters with its modifiers in their order; `null` where it is none. */
function pressKept(written: string): string | null {
  const parts = written.toLowerCase().split('+');
  const key = parts.pop()!;
  if (!isKey(key)) return null;
  const held: string[] = [];
  for (const modifier of MODIFIERS) {
    const count = parts.filter((one) => one === modifier).length;
    if (count > 1) return null;
    if (count === 1) held.push(modifier);
  }
  if (held.length !== parts.length) return null;
  return [...held, key].join('+');
}

/** Keys as they are kept, or why they are none: the daemon's `people::keymap::keys`, sentence for sentence. */
export function keysKept(written: string): { keys: string } | { error: string } {
  const presses = written.split(/\s+/).filter(Boolean);
  if (presses.length > PRESSES) return { error: `\`${written}\` is more than ${PRESSES} presses one after another.` };
  const kept = presses.map(pressKept);
  if (kept.length === 0 || kept.some((one) => one === null)) return { error: `\`${written}\` ${KEYS_SAID}` };
  return { keys: kept.join(' ') };
}

/** Keys as this keyboard sends them: `mod` made Ctrl, or ⌘ on a Mac, and the modifiers in their order again. */
export function onKeyboard(keys: string, mac: boolean): string {
  return keys
    .split(' ')
    .map((press) => {
      const parts = press.split('+');
      const key = parts.pop()!;
      const held = new Set(parts.map((one) => (one === 'mod' ? (mac ? 'meta' : 'ctrl') : one)));
      return [...MODIFIERS.filter((one) => held.has(one)), key].join('+');
    })
    .join(' ');
}

/** A key press as the browser tells it. */
export interface Pressed {
  key: string;
  /** Which key it is on the keyboard, whatever it types: `KeyB`, `Digit1`. */
  code?: string;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  altKey?: boolean;
}

const BY_NAME: Record<string, string> = {
  Escape: 'escape',
  Esc: 'escape',
  Enter: 'enter',
  Tab: 'tab',
  ISO_Left_Tab: 'tab',
  ' ': 'space',
  Backspace: 'backspace',
  Delete: 'delete',
  Insert: 'insert',
  Home: 'home',
  End: 'end',
  PageUp: 'pageup',
  PageDown: 'pagedown',
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  '+': 'plus',
};
/** The signs by where they are on the keyboard, as they are without Shift. */
const BY_PLACE: Record<string, string> = { Slash: '/', Backslash: '\\', Period: '.', Comma: ',', Semicolon: ';', Quote: "'", BracketLeft: '[', BracketRight: ']', Minus: '-', Equal: '=', Backquote: '`', Space: 'space', Tab: 'tab', Escape: 'escape', Enter: 'enter' };
/** What Shift makes of a sign, back to the sign: held with Shift a key is named by what it then types. */
const UNSHIFTED: Record<string, string> = { '?': '/', '|': '\\', '>': '.', '<': ',', ':': ';', '"': "'", '{': '[', '}': ']', _: '-', '~': '`' };
const ALONE = new Set(['Control', 'Shift', 'Alt', 'AltGraph', 'Meta', 'OS', 'Hyper', 'Super', 'CapsLock', 'Dead', 'Process']);

/**
 * A key press as keys are kept (`ctrl+shift+p`), or `null` for a modifier pressed by itself. A letter is the letter it
 * types, or where held keys make it type something else (⌥ on a Mac) the letter of its place; a figure is the one
 * of its place, which Shift and Alt change on some keyboards; a sign is the one it types without Shift.
 */
export function pressOf(event: Pressed): string | null {
  if (ALONE.has(event.key)) return null;
  const code = event.code ?? '';
  let key: string | null = null;
  if (/^[a-z]$/i.test(event.key)) key = event.key.toLowerCase();
  else if (/^Key[A-Z]$/.test(code)) key = code.slice(3).toLowerCase();
  else if (/^Digit[0-9]$/.test(code)) key = code.slice(5);
  else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(event.key)) key = event.key.toLowerCase();
  else if (BY_NAME[event.key]) key = BY_NAME[event.key]!;
  else if (BY_PLACE[code]) key = BY_PLACE[code]!;
  else if (UNSHIFTED[event.key]) key = UNSHIFTED[event.key]!;
  else if ([...event.key].length === 1) key = event.key.toLowerCase();
  if (key === null) return null;
  const held = [event.ctrlKey && 'ctrl', event.altKey && 'alt', (event.shiftKey || event.key === 'ISO_Left_Tab') && 'shift', event.metaKey && 'meta'].filter(Boolean);
  return [...held, key].join('+');
}

/** A press as it is kept to go with the person to any keyboard: Ctrl (⌘ on a Mac) written `mod`. */
export function portable(press: string, mac: boolean): string {
  const parts = press.split('+');
  const key = parts.pop()!;
  const held = new Set(parts.map((one) => (one === (mac ? 'meta' : 'ctrl') ? 'mod' : one)));
  return [...MODIFIERS.filter((one) => held.has(one)), key].join('+');
}

/** Whether a press is typed as it is where something is written: no Ctrl, Alt or ⌘, and a key that writes. */
export function writes(press: string): boolean {
  const parts = press.split('+');
  const key = parts.pop()!;
  return parts.every((one) => one === 'shift') && ([...key].length === 1 || key === 'space');
}

/** What the layers come to: every binding heard, and those of the client's or a package's that a later layer unbound. */
export interface Layered {
  bindings: Binding[];
  unbound: Binding[];
}

/**
 * The layers one over another: a `null` of a later layer takes out what an earlier bound to the same keys in the same
 * context, as this keyboard sends them (`mod+b` is `ctrl+b` but on a Mac).
 */
export function layered(layers: Binding[][], mac = false): Layered {
  let bindings: Binding[] = [];
  const unbound: Binding[] = [];
  for (const layer of layers) {
    for (const binding of layer) {
      if (binding.command !== null) {
        bindings.push(binding);
        continue;
      }
      const keys = onKeyboard(binding.keys, mac);
      const same = (one: Binding) => onKeyboard(one.keys, mac) === keys && one.context === binding.context;
      unbound.push(...bindings.filter(same));
      bindings = bindings.filter((one) => !same(one));
    }
  }
  return { bindings, unbound };
}

/** Of two bindings, which is heard first: the narrower context, then the later layer, then the one bound later. */
function heardBefore(bindings: Binding[]): (a: Binding, b: Binding) => number {
  return (a, b) => DEPTH[b.context] - DEPTH[a.context] || LAYERS.indexOf(b.layer) - LAYERS.indexOf(a.layer) || bindings.indexOf(b) - bindings.indexOf(a);
}

/** What presses come to where the contexts in `here` apply. */
export interface Resolved {
  /** The bindings of exactly these presses, the one heard first first. */
  exact: Binding[];
  /** Whether a binding goes on from them: more presses are waited for. */
  longer: boolean;
}

/**
 * The bindings presses (as `pressOf` gives them) come to in the contexts that apply. While something is being
 * typed, keys whose first press writes are left to it, unless they are bound where something is written (or in one
 * of Vim's modes there).
 */
export function resolve(bindings: Binding[], typed: string[], here: ReadonlySet<Context>, options: { mac: boolean; typing: boolean }): Resolved {
  const exact: Binding[] = [];
  let longer = false;
  for (const binding of bindings) {
    if (binding.command === null || !here.has(binding.context)) continue;
    const presses = onKeyboard(binding.keys, options.mac).split(' ');
    if (options.typing && writes(presses[0]!) && !TYPED_IN.has(binding.context)) continue;
    if (presses.length < typed.length || typed.some((press, nth) => presses[nth] !== press)) continue;
    if (presses.length === typed.length) exact.push(binding);
    else longer = true;
  }
  return { exact: exact.sort(heardBefore(bindings)), longer };
}

/** Two or more commands bound to the same keys in one context, or keys in a context that wait for more presses another binding of it goes on with. */
export interface Clash {
  context: Context;
  keys: string;
  commands: string[];
  /** The command that is heard, of a clash of the same keys; none where one binding's keys begin another's. */
  heard: string | null;
}

/** Every clash among the bindings heard, keys compared as this keyboard sends them. */
export function clashes(bindings: Binding[], mac = false): Clash[] {
  const found: Clash[] = [];
  const byPlace = new Map<string, Binding[]>();
  for (const binding of bindings) {
    if (binding.command === null) continue;
    const place = `${binding.context} ${onKeyboard(binding.keys, mac)}`;
    byPlace.set(place, [...(byPlace.get(place) ?? []), binding]);
  }
  for (const same of byPlace.values()) {
    const commands = [...new Set(same.map((one) => one.command!))];
    if (commands.length < 2) continue;
    const heard = [...same].sort(heardBefore(bindings))[0]!.command;
    found.push({ context: same[0]!.context, keys: same[0]!.keys, commands, heard });
  }
  for (const short of bindings) {
    for (const long of bindings) {
      if (short.command === null || long.command === null || short.context !== long.context) continue;
      if (onKeyboard(long.keys, mac).startsWith(`${onKeyboard(short.keys, mac)} `)) found.push({ context: short.context, keys: short.keys, commands: [short.command, long.command], heard: null });
    }
  }
  return found;
}

/** How well `query` matches what a command is called: 0 where it does not. */
function matching(command: { id: string; name: string }, query: string): number {
  const name = command.name.toLowerCase();
  const id = command.id.toLowerCase();
  if (name.startsWith(query)) return 4;
  if (name.split(/[^a-z0-9]+/).some((word) => word.startsWith(query)) || id.split('.').some((word) => word.startsWith(query))) return 3;
  const words = query.split(/\s+/).filter(Boolean);
  if (words.every((word) => name.includes(word) || id.includes(word))) return 2;
  // Its letters in order, as a palette matches `fmb` to format.bold.
  let at = 0;
  for (const letter of `${id} ${name}`) if (letter === query[at]) at++;
  return at === query.length ? 1 : 0;
}

/**
 * The commands the palette lists for what was typed: those that match it, the best first; with nothing typed, all
 * of them. Those run lately come first, the latest first, among those that match as well.
 */
export function filtered<T extends { id: string; name: string }>(commands: T[], typed: string, recent: string[]): T[] {
  const query = typed.trim().toLowerCase();
  const lately = (command: T) => {
    const at = recent.indexOf(command.id);
    return at === -1 ? recent.length : at;
  };
  return commands
    .map((command) => ({ command, score: query ? matching(command, query) : 1 }))
    .filter((one) => one.score > 0)
    .sort((a, b) => b.score - a.score || lately(a.command) - lately(b.command) || a.command.name.localeCompare(b.command.name))
    .map((one) => one.command);
}

/** Recent commands with `id` run now: it first, once, and ten at most. */
export function ranLately(recent: string[], id: string): string[] {
  return [id, ...recent.filter((one) => one !== id)].slice(0, 10);
}

/** A section of a person's keymap, as the daemon keeps it. */
export interface Section {
  context: Context;
  bindings: Record<string, string | null>;
}

const SHAPE = 'A keymap is a list of sections, each a `context` and its `bindings`: [{ "context": "anywhere", "bindings": { "ctrl+shift+p": "palette.show" } }].';
const isCommand = (id: string) => id.length <= 80 && /^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$/.test(id);
/** A value as JSON writes it, as the daemon says one in a sentence. */
const said = (value: unknown) => JSON.stringify(value);

/** A keymap as the daemon keeps it, or why it is not one: `people::keymap::checked`, sentence for sentence. */
export function checkedKeymap(value: unknown): { keymap: Section[] } | { error: string } {
  if (!Array.isArray(value)) return { error: SHAPE };
  const bound = new Map<Context, Record<string, string | null>>();
  for (const [nth, section] of value.entries()) {
    if (section === null || typeof section !== 'object' || Array.isArray(section)) return { error: `Section ${nth + 1} of the keymap is not a mapping of \`context\` and \`bindings\`.` };
    const other = Object.keys(section).sort().find((key) => key !== 'context' && key !== 'bindings');
    if (other !== undefined) return { error: `\`${other}\` is nothing a section of a keymap says: it says \`context\` and \`bindings\`.` };
    const { context = null, bindings } = section as { context?: unknown; bindings?: unknown };
    if (context !== null && !CONTEXTS.includes(context as Context)) return { error: `${said(context)} is no context keys are bound in: it is one of ${CONTEXTS.join(', ')}.` };
    if (bindings === null || typeof bindings !== 'object' || Array.isArray(bindings)) return { error: `The \`bindings\` of section ${nth + 1} are a mapping of keys to a command, or to null to unbind them.` };
    const into = bound.get((context ?? 'anywhere') as Context) ?? {};
    // In the order the daemon reads them: by their keys.
    for (const written of Object.keys(bindings).sort()) {
      const keys = keysKept(written);
      if ('error' in keys) return keys;
      const command = (bindings as Record<string, unknown>)[written];
      if (command !== null && !(typeof command === 'string' && isCommand(command))) return { error: `${said(command)} (for \`${written}\`) is no command: a command is named by its id, as \`format.bold\` is, and null unbinds the keys.` };
      into[keys.keys] = command;
    }
    bound.set((context ?? 'anywhere') as Context, into);
  }
  const count = [...bound.values()].reduce((all, one) => all + Object.keys(one).length, 0);
  if (count > MOST) return { error: `A keymap binds at most ${MOST} keys, and this one binds ${count}.` };
  const keymap = CONTEXTS.filter((context) => Object.keys(bound.get(context) ?? {}).length > 0).map((context) => {
    const bindings = bound.get(context)!;
    return { context, bindings: Object.fromEntries(Object.keys(bindings).sort().map((keys) => [keys, bindings[keys]!])) };
  });
  return { keymap };
}

/** A person's keymap as bindings of the layer that is theirs. */
export function ownBindings(keymap: Section[]): Binding[] {
  return keymap.flatMap((section) => Object.entries(section.bindings).map(([keys, command]) => ({ keys, command, context: section.context, layer: 'own' as const })));
}

/** A keymap with `keys` in `context` bound to `command` (`null`: unbound there), or taken out of it (`undefined`: what was bound before holds again). */
export function rebound(keymap: Section[], context: Context, keys: string, command: string | null | undefined): Section[] {
  const sections = new Map(keymap.map((section) => [section.context, { ...section.bindings }]));
  const bindings = sections.get(context) ?? {};
  if (command === undefined) delete bindings[keys];
  else bindings[keys] = command;
  sections.set(context, bindings);
  const checked = checkedKeymap(CONTEXTS.filter((one) => sections.has(one)).map((one) => ({ context: one, bindings: sections.get(one)! })));
  return 'keymap' in checked ? checked.keymap : keymap;
}

/** Keys as they are shown to whoever reads them: `Ctrl Shift P`, `⌘ K`, `G G`, each press a list of key caps. */
export function keysShown(keys: string, mac: boolean): string[][] {
  const caps: Record<string, string> = { mod: mac ? '⌘' : 'Ctrl', ctrl: 'Ctrl', alt: mac ? '⌥' : 'Alt', shift: 'Shift', meta: mac ? '⌘' : 'Meta', escape: 'Esc', enter: 'Enter', tab: 'Tab', space: 'Space', backspace: 'Backspace', delete: 'Delete', insert: 'Insert', home: 'Home', end: 'End', pageup: 'Page Up', pagedown: 'Page Down', up: '↑', down: '↓', left: '←', right: '→', plus: '+' };
  return keys.split(' ').map((press) => press.split('+').map((part) => caps[part] ?? part.toUpperCase()));
}
