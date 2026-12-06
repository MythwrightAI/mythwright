import assert from 'node:assert/strict';
import { test } from 'node:test';
import { viewLinesOf, viewsAreLines } from './viewlines.ts';
import type { View } from './table.ts';

const view = (name: string, kind = 'table', more: Partial<View> = {}): View => ({ name, kind, by: null, ...more });

test('a table unfolds into the views its page offers, in its order, each read in itself', () => {
  const lines = viewLinesOf({ name: 'build-times', views: [view('All builds'), view('Failed', 'list'), view('By day', 'calendar')] }, 'table', false);
  assert.deepEqual(
    lines.map((one) => [one.label, one.read, one.kind]),
    [
      ['All builds', 'All builds', 'table'],
      ['Failed', 'Failed', 'list'],
      ['By day', 'By day', 'calendar'],
    ],
  );
  assert.equal(viewsAreLines(lines), true);
});

test('a table that keeps no view everybody sees has its own look first, read as every row, before the reader own', () => {
  const lines = viewLinesOf({ name: 'notes', views: [view('mine', 'list', { visibility: 'private' })] }, 'table', false);
  assert.deepEqual(
    lines.map((one) => [one.label, one.read, one.own]),
    [
      ['Notes', null, false],
      ['Mine', 'mine', true],
    ],
  );
});

test('a table with one view has its rows straight under it, as Notion lists a database with one view', () => {
  const alone = viewLinesOf({ name: 'notes', views: [] }, 'board', false);
  assert.deepEqual(alone, [{ name: 'notes', label: 'Notes', read: null, sorts: [], kind: 'board', own: false }]);
  assert.equal(viewsAreLines(alone), false);
  assert.equal(viewsAreLines(viewLinesOf({ name: 'notes', views: [view('everything')] }, 'table', false)), false);
});

test('a view is read in its own sorts', () => {
  const [slowest] = viewLinesOf({ name: 'builds', views: [view('Slowest', 'table', { sorts: [{ field: 'seconds', down: true }] })] }, 'table', false);
  assert.deepEqual(slowest!.sorts, [{ field: 'seconds', down: true }]);
});

test('an order is a line only where orders are offered', () => {
  const views = [view('all'), view('steps', 'order')];
  assert.deepEqual(viewLinesOf({ name: 't', views }, 'table', false).map((one) => one.name), ['all']);
  assert.deepEqual(viewLinesOf({ name: 't', views }, 'table', true).map((one) => one.name), ['all', 'steps']);
});
