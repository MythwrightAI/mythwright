import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buttonCalled, buttonsOf, columnWidth, doneSaid, facing, heldAt, keptAs, linkOf, opening, openedBy, pinned, pressOf, shownAs, USUAL } from './buttons.ts';
import type { Field } from './table.ts';

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });
const fields = [field('title', 'text'), field('log', 'text', { label_chosen: 'Log file' }), field('run', 'number'), field('parent', 'record', { of: ['builds'] }), field('seen', 'records', { of: ['@pages'] })];
const projects = [{ id: 'shop', path: '/home/ada/shop' }];

test('a button with nothing said opens its row in the drawer, and is called its heading', () => {
  const plain = field('process_logs', 'button');
  assert.deepEqual(pressOf(plain), USUAL);
  assert.equal(buttonCalled(plain), 'Process logs');
  assert.equal(buttonCalled(field('x', 'button', { button: { label: '  Logs ' } })), 'Logs');
  assert.deepEqual(opening(plain, {}, fields, 'shop', projects), { open: 'row', in: 'drawer' });
});

test('buttons stand after every other column, in the order they are, and nothing else moves', () => {
  const all = [field('a', 'text'), field('b', 'button'), field('c', 'number'), field('d', 'button')];
  const { rest, buttons } = pinned(all);
  assert.deepEqual(rest.map((one) => one.name), ['a', 'c']);
  assert.deepEqual(buttons.map((one) => one.name), ['b', 'd']);
});

test('a file opens by the column that says it: one of this machine raw, one of a project as its file, nothing said as nothing', () => {
  const logs = field('logs', 'button', { button: { open: 'file', field: 'log', in: 'drawer' } });
  assert.deepEqual(opening(logs, { log: '/var/runs/7.log' }, fields, 'shop', projects), { open: 'machine', path: '/var/runs/7.log', in: 'drawer' });
  assert.deepEqual(opening(logs, { log: 'logs/7.log' }, fields, 'shop', projects), { open: 'tab', tab: { kind: 'file', project: 'shop', path: 'logs/7.log' }, in: 'drawer' });
  assert.deepEqual(opening(logs, { log: '' }, fields, 'shop', projects), { open: 'nothing', why: 'Log file says no file for this row.' });
  const gone = field('logs', 'button', { button: { open: 'file', field: 'printed' } });
  assert.equal(opening(gone, { log: '/x' }, fields, 'shop', projects).open, 'nothing');
});

test('a relation opens what it names, one or several', () => {
  const up = field('up', 'button', { button: { open: 'record', field: 'parent', in: 'new' } });
  assert.deepEqual(opening(up, { parent: 'shop-builds-2' }, fields, 'shop', projects), { open: 'named', ids: ['shop-builds-2'], of: 'builds', in: 'new' });
  const pages = field('pages', 'button', { button: { open: 'record', field: 'seen' } });
  assert.deepEqual(opening(pages, { seen: ['@-topics-3', '@-topics-4'] }, fields, 'shop', projects), { open: 'named', ids: ['@-topics-3', '@-topics-4'], of: '@pages', in: 'drawer' });
  assert.equal(opening(up, { parent: null }, fields, 'shop', projects).open, 'nothing');
});

test('a web address is made from the row, each cell safe in it, and never opens in the drawer', () => {
  assert.equal(linkOf('https://ci.example/runs/{Run}?t={title}&x={Nope}', { run: 7, title: 'a b&c' }, fields), 'https://ci.example/runs/7?t=a%20b%26c&x={Nope}');
  assert.equal(linkOf('https://x.example/{Log file}', { log: '/a/b' }, fields), 'https://x.example/%2Fa%2Fb');
  const web = field('web', 'button', { button: { open: 'link', link: 'https://ci.example/{Run}', in: 'drawer' } });
  assert.deepEqual(opening(web, { run: 3 }, fields, 'shop', projects), { open: 'link', href: 'https://ci.example/3', in: 'new' });
  const bad = field('web', 'button', { button: { open: 'link', link: '{Title}' } });
  assert.equal(opening(bad, { title: 'javascript:alert(1)' }, fields, 'shop', projects).open, 'nothing');
});

test('the columns a button may go by are words for a file and relations for a row or page', () => {
  assert.deepEqual(openedBy('file', fields).map((one) => one.name), ['title', 'log']);
  assert.deepEqual(openedBy('record', fields).map((one) => one.name), ['parent', 'seen']);
  assert.deepEqual(openedBy('row', fields), []);
});

