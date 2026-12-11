import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { checkedKeymap, clashes, CONTEXTS, filtered, keysKept, keysShown, layered, onKeyboard, ownBindings, portable, pressOf, ranLately, rebound, resolve } from './commands.ts';
import type { Binding, Context, Pressed } from './commands.ts';
import { CLIENT_KEYS, COMMANDS } from './commandspecs.ts';

const here = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');
const table = JSON.parse(here('./keymapcases.json')) as { contexts: string[]; cases: [unknown, string | null, unknown?][] };

const press = (key: string, held: Partial<Pressed> = {}): Pressed => ({ key, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...held });
const contexts = (...more: Context[]) => new Set<Context>(['anywhere', 'page', ...more]);
/** The command a press comes to among the client's keys, where `here` applies. */
const heard = (event: Pressed, where = contexts(), options = { mac: false, typing: false }, bindings = layered([CLIENT_KEYS]).bindings) => {
  const typed = pressOf(event);
  return typed ? (resolve(bindings, [typed], where, options).exact[0]?.command ?? null) : null;
};

test('a keymap is kept written one way or refused in the sentence the daemon says, case for case', () => {
  assert.deepEqual(table.contexts, [...CONTEXTS], 'the contexts the daemon keeps');
  for (const [given, refused, kept] of table.cases) {
    const checked = checkedKeymap(given);
    if (refused === null) assert.deepEqual(checked, { keymap: kept }, JSON.stringify(given));
    else assert.deepEqual(checked, { error: refused }, JSON.stringify(given));
  }
});

test('keys are kept in small letters with their modifiers in one order, and sent as the keyboard sends them', () => {
  assert.deepEqual(keysKept('Shift+Ctrl+P'), { keys: 'ctrl+shift+p' });
  assert.deepEqual(keysKept('g   g'), { keys: 'g g' });
  assert.ok('error' in keysKept('ctrl++'), 'a plus is written `plus`');
  assert.equal(onKeyboard('mod+shift+p', false), 'ctrl+shift+p');
  assert.equal(onKeyboard('mod+alt+k', true), 'alt+meta+k', '⌘ on a Mac, in its place among the modifiers');
  assert.deepEqual(keysShown('mod+shift+/', true), [['⌘', 'Shift', '/']]);
  assert.deepEqual(keysShown('g g', false), [['G'], ['G']]);
});

test('a press is the key it is, whatever Shift or Alt make it type', () => {
  assert.equal(pressOf(press('?', { ctrlKey: true, shiftKey: true, code: 'Slash' })), 'ctrl+shift+/');
  assert.equal(pressOf(press('?', { ctrlKey: true, shiftKey: true })), 'ctrl+shift+/', 'named by what it types, without its place');
  assert.equal(pressOf(press('˚', { altKey: true, code: 'KeyK' })), 'alt+k', 'a letter ⌥ changes is its place');
  assert.equal(pressOf(press('¡', { altKey: true, code: 'Digit1' })), 'alt+1');
  assert.equal(pressOf(press('ISO_Left_Tab', { ctrlKey: true, shiftKey: true })), 'ctrl+shift+tab');
  assert.equal(pressOf(press('Unidentified', { ctrlKey: true, shiftKey: true, code: 'Tab' })), 'ctrl+shift+tab', 'named not at all, known by its place');
  assert.equal(pressOf(press('F1')), 'f1');
  assert.equal(pressOf(press('Shift', { shiftKey: true })), null, 'a modifier by itself is no press');
});

