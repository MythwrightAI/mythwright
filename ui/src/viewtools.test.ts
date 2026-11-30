import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Row } from './table.ts';
import { keepingView, lettingGo, rowsSought, viewsKeptOf } from './viewtools.ts';
import type { ViewsKept } from './viewtools.ts';

const ui = { only: { labels: ['ui'] }, sort: 'placed' as const };

test('each view of a tab keeps its own search and filter: a filter set on Board is not Table’s, and the reverse', () => {
  let all: ViewsKept = {};
  all = keepingView(all, 'tab1', 'shop.board.board', { chosen: ui });
  all = keepingView(all, 'tab1', 'shop.board.table', { find: 'cart' });
  assert.deepEqual(all, { tab1: { 'shop.board.board': { chosen: ui }, 'shop.board.table': { find: 'cart' } } });
  all = keepingView(all, 'tab1', 'shop.board.board', { chosen: ui, find: 'bug' });
  assert.deepEqual(all.tab1!['shop.board.board'], { chosen: ui, find: 'bug' }, 'the search beside the filter, on the same view');
  assert.deepEqual(all.tab1!['shop.board.table'], { find: 'cart' }, 'the other view untouched');
});

test('a view with nothing typed and nothing chosen is as nothing was kept, and a tab with nothing kept is left out', () => {
  const cases: [string, ViewsKept, ViewsKept][] = [
    ['nothing typed', keepingView({}, 'tab1', 'v', { find: '' }), {}],
    ['nothing at all', keepingView({}, 'tab1', 'v', null), {}],
    ['the last view cleared', keepingView({ tab1: { v: { find: 'x' } } }, 'tab1', 'v', { find: '' }), {}],
    ['one of two cleared', keepingView({ tab1: { v: { find: 'x' }, w: { find: 'y' } } }, 'tab1', 'v', null), { tab1: { w: { find: 'y' } } }],
    ['another tab untouched', keepingView({ tab2: { v: { find: 'x' } } }, 'tab1', 'v', { find: 'y' }), { tab2: { v: { find: 'x' } }, tab1: { v: { find: 'y' } } }],
  ];
  for (const [what, got, want] of cases) assert.deepEqual(got, want, what);
});

test('what the browser kept is read back, leaving out what makes no sense', () => {
  const cases: [string | null, ViewsKept][] = [
    [null, {}],
    ['not json', {}],
    ['[1,2]', {}],
    ['{"tab1":{"v":{"find":"cart"}}}', { tab1: { v: { find: 'cart' } } }],
    ['{"tab1":{"v":{"find":""}}}', {}],
    ['{"tab1":{"v":{"find":3}}}', {}],
    ['{"tab1":{"v":{"chosen":{"only":{"labels":["ui"]},"sort":"newest"}}}}', { tab1: { v: { chosen: { only: { labels: ['ui'] }, sort: 'newest' } } } }],
    ['{"tab1":{"v":{"chosen":{"only":{"labels":[1]},"sort":"sideways"}}}}', { tab1: { v: { chosen: { only: null, sort: 'placed' } } } }],
    ['{"tab1":"no"}', {}],
  ];
  for (const [saved, want] of cases) assert.deepEqual(viewsKeptOf(saved), want, String(saved));
});

test('a tab closed lets go of its views, its drawer’s and its parts’, and of no other tab’s', () => {
  const all: ViewsKept = { tab1: { v: { find: 'a' } }, 'tab1\u0000drawer': { v: { find: 'b' } }, tab10: { v: { find: 'c' } } };
  assert.deepEqual(lettingGo(all, 'tab1'), { tab10: { v: { find: 'c' } } });
  assert.equal(lettingGo(all, 'tab2'), all, 'nothing of a tab that kept nothing');
});

const row = (id: string, data: Record<string, unknown>): Row => ({ id, number: 1, data, position: 0, created: 0, updated: 0 });

test('a view’s search narrows its rows to those with every word, in any case, in their id or a field’s words, numbers or lists', () => {
  const fields = [{ name: 'title' }, { name: 'tags' }, { name: 'points' }] as never;
  const rows = [row('stock-1', { title: 'Paper cups', tags: ['kitchen'], points: 3 }), row('stock-2', { title: 'Printer ink', tags: ['office', 'ink'], points: 12 }), row('stock-3', { title: 'Cups', secret: 'paper' })];
  const ids = (typed: string) => rowsSought(rows, typed, fields).map((one) => one.id);
  const cases: [string, string[]][] = [
    ['', ['stock-1', 'stock-2', 'stock-3']],
    ['  ', ['stock-1', 'stock-2', 'stock-3']],
    ['cups', ['stock-1', 'stock-3']],
    ['PAPER cups', ['stock-1']],
    ['office', ['stock-2']],
    ['12', ['stock-2']],
    ['stock-3', ['stock-3']],
    ['nothing', []],
  ];
  for (const [typed, want] of cases) assert.deepEqual(ids(typed), want, `“${typed}”`);
});
