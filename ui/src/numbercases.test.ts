import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { figure } from './figures.ts';
import { passes, testOf } from './filtering.ts';
import { sorted } from './table.ts';
import type { Field, Row } from './table.ts';

const table = JSON.parse(readFileSync(new URL('./numbercases.json', import.meta.url), 'utf8'));
const points: Field = { name: 'points', kind: 'number', of: [], required: false };
const rows: Row[] = table.rows.map((cell: unknown, at: number) => ({ id: `r-${at + 1}`, number: at + 1, data: { points: cell }, position: at, created: 0, updated: 0 }));
const numbered = (some: Row[]) => some.map((row) => row.number);

test('text that reads as a number is text to filters, sorts and figures alike, as the daemon has it', () => {
  for (const [is, value, shows] of table.filters) {
    const held = testOf(points, { field: 'points', is, value }, { now: 0, zone: 'UTC', me: 'user:ada' });
    assert.ok(held, is);
    assert.deepEqual(numbered(rows.filter((row) => passes(points, held, row.data.points))), shows, `${is} ${value}`);
  }
  for (const [way, order] of table.sorts) assert.deepEqual(numbered(sorted(rows, [points], { field: 'points', down: way === 'down' })), order, way);
  for (const [which, came] of table.figures) assert.equal(figure(rows, points, which), came, which);
});