test('every key the client answered before is bound to the command that does what it did', () => {
  assert.equal(heard(press('k', { ctrlKey: true })), 'search.everything');
  assert.equal(heard(press('K', { metaKey: true }), contexts(), { mac: true, typing: false }), 'search.everything', '⌘ on a Mac');
  assert.equal(heard(press('F', { ctrlKey: true, shiftKey: true })), 'search.open');
  assert.equal(heard(press('f', { ctrlKey: true })), null, 'Ctrl and F alone is a find of its own');
  assert.equal(heard(press('f', { ctrlKey: true, shiftKey: true, altKey: true })), null);
  assert.equal(heard(press('?', { ctrlKey: true, shiftKey: true })), 'shortcuts.show');
  assert.equal(heard(press('/', { ctrlKey: true })), null, 'without Shift it is an editor\'s to comment a line with');
  assert.equal(heard(press('\\', { ctrlKey: true })), 'side.fold');
  assert.equal(heard(press('|', { ctrlKey: true, shiftKey: true, code: 'Backslash' })), 'tools.fold', 'the Tools panel at the right, as the side panel at the left with Shift held');
  assert.equal(heard(press('\\', { ctrlKey: true, shiftKey: true })), 'tools.fold');
  const alt = (code: string) => press('', { code, altKey: true });
  // The rail's places from its top.
  assert.deepEqual(['Digit1', 'Digit2', 'Digit3', 'Digit4', 'Digit5', 'Digit6', 'Digit7'].map((code) => heard(alt(code))), ['side.channels', 'side.topics', 'side.resources', 'side.inbox', 'search.side', 'side.packages', null]);
  assert.equal(heard(press('1', { code: 'Digit1' })), null, 'a number typed is a number');
  // Search this panel (card 1165): Alt and the slash, with the side panel's views, from anywhere and from a box being
  // written in; the slash alone is still the composer's, and a board's search on a board.
  assert.equal(heard(press('/', { code: 'Slash', altKey: true })), 'side.seek');
  assert.equal(heard(press('÷', { code: 'Slash', altKey: true }), contexts(), { mac: true, typing: false }), 'side.seek', 'on a Mac, where ⌥ and / types ÷');
  assert.equal(heard(press('/', { code: 'Slash', altKey: true }), contexts('editor'), { mac: false, typing: true }), 'side.seek', 'heard where something is written, since it writes nothing');
  assert.equal(heard(press('/', { code: 'Slash', altKey: true }), contexts('editor', 'vim_normal'), { mac: false, typing: true }), 'side.seek', 'and in Vim mode, whose / is its own search');
  assert.equal(heard(press('/', { code: 'Slash' })), 'composer.focus');
  assert.equal(heard(press('/', { code: 'Slash' }), contexts('board')), 'board.search');
  assert.equal(heard(press('Tab', { ctrlKey: true })), 'tab.next');
  assert.equal(heard(press('t', { ctrlKey: true })), 'tab.new', 'a new tab, as a browser opens its own');
  assert.equal(heard(press('t', { metaKey: true }), contexts(), { mac: true, typing: false }), 'tab.new', '⌘ on a Mac');
  assert.equal(heard(press('Tab', { ctrlKey: true, shiftKey: true })), 'tab.prev');
  assert.equal(heard(press('Tab')), null, 'Tab by itself moves among what is on the page');
  assert.equal(heard(press('Tab', { ctrlKey: true, metaKey: true })), null);
  assert.equal(heard(press('ISO_Left_Tab', { ctrlKey: true, shiftKey: true })), 'tab.prev');
  assert.equal(heard(press('PageDown', { ctrlKey: true })), 'tab.next');
  assert.equal(heard(press('PageUp', { ctrlKey: true })), 'tab.prev');
  assert.equal(heard(press('w', { altKey: true })), 'tab.close', 'the tab shown closed with Alt and W, wherever the page is');
  assert.equal(heard(press('PageUp')), null, 'Page Up by itself scrolls');
  assert.equal(heard(press('.', { ctrlKey: true })), 'tab.next');
  assert.equal(heard(press(',', { ctrlKey: true })), 'tab.prev');
  assert.equal(heard(press('>', { ctrlKey: true, shiftKey: true })), 'tab.next', 'with Shift the key is named by what it types');
  assert.equal(heard(press('<', { ctrlKey: true, shiftKey: true })), 'tab.prev');
  assert.equal(heard(press(',', { metaKey: true }), contexts(), { mac: true, typing: false }), null, '⌘ and the comma is the settings of whatever a Mac is running');
  assert.equal(heard(press('J', { ctrlKey: true, shiftKey: true, code: 'KeyJ' })), 'page.down');
  assert.equal(heard(press('K', { ctrlKey: true, shiftKey: true, code: 'KeyK' })), 'page.up');
  assert.equal(heard(press('j')), null, 'j by itself is a modal editor package\'s, or a j');
  assert.equal(heard(press('Escape')), 'drawer.close');
  assert.equal(heard(press('p', { ctrlKey: true, shiftKey: true })), 'palette.show');
  assert.equal(heard(press('F1')), 'palette.show');
});

