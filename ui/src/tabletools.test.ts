import assert from 'node:assert/strict';
import { test } from 'node:test';
import { keeping, keptOf, tabOf, tabsOf, toolSaid } from './tabletools.ts';

test('the panel beside a table has Layout, Filter and Sort, in that order, Chart after them only where the page has a chart, and Details last', () => {
  assert.deepEqual(
    tabsOf(false).map(({ name }) => name),
    ['Layout', 'Filter', 'Sort', 'Details'],
  );
  assert.deepEqual(
    tabsOf(true).map(({ name }) => name),
    ['Layout', 'Filter', 'Sort', 'Chart', 'Details'],
  );
});

test('the tab that shows is the one kept where the page has it, and Layout otherwise', () => {
  assert.equal(tabOf('filter', false), 'filter');
  assert.equal(tabOf('sort', false), 'sort');
  assert.equal(tabOf('chart', true), 'chart');
  assert.equal(tabOf('chart', false), 'layout');
  assert.equal(tabOf('details', false), 'details');
  assert.equal(tabOf('details', true), 'details');
  assert.equal(tabOf(undefined, false), 'layout');
  assert.equal(tabOf('comments', true), 'layout');
  assert.equal(tabOf(2, true), 'layout');
});

test('what the browser kept of each tab is read back, and what makes no sense is left out', () => {
  const kept = JSON.stringify({ 'board:shop': { open: true, tab: 'sort' }, 'table:shop:notes': { open: true, tab: 'details' }, 'table:shop:stock': { open: false, tab: 'filter' }, 'library:shop:docs': { open: true, tab: 'pictures' }, wrong: { open: 'yes' }, none: null });
  assert.deepEqual(keptOf(kept), {
    'board:shop': { open: true, tab: 'sort' },
    'table:shop:notes': { open: true, tab: 'details' },
    'table:shop:stock': { open: false, tab: 'filter' },
    'library:shop:docs': { open: true, tab: 'layout' },
  });
  for (const nothing of [null, undefined, '', '{', '[]', '"open"', '3']) assert.deepEqual(keptOf(nothing), {});
});

test('a tab is kept as its panel is left, and closed on Layout, or let go of, it is no longer kept', () => {
  const one = keeping({}, 'board:shop', { open: true, tab: 'filter' });
  assert.deepEqual(one, { 'board:shop': { open: true, tab: 'filter' } });
  const two = keeping(one, 'table:shop:stock', { open: false, tab: 'sort' });
  assert.deepEqual(two, { 'board:shop': { open: true, tab: 'filter' }, 'table:shop:stock': { open: false, tab: 'sort' } });
  assert.deepEqual(keeping(two, 'board:shop', { open: false, tab: 'layout' }), { 'table:shop:stock': { open: false, tab: 'sort' } });
  assert.deepEqual(keeping(two, 'table:shop:stock', null), { 'board:shop': { open: true, tab: 'filter' } });
  assert.deepEqual(keeping({}, 'gone', null), {});
});

test('the head button is called Tools, and says what it opens or puts away, with the chart where there is one', () => {
  assert.deepEqual(toolSaid(false, false), { label: 'Tools', title: 'Its layout, filter, sort and details, in a panel beside it' });
  assert.deepEqual(toolSaid(true, false), { label: 'Tools', title: 'Put away its layout, filter, sort and details' });
  assert.equal(toolSaid(false, true).title, 'Its layout, filter, sort, chart and details, in a panel beside it');
});
