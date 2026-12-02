import assert from 'node:assert/strict';
import { test } from 'node:test';
import { copyName, opensMenu, renamedTo, VIEW_SAYS, viewActs } from './viewmenu.ts';

test('a view offers Rename, Duplicate, Copy link, Settings and Remove, in that order', () => {
  assert.deepEqual(viewActs(2).map((act) => VIEW_SAYS[act]), ['Rename', 'Duplicate', 'Copy link', 'Settings', 'Remove']);
});

test('the last view of a table is not offered to be removed', () => {
  assert.deepEqual(viewActs(1), ['rename', 'duplicate', 'link', 'settings']);
});

test('a copy of a view is called its name and copy, numbered where that is taken in any case', () => {
  assert.equal(copyName('Board', ['Board']), 'Board copy');
  assert.equal(copyName('Board', ['Board', 'board COPY']), 'Board copy 2');
  assert.equal(copyName('Board', ['Board', 'Board copy', 'Board copy 2']), 'Board copy 3');
});

test('the menu key, or Shift and F10, opens a view\'s menu, and nothing else does', () => {
  assert.equal(opensMenu({ key: 'ContextMenu', shiftKey: false }), true);
  assert.equal(opensMenu({ key: 'F10', shiftKey: true }), true);
  assert.equal(opensMenu({ key: 'F10', shiftKey: false }), false);
  assert.equal(opensMenu({ key: 'F10', shiftKey: true, ctrlKey: true }), false);
  assert.equal(opensMenu({ key: 'Enter', shiftKey: false }), false);
});

test('a name written in a tab is kept trimmed, and nothing changes for an empty one, the same one or another view\'s', () => {
  assert.equal(renamedTo('  Sprint  ', 'Board', ['Table']), 'Sprint');
  assert.equal(renamedTo('board', 'Board', ['Table']), 'board', 'its own name in another case is a change');
  assert.equal(renamedTo('   ', 'Board', ['Table']), null);
  assert.equal(renamedTo('Board', 'Board', ['Table']), null);
  assert.equal(renamedTo('TABLE', 'Board', ['Table']), null);
});

test('a view of the reader’s own, where they may change the table, offers Share with everyone after Duplicate', () => {
  assert.deepEqual(viewActs(2, true).map((act) => VIEW_SAYS[act]), ['Rename', 'Duplicate', 'Share with everyone', 'Copy link', 'Settings', 'Remove']);
  assert.ok(!viewActs(2, false).includes('share'));
});