test('the slash asks for the composer, and is a slash wherever something is typed', () => {
  assert.equal(heard(press('/')), 'composer.focus');
  assert.equal(heard(press('/'), contexts(), { mac: false, typing: true }), null);
  assert.equal(heard(press('/'), new Set<Context>(['anywhere', 'side'])), 'composer.focus', 'from the side panel too');
  assert.equal(heard(press('?', { shiftKey: true })), null, 'a question mark is a question mark');
});

test('a box\'s own keys are bound there and answered by it; the narrower context is heard first', () => {
  const writing = new Set<Context>(['anywhere', 'page', 'editor', 'selection']);
  assert.equal(heard(press('b', { ctrlKey: true }), writing, { mac: false, typing: true }), 'format.bold');
  assert.equal(heard(press('b', { ctrlKey: true })), null, 'nothing to make bold where nothing is written');
  const typed = pressOf(press('b', { ctrlKey: true }))!;
  const bold = resolve(layered([CLIENT_KEYS]).bindings, [typed], writing, { mac: false, typing: true }).exact[0]!;
  assert.ok(bold.native && bold.orRun, 'the box answers it, and where it does not the command is run on it');
  const mine: Binding = { keys: 'ctrl+b', command: 'search.everything', context: 'anywhere', layer: 'own' };
  assert.equal(heard(press('b', { ctrlKey: true }), writing, { mac: false, typing: true }, layered([CLIENT_KEYS, [mine]]).bindings), 'format.bold', 'a binding of a wider context is heard only where no narrower one is');
  assert.equal(heard(press('b', { ctrlKey: true }), contexts(), { mac: false, typing: false }, layered([CLIENT_KEYS, [mine]]).bindings), 'search.everything');
});

test('the person\'s keymap is heard before the client\'s, and its null unbinds what the client bound', () => {
  const own = ownBindings([
    { context: 'anywhere', bindings: { 'mod+k': 'shortcuts.show', 'mod+shift+f': null } },
    { context: 'board', bindings: { 'g g': 'page.up' } },
  ]);
  const { bindings, unbound } = layered([CLIENT_KEYS, [], own]);
  assert.equal(heard(press('k', { ctrlKey: true }), contexts(), undefined, bindings), 'shortcuts.show');
  assert.equal(heard(press('F', { ctrlKey: true, shiftKey: true }), contexts(), undefined, bindings), null);
  assert.deepEqual(unbound.map((one) => one.command), ['search.open']);
  const g = pressOf(press('g'))!;
  const board = contexts('board');
  assert.deepEqual(resolve(bindings, [g], board, { mac: false, typing: false }), { exact: [], longer: true }, 'one g waits for the next');
  assert.equal(resolve(bindings, [g, g], board, { mac: false, typing: false }).exact[0]?.command, 'page.up');
  assert.deepEqual(resolve(bindings, [g], board, { mac: false, typing: true }), { exact: [], longer: false }, 'a g typed is a g');
  assert.deepEqual(resolve(bindings, [g], contexts(), { mac: false, typing: false }), { exact: [], longer: false }, 'off the board g is nothing');
});

test('a clash is two commands on the same keys in one context, or keys that begin others there; the narrower is no clash', () => {
  assert.deepEqual(clashes(layered([CLIENT_KEYS]).bindings), [], 'the client\'s own keys do not clash');
  const own = ownBindings([
    { context: 'anywhere', bindings: { 'mod+k': 'shortcuts.show', g: 'page.down', 'g g': 'page.up' } },
    { context: 'editor', bindings: { 'mod+shift+p': 'format.bold' } },
  ]);
  const found = clashes(layered([CLIENT_KEYS, own]).bindings);
  assert.deepEqual(found, [
    { context: 'anywhere', keys: 'mod+k', commands: ['search.everything', 'shortcuts.show'], heard: 'shortcuts.show' },
    { context: 'anywhere', keys: 'g', commands: ['page.down', 'page.up'], heard: null },
  ]);
});

