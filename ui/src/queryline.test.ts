import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placeOf, qualified, unreadSaid, withRead } from './queryline.ts';

test('a line is read as a filter where it says a qualifier, and is words to search for otherwise', () => {
  for (const line of ['is:open', 'label:bug cart', 'a cart -label:ops', 'assignee:@me', 'no:assignee', 'due:<2026-12-31']) assert.equal(qualified(line), true, line);
  for (const line of ['a cart', 'at 10:30', 'http://example', ':bug', 'cart -']) assert.equal(qualified(line), false, line);
});

test("a view's place says which table and view the daemon reads a line against", () => {
  assert.deepEqual(placeOf('shop.board.board'), { project: 'shop', table: 'board', view: 'board' });
  assert.deepEqual(placeOf('shop.notes.by v.2'), { project: 'shop', table: 'notes', view: 'by v.2' });
  assert.equal(placeOf('shop.board'), null);
});

test("what a line read is held after the view's filter, each condition once", () => {
  const open = { field: 'status', is: 'none', value: ['done'] };
  const ui = { field: 'labels', is: 'any', value: ['ui'] };
  assert.deepEqual(withRead([open], [open, ui]), [open, ui]);
  assert.deepEqual(withRead([], [ui]), [ui]);
  assert.equal(unreadSaid([{ said: 'flavour:mint', why: 'this table has no column `flavour`' }]), 'flavour:mint: this table has no column `flavour`');
  assert.equal(unreadSaid([]), '');
});
