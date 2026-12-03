import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addressOf, bare, placed, tabAt, tabKey, trailOf } from './tab.ts';
import type { Known, Tab } from './tab.ts';

// What a table's lines show in its place (card 799), as tabs and addresses: what the page has read of shop's tables.
const known: Known = (project) => (project === 'shop' ? [{ name: 'build-times', store: 'local' }, { name: 'board', store: 'local' }, { name: 'analytics', store: 'local' }] : undefined);
const table: Tab = { kind: 'table', project: 'shop', name: 'build-times' };
const blueprint = placed({ kind: 'instance', id: 'in_4' }, table);
const run = placed({ kind: 'run', id: 'r_9' }, blueprint);

test('a thing shown in a table’s place is another tab than the same thing opened as itself, and says what it was shown in the place of', () => {
  assert.equal(tabKey({ kind: 'instance', id: 'in_4' }), 'instance:in_4');
  assert.equal(tabKey(blueprint), 'instance:in_4 ‹ table:shop:build-times');
  assert.equal(tabKey(run), 'run:r_9 ‹ instance:in_4 ‹ table:shop:build-times');
  assert.deepEqual(trailOf(run).map(tabKey), ['table:shop:build-times', tabKey(blueprint), tabKey(run)]);
  assert.deepEqual(bare(run), { kind: 'run', id: 'r_9' });
});

test('only a blueprint, a run, Analytics, Activity and Measurements are shown in a table’s place', () => {
  assert.deepEqual(placed({ kind: 'board', project: 'shop' }, table), { kind: 'board', project: 'shop' });
  assert.deepEqual(placed({ kind: 'activity' }, table), { kind: 'activity', from: table });
  assert.deepEqual(placed({ kind: 'metrics' }, table), { kind: 'metrics', from: table });
});

test('its address says what it was shown in the place of, the table first, and opens it so again', () => {
  const things: [Tab, string][] = [
    [blueprint, '/instance/in_4?from=/shop/build-times'],
    [run, '/run/r_9?from=/shop/build-times&from=/instance/in_4'],
    [placed({ kind: 'activity' }, table), '/activity?from=/shop/build-times'],
    [placed({ kind: 'metrics' }, { kind: 'board', project: 'shop' }), '/measurements?from=/shop/board'],
    [placed({ kind: 'analytics', project: 'shop', name: 'build-times' }, table), '/shop/analytics/build-times?from=/shop/build-times'],
  ];
  for (const [tab, address] of things) {
    assert.equal(addressOf(tab, known), address);
    const asked = tabAt(address, known);
    assert.ok(asked && 'tab' in asked, address);
    assert.equal(tabKey(asked.tab), tabKey(tab), address);
  }
});

test('a table’s Analytics has an address of its own, and a table called so is said under tables', () => {
  assert.equal(addressOf({ kind: 'analytics', project: 'shop', name: 'board' }, known), '/shop/analytics/board');
  assert.equal(addressOf({ kind: 'table', project: 'shop', name: 'analytics' }, known), '/shop/tables/analytics');
  const asked = tabAt('/shop/analytics/board', known);
  assert.deepEqual(asked && 'tab' in asked ? asked.tab : null, { kind: 'analytics', project: 'shop', name: 'board' });
});

test('which table it was shown in the place of waits for the project’s tables to be read, and what is no table is no place', () => {
  assert.deepEqual(tabAt('/instance/in_4?from=/yard/runs', known), { reads: 'yard' });
  for (const address of ['/instance/in_4?from=/nowhere/at/all/x', '/instance/in_4?from=/channels/general', '/instance/in_4?from=/shop/build-times&from=/shop/board', '/instance/in_4?from=%E0%A4%A']) {
    const lost = tabAt(address, () => []);
    assert.deepEqual(lost && 'tab' in lost ? lost.tab : lost, { kind: 'instance', id: 'in_4' }, address);
  }
  const plain = tabAt('/instance/in_4?other=1', known);
  assert.deepEqual(plain && 'tab' in plain ? plain.tab : null, { kind: 'instance', id: 'in_4' });
});