test('keys written one way and the client\'s the other are the same keys: unbound alike, and a clash', () => {
  const own = ownBindings([{ context: 'editor', bindings: { 'ctrl+b': 'format.italic', 'ctrl+i': null } }]);
  const { bindings, unbound } = layered([CLIENT_KEYS, own]);
  assert.deepEqual(unbound.map((one) => one.command), ['format.italic'], 'ctrl+i is mod+i away from a Mac');
  assert.deepEqual(clashes(bindings), [{ context: 'editor', keys: 'mod+b', commands: ['format.bold', 'format.italic'], heard: 'format.italic' }]);
  assert.deepEqual(clashes(layered([CLIENT_KEYS, own], true).bindings, true), [], 'on a Mac, ctrl+b is not ⌘ and B');
  assert.equal(portable('ctrl+alt+b', false), 'mod+alt+b');
  assert.equal(portable('ctrl+alt+b', true), 'ctrl+alt+b');
  assert.equal(portable('alt+meta+b', true), 'mod+alt+b');
});

test('the palette finds a command by its name and its id, the best first, and those run lately before the rest', () => {
  const ids = (typed: string, recent: string[] = []) => filtered(COMMANDS, typed, recent).map((one) => one.id);
  assert.equal(ids('bold')[0], 'format.bold');
  assert.equal(ids('Bold')[0], 'format.bold', 'whatever the case');
  assert.equal(ids('format.bo')[0], 'format.bold', 'by its id');
  assert.ok(ids('fmtbold').includes('format.bold'), 'by its letters in order');
  assert.equal(ids('side panel')[0], 'side.fold');
  assert.deepEqual(ids('nothing like this'), []);
  assert.equal(ids('').length, COMMANDS.length, 'with nothing typed, every one');
  assert.deepEqual(ids('', ['tab.next', 'format.bold']).slice(0, 2), ['tab.next', 'format.bold']);
  assert.equal(ids('tab', ['tab.prev'])[0], 'tab.prev', 'of two that match as well, the one run lately');
  assert.deepEqual(ranLately(['a.b', 'c.d'], 'c.d'), ['c.d', 'a.b']);
  assert.equal(ranLately(Array.from({ length: 20 }, (_, nth) => `a.b${nth}`), 'x.y').length, 10);
});

test('every command has an id the daemon takes and a name of its own, and every key the client binds runs one', () => {
  const ids = new Set(COMMANDS.map((one) => one.id));
  assert.equal(ids.size, COMMANDS.length);
  assert.equal(new Set(COMMANDS.map((one) => one.name)).size, COMMANDS.length);
  const asKept = checkedKeymap([{ context: 'anywhere', bindings: Object.fromEntries(COMMANDS.map((one, nth) => [`f${(nth % 24) + 1} ${'abcdefghijklmnop'[Math.floor(nth / 24)]}`, one.id])) }]);
  assert.ok('keymap' in asKept, JSON.stringify(asKept));
  for (const binding of CLIENT_KEYS) {
    assert.ok(ids.has(binding.command!), binding.command!);
    assert.deepEqual(keysKept(binding.keys), { keys: binding.keys }, `${binding.keys} is written as it is kept`);
  }
});

test('a key rebound, unbound and given back is the person\'s keymap written one way', () => {
  const bound = rebound([], 'selection', 'Ctrl+Alt+B', 'format.bold');
  assert.deepEqual(bound, [{ context: 'selection', bindings: { 'ctrl+alt+b': 'format.bold' } }]);
  const unbound = rebound(bound, 'editor', 'mod+b', null);
  assert.deepEqual(unbound, [{ context: 'editor', bindings: { 'mod+b': null } }, { context: 'selection', bindings: { 'ctrl+alt+b': 'format.bold' } }]);
  assert.deepEqual(rebound(rebound(unbound, 'editor', 'mod+b', undefined), 'selection', 'ctrl+alt+b', undefined), []);
});

