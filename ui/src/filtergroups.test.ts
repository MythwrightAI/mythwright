import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { depthOf, groupSaid, holdsOf, isGroup, leavesOf, listOf, mapLeaves, retained, topOf } from './filtergroups.ts';
import type { Clause } from './filtergroups.ts';
import { filtered } from './filtering.ts';
import type { FilterPart } from './filtering.ts';
import type { Field, Row } from './table.ts';

// The cases the daemon is held to as well (`crates/windowed/tests/suite/grouped.rs`).
const table = JSON.parse(readFileSync(new URL('./groupcases.json', import.meta.url), 'utf8')) as {
  reader: { now: number; zone: string; me: string };
  fields: { name: string; kind: string; of: string[] }[];
  rows: (Record<string, unknown> & { id: string })[];
  cases: { of: string; filter: FilterPart[]; shows: string[] }[];
};

test('each grouped filter shows the rows its case says, case for case with the daemon', () => {
  const fields: Field[] = table.fields.map((one) => ({ ...one, required: false }));
  const rows: Row[] = table.rows.map(({ id, ...data }, nth) => ({ id, number: nth + 1, data, position: nth, created: 0, updated: 0 }));
  for (const one of table.cases) {
    const shown = filtered(rows, one.filter, fields, table.reader).map((row) => row.id);
    assert.deepEqual(shown, one.shows, one.of);
  }
});

type Rule = { field: string; ok: boolean | null };
const rule = (field: string, ok: boolean | null): Rule => ({ field, ok });

test('a group is any of or all of its parts, a part that holds nothing back left out of it', () => {
  const by = (parts: Clause<Rule>[]) => holdsOf(parts, (one) => one.ok);
  assert.equal(by([rule('a', true), rule('b', false)]), false);
  assert.equal(by([{ any: [rule('a', true), rule('b', false)] }]), true);
  assert.equal(by([{ any: [rule('a', null), rule('b', false)] }]), false, 'one left out is no reason to show every row');
  assert.equal(by([{ any: [rule('a', null)] }]), null, 'a group of none left holds nothing back');
  assert.equal(by([{ all: [] }, rule('a', true)]), true);
  assert.equal(by([]), null);
});

test('groups are read and written by their join, a builder’s lines as a list again', () => {
  const parts: Clause<Rule>[] = [rule('a', true), { any: [rule('b', true), { all: [rule('c', true)] }] }];
  assert.ok(isGroup(parts[1]!) && !isGroup(parts[0]!));
  assert.ok(!isGroup({ field: 'any', any: [] } as unknown as Clause<Rule>), 'a condition is one whatever it holds');
  assert.equal(depthOf(parts), 2);
  assert.deepEqual(leavesOf(parts).map((one) => one.field), ['a', 'b', 'c']);
  assert.deepEqual(retained(parts, (one) => one.field !== 'c'), [rule('a', true), { any: [rule('b', true)] }], 'a group left empty goes');
  assert.deepEqual(leavesOf(mapLeaves(parts, (one) => ({ ...one, ok: false }))).map((one) => one.ok), [false, false, false]);
  assert.deepEqual(topOf([{ any: [rule('a', true), rule('b', true)] }]), { join: 'any', parts: [rule('a', true), rule('b', true)] });
  assert.deepEqual(topOf(parts), { join: 'all', parts });
  assert.deepEqual(listOf('any', [rule('a', true)]), [{ any: [rule('a', true)] }]);
  assert.deepEqual(listOf('any', []), []);
  assert.deepEqual(listOf('all', parts), parts);
  assert.equal(groupSaid({ any: [rule('a', true), { all: [rule('b', true)] }] }), 'Any of 2 rules');
  assert.equal(groupSaid({ all: [rule('a', true)] }), 'All of 1 rule');
});
