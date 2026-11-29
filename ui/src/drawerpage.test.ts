import assert from 'node:assert/strict';
import { test } from 'node:test';
import { opensOut } from './drawerpage.ts';
import { tabKey } from './tab.ts';

const board = { kind: 'board', project: 'shop' } as const;

test('what has a page of its own is offered in a tab where another tab is showing', () => {
  assert.equal(opensOut({ tab: board, card: 'shop-1' }, tabKey({ kind: 'inbox', id: 'line-1' })), true);
  assert.equal(opensOut({ tab: { kind: 'table', project: 'shop', name: 'runs' }, row: 'r1' }, tabKey({ kind: 'activity' })), true);
  assert.equal(opensOut({ tab: { kind: 'instance', id: 'i-1' } }, tabKey({ kind: 'activity' })), true);
});

test('what has no page of its own is not offered in a tab', () => {
  assert.equal(opensOut(undefined, tabKey({ kind: 'activity' })), false);
});

test('a card opened on its own board is not offered there again: that page is the one showing', () => {
  assert.equal(opensOut({ tab: board, card: 'shop-1' }, tabKey(board)), false);
  assert.equal(opensOut({ tab: { kind: 'table', project: 'shop', name: 'runs' }, row: 'r1' }, tabKey({ kind: 'table', project: 'shop', name: 'runs' })), false);
});
