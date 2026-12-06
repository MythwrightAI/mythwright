import assert from 'node:assert/strict';
import { test } from 'node:test';
import { openedRow } from './rowfound.ts';

test("the row a drawer is open on is its table's where the drawer is that table's row, and nobody's otherwise", () => {
  assert.equal(openedRow({ tab: { kind: 'table', project: 'shop', name: 'runs' }, row: 'shop-runs-7' }, 'shop', 'runs'), 'shop-runs-7');
  assert.equal(openedRow({ tab: { kind: 'table', project: 'shop', name: 'runs' }, row: 'shop-runs-7' }, 'shop', 'notes'), null);
  assert.equal(openedRow({ tab: { kind: 'table', project: 'shop', name: 'runs' } }, 'shop', 'runs'), null);
  assert.equal(openedRow(undefined, 'shop', 'runs'), null);
});
