import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Binding } from './commands.ts';
import { keysOf, startedOf } from './startscreen.ts';

const handed = {
  path: 'start/screen.toml',
  project: 'app',
  standing: 'own',
  why: null,
  version: 'ab12',
  screen: {
    header: { mark: false, title: 'Bench', words: 'Nothing is open.' },
    sections: [
      { kind: 'buttons', title: 'Go', buttons: [{ command: 'tab.new', label: null }, { command: 'start.open', label: 'Start' }] },
      { kind: 'recent', title: 'Recent', count: 3 },
      { kind: 'pinned', title: null, count: 4 },
      { kind: 'setup', title: 'Setup Guide' },
    ],
  },
};

test('a start screen handed is read as it was said', () => {
  const read = startedOf(handed)!;
  assert.equal(read.standing, 'own');
  assert.deepEqual(read.screen.header, { mark: false, title: 'Bench', words: 'Nothing is open.' });
  assert.deepEqual(read.screen.sections, [
    { kind: 'buttons', title: 'Go', buttons: [{ command: 'tab.new', label: null }, { command: 'start.open', label: 'Start' }] },
    { kind: 'recent', title: 'Recent', count: 3 },
    { kind: 'pinned', title: null, count: 4 },
    { kind: 'setup', title: 'Setup Guide' },
  ]);
});

test('a section of a kind this client does not draw is left out, a button with no command too, and a count that is no count is six', () => {
  const read = startedOf({
    ...handed,
    screen: { header: null, sections: [{ kind: 'weather' }, { kind: 'buttons', buttons: [{ label: 'x' }, { command: 'tab.new' }] }, { kind: 'recent', count: -1 }, 7] },
  })!;
  assert.deepEqual(read.screen.header, { mark: true, title: null, words: null });
  assert.deepEqual(read.screen.sections, [
    { kind: 'buttons', title: null, buttons: [{ command: 'tab.new', label: null }] },
    { kind: 'recent', title: null, count: 6 },
  ]);
});

test('a screen refused says why, and what is no screen is nothing', () => {
  assert.equal(startedOf({ ...handed, standing: 'refused', why: 'it is not TOML' })!.why, 'it is not TOML');
  for (const nothing of [null, 4, 'screen', {}, { screen: {} }, { screen: { sections: 'x' } }]) assert.equal(startedOf(nothing), null);
});

test('a button shows the keys its command is bound to wherever the keyboard is, else the first it is bound to, else none', () => {
  const bind = (context: Binding['context'], keys: string): Binding => ({ keys, command: 'x', context, layer: 'client' });
  assert.equal(keysOf([bind('board', 'n'), bind('anywhere', 'mod+k')]), 'mod+k');
  assert.equal(keysOf([bind('board', 'n'), bind('table', 'm')]), 'n');
  assert.equal(keysOf([]), null);
});