test('what a press did is said in a few words', () => {
  const set = { do: { do: 'set' as const, field: 'state', to: 'done' } };
  assert.equal(doneSaid(set, { set: 'state' }, 'Done'), 'Done: set.');
  assert.equal(doneSaid({ do: { do: 'tell', to: ['user:a', 'user:b'], says: 'x' } }, { told: ['user:a', 'user:b'] }, 'Tell'), 'Tell: told 2.');
  assert.equal(doneSaid({ do: { do: 'say', channel: 'shop', says: 'x' } }, { said: 'shop' }, 'Say'), 'Say: said in #shop.');
  assert.equal(doneSaid({ do: { do: 'ask', agent: 'ada', says: 'x' } }, { said: 'shop', asked: 'ada' }, 'Ask'), 'Ask: asked ada in #shop.');
});

test('a column holds one button or several, each pressed and called by which it is, and is kept as the daemon keeps it', () => {
  const several = field('actions', 'button', { button: [{ label: 'Sync now', icon: 'refresh-cw', shows: 'icon' }, { label: 'Logs', open: 'file', field: 'log' }] });
  assert.equal(buttonsOf(several).length, 2);
  assert.deepEqual([buttonCalled(several), buttonCalled(several, 2)], ['Sync now', 'Logs']);
  assert.equal(pressOf(several, 3), USUAL);
  assert.deepEqual(buttonsOf(field('x', 'button')), [USUAL]);
  assert.deepEqual(buttonsOf(field('x', 'button', { button: [] })), [USUAL]);
  assert.deepEqual(opening(several, { log: '/var/run/1.log' }, fields, 'shop', projects, 2), { open: 'machine', path: '/var/run/1.log', in: 'drawer' });
  // One is kept as itself, several as a list.
  assert.deepEqual(keptAs([USUAL]), USUAL);
  assert.deepEqual(keptAs(buttonsOf(several)), buttonsOf(several));
});

test('a button is its words unless it names an icon to be shown, alone or with them', () => {
  assert.equal(shownAs({ label: 'Go' }), 'words');
  assert.equal(shownAs({ label: 'Go', shows: 'icon' }), 'words');
  assert.equal(shownAs({ label: 'Go', icon: 'play' }), 'words');
  assert.equal(shownAs({ label: 'Go', icon: 'play', shows: 'icon' }), 'icon');
  assert.equal(shownAs({ label: 'Go', icon: 'play', shows: 'both' }), 'both');
});

test('a column of buttons is as wide as its buttons, the word of its heading where it shows one, and each stands in from the edge by those after it', () => {
  const icons = [{ label: 'A', icon: 'play', shows: 'icon' }, { label: 'B', icon: 'pause', shows: 'icon' }];
  const narrow = 'calc(var(--button-pad) + 0 * (var(--button-w) - var(--button-pad)) + 2 * var(--button-icon) + 1 * var(--button-gap))';
  assert.equal(columnWidth(icons, false), narrow);
  assert.equal(columnWidth(icons), `max(var(--button-head), ${narrow})`);
  assert.equal(columnWidth([USUAL], false), 'calc(var(--button-pad) + 1 * (var(--button-w) - var(--button-pad)) + 0 * var(--button-icon) + 0 * var(--button-gap))');
  assert.deepEqual(heldAt([{ buttons: [USUAL], headed: true }, { buttons: icons, headed: false }]), [`calc(${narrow})`, '0px']);
});

test('a button shows its other face on a row whose column says one of what the face names, and its own on any other', () => {
  const pause = { label: 'Pause', icon: 'pause', shows: 'icon', face: { field: 'state', is: ['Paused', 'Held'], label: 'Resume', icon: 'play' } };
  assert.deepEqual([facing(pause, { state: 'Paused' }).label, facing(pause, { state: 'Paused' }).icon], ['Resume', 'play']);
  assert.equal(facing(pause, { state: 'On' }).label, 'Pause');
  assert.equal(facing(pause, {}).label, 'Pause');
  // A column of several things shows the face where any of them is named; one with no icon of its own keeps the button's.
  assert.equal(facing(pause, { state: ['Late', 'Held'] }).label, 'Resume');
  assert.equal(facing({ label: 'Go', icon: 'play', face: { field: 'done', is: ['true'], label: 'Again' } }, { done: true }).icon, 'play');
});
