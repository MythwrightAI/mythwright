import assert from 'node:assert/strict';
import { test } from 'node:test';
import { RAIL, searchKeys, shown, tabAfter } from './shortcuts.ts';

// Which key does what is the keymap's now, with its cases (`commands.test.ts`).

test('a key is written as it is on the keyboard in front of the reader', () => {
  assert.equal(shown('Mod', false), 'Ctrl');
  assert.equal(shown('Mod', true), '⌘');
  assert.equal(shown('Alt', true), '⌥');
  assert.equal(shown('Enter', true), 'Enter');
});

test('the rail keeps the numbers its views had before Topics was given the next', () => {
  assert.deepEqual([...RAIL], ['channels', 'topics', 'resources', 'inbox', 'search', 'extensions']);
});

test('the tabs go round: after the last is the first, and before the first is the last', () => {
  const tabs = ['start', 'channel', 'board'];
  assert.equal(tabAfter(tabs, 'start', 1), 'channel');
  assert.equal(tabAfter(tabs, 'board', 1), 'start');
  assert.equal(tabAfter(tabs, 'start', -1), 'board');
  assert.equal(tabAfter(['start'], 'start', 1), null, 'with one tab there is nowhere to turn to');
  assert.equal(tabAfter(tabs, 'gone', 1), 'start');
});

test('the rail says the keys that open the search of everything, as the keyboard in front of the reader has them', () => {
  assert.equal(searchKeys(false), 'Ctrl K · Ctrl Shift F');
  assert.equal(searchKeys(true), '⌘ K · ⌘ Shift F');
});