test('Vim mode\'s keys are heard only in its contexts, and keys that write are heard in its modes in a box', () => {
  const bindings = layered([CLIENT_KEYS]).bindings;
  const one = (press: string, where: Set<Context>, typing: boolean) => resolve(bindings, [press], where, { mac: false, typing });
  assert.equal(one('j', contexts(), false).exact.length, 0, 'with Vim off, j is no key of the client\'s');
  assert.equal(one('j', contexts('vim'), false).exact[0]?.command, 'page.down');
  assert.equal(one('shift+g', contexts('vim'), false).exact[0]?.command, 'page.foot');
  assert.ok(one('g', contexts('vim'), false).longer, 'g waits for the second g');
  assert.equal(one('shift+;', contexts('vim'), false).exact[0]?.command, 'palette.show');
  assert.equal(one('shift+;', contexts('editor', 'vim_normal'), true).exact[0]?.command, 'palette.show', 'a key that writes, heard in Normal mode in a box');
  assert.equal(one('shift+;', contexts('editor', 'vim_insert'), true).exact.length, 0, 'and typed in Insert mode');
  assert.equal(one('ctrl+shift+j', contexts('editor', 'vim_normal'), true).exact[0]?.command, 'page.down', 'Ctrl, Shift and J move the page in Vim mode too');
  const own = ownBindings([{ context: 'vim_visual', bindings: { x: 'my-pack.visualise' } }]);
  const heard = resolve(layered([CLIENT_KEYS, own]).bindings, ['x'], contexts('editor', 'selection', 'vim_visual'), { mac: false, typing: true });
  assert.equal(heard.exact[0]?.command, 'my-pack.visualise', 'a key bound in Visual mode is heard on the words it chose');
  assert.deepEqual(clashes(bindings), [], 'the client\'s keys clash nowhere');
});

test('a tree, a board and a table answer the arrows and Vim\'s letters as theirs, with Vim on or off, and never in a box', () => {
  assert.equal(heard(press('j'), contexts('side', 'tree')), 'tree.down');
  assert.equal(heard(press('j'), contexts('side', 'tree', 'vim')), 'tree.down', 'with Vim on, j in a tree is the tree\'s, not the page\'s');
  assert.equal(heard(press('j'), contexts('side')), null, 'off a line of a tree, a letter is nothing');
  assert.equal(heard(press('ArrowLeft'), contexts('side', 'tree')), 'tree.fold');
  assert.equal(heard(press('o'), contexts('side', 'tree')), 'tree.beside');
  assert.equal(heard(press('G', { shiftKey: true }), contexts('side', 'tree')), 'tree.end');
  assert.equal(heard(press('j'), contexts('board', 'card', 'vim')), 'board.down');
  assert.equal(heard(press('m'), contexts('board', 'card')), 'board.move');
  assert.equal(heard(press('/'), contexts('board')), 'board.search', 'a board\'s slash searches it');
  assert.equal(heard(press('/'), contexts()), 'composer.focus', 'elsewhere it is the composer\'s');
  assert.equal(heard(press('Escape'), contexts('board')), 'board.unpick');
  assert.equal(heard(press('l'), contexts('table')), 'table.right');
  assert.equal(heard(press('Tab'), contexts('table')), 'table.next');
  assert.equal(heard(press('Enter', { ctrlKey: true }), contexts('table')), 'table.open');
  assert.equal(heard(press('j'), contexts('vim')), 'page.down', 'Vim\'s j outside a box and a place moves the page still');
  assert.equal(heard(press('j'), contexts('table', 'editor'), { mac: false, typing: true }), null, 'a letter typed in a cell is typed');
  assert.equal(heard(press('j'), contexts('board'), { mac: false, typing: true }), null, 'and in the board\'s search');
});

test('the keyboard goes between the panes by F6 and in the drawer turns its tabs', () => {
  assert.equal(heard(press('F6')), 'pane.next');
  assert.equal(heard(press('F6', { shiftKey: true })), 'pane.prev');
  assert.equal(heard(press('PageDown', { ctrlKey: true }), contexts('drawer')), 'drawer.tab-next', 'in the drawer, its own tabs');
  assert.equal(heard(press('PageDown', { ctrlKey: true })), 'tab.next', 'elsewhere, the tabs of the window');
  const sequence = resolve(layered([CLIENT_KEYS]).bindings, ['ctrl+w'], contexts(), { mac: false, typing: false });
  assert.ok(sequence.longer, 'Ctrl and W waits for the way to go, as Vim\'s windows');
  assert.equal(resolve(layered([CLIENT_KEYS]).bindings, ['ctrl+w', 'l'], contexts(), { mac: false, typing: true }).exact[0]?.command, 'pane.right', 'even from a box being typed in');
  for (const id of ['pane.left', 'pane.next', 'drawer.focus', 'tree.down', 'board.move', 'table.edit']) assert.ok(COMMANDS.some((one) => one.id === id), `${id} is a command`);
});
