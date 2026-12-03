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

test('only a blueprint, a run, Analytics, Activity, Measurements and the Pipelines page are shown in a table’s place', () => {
  assert.deepEqual(placed({ kind: 'board', project: 'shop' }, table), { kind: 'board', project: 'shop' });
  assert.deepEqual(placed({ kind: 'environments', project: 'shop' }, table), { kind: 'environments', project: 'shop' });
  assert.deepEqual(placed({ kind: 'pipelines', project: 'shop' }, table), { kind: 'pipelines', project: 'shop', from: table });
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

test('Activity and Measurements say the project they are narrowed to, in a tab of their own and in a table’s place, and are opened so again', () => {
  const things: [Tab, string, string][] = [
    [{ kind: 'activity' }, 'shop', '/activity?project=shop'],
    [{ kind: 'metrics' }, 'shop', '/measurements?project=shop'],
    [placed({ kind: 'activity' }, table), 'shop', '/activity?from=/shop/build-times&project=shop'],
    [placed({ kind: 'metrics' }, table), 'a b', '/measurements?from=/shop/build-times&project=a%20b'],
  ];
  for (const [tab, project, address] of things) {
    assert.equal(addressOf(tab, known, { project }), address);
    const asked = tabAt(address, known);
    assert.ok(asked && 'tab' in asked, address);
    assert.equal(tabKey(asked.tab), tabKey(tab), address);
    assert.equal(asked.shown.project, project, address);
  }
  // Nothing else is narrowed so: what it says is not said, and not read.
  assert.equal(addressOf(blueprint, known, { project: 'shop' }), '/instance/in_4?from=/shop/build-times');
  assert.equal(addressOf({ kind: 'settings' }, known, { project: 'shop' }), '/settings');
  const other = tabAt('/settings?project=shop', known);
  assert.deepEqual(other && 'tab' in other ? other.shown : null, {});
  // Narrowed to nothing, or to what cannot be read, is not narrowed.
  for (const address of ['/activity', '/activity?project=', '/activity?project=%E0%A4%A']) {
    const plain = tabAt(address, known);
    assert.deepEqual(plain && 'tab' in plain ? plain.shown : null, {}, address);
  }
});

test('the Pipelines page of a pipeline that fills a table is shown in its place at that pipeline, and a run from it goes on along the path', () => {
  const pipelines = placed({ kind: 'pipelines', project: 'shop', at: 'Build times' }, table);
  const round = placed({ kind: 'run', id: 'r_7' }, pipelines);
  // Which pipeline it is at is no part of what it is known by.
  assert.equal(tabKey(pipelines), 'pipelines:shop ‹ table:shop:build-times');
  assert.equal(tabKey(round), 'run:r_7 ‹ pipelines:shop ‹ table:shop:build-times');
  assert.equal(addressOf(pipelines, known, { part: 'Build times' }), '/shop/pipelines?from=/shop/build-times#Build%20times');
  assert.equal(addressOf(round, known), '/run/r_7?from=/shop/build-times&from=/shop/pipelines');
  const at = tabAt('/shop/pipelines?from=/shop/build-times#Build%20times', known);
  assert.ok(at && 'tab' in at);
  assert.equal(tabKey(at.tab), tabKey(pipelines));
  assert.equal(at.shown.part, 'Build times');
  const again = tabAt('/run/r_7?from=/shop/build-times&from=/shop/pipelines', known);
  assert.ok(again && 'tab' in again);
  assert.equal(tabKey(again.tab), tabKey(round));
  // Opened as itself, it is the page it always was, at its pipeline where one is said.
  assert.equal(addressOf({ kind: 'pipelines', project: 'shop' }, known), '/shop/pipelines');
  assert.deepEqual(bare(pipelines), { kind: 'pipelines', project: 'shop', at: 'Build times' });
});
