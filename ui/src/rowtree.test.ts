import assert from 'node:assert/strict';
import { test } from 'node:test';
import { depthsOf } from './rowtree.ts';
import type { Row } from './table.ts';

const row = (id: string, under: string | null = null): Row => ({ id, number: 0, data: { under }, position: 0, created: 0, updated: 0 });
const under = (one: Row) => (typeof one.data.under === 'string' ? one.data.under : null);
const depths = (shown: Row[], all: Row[] = shown) => Object.fromEntries(depthsOf(shown, all, under));

const a = row('a');
const b = row('b', 'a');
const c = row('c', 'b');
const d = row('d', 'a');

test('each row is set in by how deep it is under the rows shown, and a root not at all', () => {
  assert.deepEqual(depths([a, b, c, d]), { b: 1, c: 2, d: 1 });
});

test('a row whose row above is not shown is set in under the nearest above that is', () => {
  assert.deepEqual(depths([a, c, d], [a, b, c, d]), { c: 1, d: 1 });
  assert.deepEqual(depths([c, d], [a, b, c, d]), {});
});

test('what a row is under that is nowhere, or a loop, leaves it at a root', () => {
  assert.deepEqual(depths([row('x', 'gone')]), {});
  const p = row('p', 'q');
  const q = row('q', 'p');
  const depth = depths([p, q]);
  assert.ok(Object.values(depth).every((n) => n <= 1), JSON.stringify(depth));
});
