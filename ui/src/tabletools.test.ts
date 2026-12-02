import assert from 'node:assert/strict';
import { test } from 'node:test';
import { atOf, backOf, headOf, keeping, keptOf, steppedTo, toolSaid } from './tabletools.ts';

test('the panel is one list, Details, and each part it opens is headed by what its line says', () => {
  assert.equal(headOf(''), 'Details');
  assert.equal(headOf('layout'), 'Layout');
  assert.equal(headOf('properties'), 'Property visibility');
  assert.equal(headOf('filter/2'), 'Filter', 'a condition of the filter is part of Filter');
  assert.equal(headOf('edit/points/type'), 'Edit properties');
  assert.equal(headOf('archived'), 'Archived rows');
  assert.equal(headOf('nothing'), 'Details');
});

test('the way back goes one step nearer the list, and from a part to the list', () => {
  assert.equal(backOf('filter/2'), 'filter');
  assert.equal(backOf('edit/points/type'), 'edit/points');
  assert.equal(backOf('layout'), '');
  assert.equal(backOf(''), '');
});

test('where the panel is, from what was kept: a part the page has with its path, else the list', () => {
  const all = () => true;
  const noChart = (part: string) => part !== 'chart';
  assert.equal(atOf('layout', all), 'layout');
  assert.equal(atOf('chart', all), 'chart');
  assert.equal(atOf('chart', noChart), '', 'a page with no chart has no Chart part');
  assert.equal(atOf('filter', all), 'filter', 'Filter is a part of its own');
  assert.equal(atOf('sort', all), 'sort');
  assert.equal(atOf('filter/2', all), 'filter/2');
  assert.equal(atOf('edit/points/options', all), 'edit/points/options');
  assert.equal(atOf('edit//type', all), '', 'a path with an empty step is nothing');
  assert.equal(atOf('comments', all), '');
  assert.equal(atOf(undefined, all), '');
  assert.equal(atOf(2, all), '');
});

test('what the browser kept of each tab is read back, a tab of before as the part it was (Details the list, Filter and Sort Layout), and what makes no sense is left out', () => {
  const kept = JSON.stringify({ 'board:shop': { open: true, tab: 'sort' }, 'board:other': { open: true, tab: 'chart' }, 'table:shop:notes': { open: true, tab: 'details' }, 'table:shop:sorted': { open: true, at: 'sort' }, 'table:shop:stock': { open: false, at: 'chart' }, 'library:shop:docs': { open: true, at: 'pictures' }, 'table:shop:x': { open: true, at: 'filter/1' }, wrong: { open: 'yes' }, none: null });
  assert.deepEqual(keptOf(kept), {
    'board:shop': { open: true, at: 'layout' },
    'board:other': { open: true, at: 'chart' },
    'table:shop:notes': { open: true, at: '' },
    'table:shop:sorted': { open: true, at: 'sort' },
    'table:shop:stock': { open: false, at: 'chart' },
    'library:shop:docs': { open: true, at: '' },
    'table:shop:x': { open: true, at: 'filter/1' },
  });
  for (const nothing of [null, undefined, '', '{', '[]', '"open"', '3']) assert.deepEqual(keptOf(nothing), {});
});

test('a tab is kept as its panel is left, and closed on the list, or let go of, it is no longer kept', () => {
  const one = keeping({}, 'board:shop', { open: true, at: '' });
  assert.deepEqual(one, { 'board:shop': { open: true, at: '' } });
  const two = keeping(one, 'table:shop:stock', { open: false, at: 'chart' });
  assert.deepEqual(two, { 'board:shop': { open: true, at: '' }, 'table:shop:stock': { open: false, at: 'chart' } });
  assert.deepEqual(keeping(two, 'board:shop', { open: false, at: '' }), { 'table:shop:stock': { open: false, at: 'chart' } });
  assert.deepEqual(keeping(two, 'table:shop:stock', null), { 'board:shop': { open: true, at: '' } });
  assert.deepEqual(keeping({}, 'gone', null), {});
});

test('the arrows go a line at a time and stop at either end, Home and End to the first and last, from nowhere to the first or the last', () => {
  assert.equal(steppedTo('ArrowDown', 0, 4), 1);
  assert.equal(steppedTo('ArrowDown', 3, 4), 3);
  assert.equal(steppedTo('ArrowUp', 0, 4), 0);
  assert.equal(steppedTo('ArrowUp', 2, 4), 1);
  assert.equal(steppedTo('Home', 2, 4), 0);
  assert.equal(steppedTo('End', 0, 4), 3);
  assert.equal(steppedTo('ArrowDown', -1, 4), 0);
  assert.equal(steppedTo('ArrowUp', -1, 4), 3);
  assert.equal(steppedTo('ArrowLeft', 1, 4), null);
  assert.equal(steppedTo('ArrowDown', 0, 0), null);
});

test('the head button is called Tools, and says what it opens or puts away', () => {
  assert.deepEqual(toolSaid(false), { label: 'Tools', title: 'The settings of this view and table, in a panel beside it' });
  assert.deepEqual(toolSaid(true), { label: 'Tools', title: 'Put away the settings of this view and table' });
});
