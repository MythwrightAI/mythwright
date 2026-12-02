import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { filterOf, filtered, offeredFor, passes, span, testOf, todayIn } from './filtering.ts';
import type { Condition } from './filtering.ts';
import { movedTo, orderOf, sortsOf, sortsSaid } from './viewfilter.ts';
import { sorted } from './table.ts';
import type { Field, Row } from './table.ts';

// The cases the daemon is held to as well (`crates/windowed/tests/suite/filtered.rs`).
type Case = Record<string, unknown> & { of: string };
const table = JSON.parse(readFileSync(new URL('./filtercases.json', import.meta.url), 'utf8')) as { reader: { now: number; zone: string; me: string }; today: Case[]; span: Case[]; shows: Case[] };

test('the day it is is the reader’s own, case for case with the daemon', () => {
  for (const one of table.today) assert.equal(todayIn(one.now as number, one.zone as string), one.today, one.of);
});

test('a day said by a word comes to the days the table says, case for case with the daemon', () => {
  for (const one of table.span) assert.deepEqual(span(one.said as string, one.today as string), one.is, one.of);
});

test('each condition shows what its case says, case for case with the daemon', () => {
  for (const one of table.shows) {
    const field = { kind: one.kind as string, stamp: one.stamp === true };
    const reader = { now: (one.now as number | undefined) ?? table.reader.now, zone: (one.zone as string | undefined) ?? table.reader.zone, me: table.reader.me };
    const condition: Condition = { field: 'cell', is: one.is as string, ...('value' in one ? { value: one.value } : {}) };
    const test = testOf(field, condition, reader);
    const shown = test === null || passes(field, test, one.cell ?? null);
    assert.equal(shown, one.shows, one.of);
  }
});

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const row = (number: number, data: Record<string, unknown>, more: Partial<Row> = {}): Row => ({ id: `t-${number}`, number, data, position: number, created: 0, updated: 0, ...more });

test('a view is filtered by every condition at once, and one of a column that is gone holds nothing back', () => {
  const fields = [field('title', 'text'), field('points', 'number'), field('due', 'date')];
  const rows = [row(1, { title: 'Paint the door', points: 3, due: '2026-12-01' }), row(2, { title: 'Paint the wall', points: 8, due: '2026-11-20' }), row(3, { title: 'Fix the tap', points: 5 })];
  const reader = { now: table.reader.now, zone: 'UTC', me: 'user:ada' };
  const ids = (conditions: Condition[]) => filtered(rows, conditions, fields, reader).map((one) => one.number);
  assert.deepEqual(ids([]), [1, 2, 3]);
  assert.deepEqual(ids([{ field: 'title', is: 'contains', value: 'paint' }]), [1, 2]);
  assert.deepEqual(ids([{ field: 'title', is: 'contains', value: 'paint' }, { field: 'points', is: 'lt', value: 5 }]), [1]);
  assert.deepEqual(ids([{ field: 'due', is: 'is', value: 'today' }]), [1], 'builds only from today');
  assert.deepEqual(ids([{ field: 'gone', is: 'contains', value: 'x' }]), [1, 2, 3]);
  assert.deepEqual(ids([{ field: 'title', is: 'contains', value: '' }]), [1, 2, 3], 'a filter not yet filled in holds nothing back');
});

test('what a view was held to before reads as conditions beside its filter', () => {
  const fields = [field('labels', 'list'), field('title', 'text')];
  assert.deepEqual(filterOf({ only: { labels: ['ui'], edited: ['hour', 'day'] }, filter: [{ field: 'title', is: 'contains', value: 'x' }] }, fields), [
    { field: 'title', is: 'contains', value: 'x' },
    { field: 'labels', is: 'any', value: ['ui'] },
    { field: 'edited', is: 'since', value: 'day' },
  ]);
});

test('each kind is offered its conditions from the table, the first what a new filter starts with', () => {
  assert.deepEqual(offeredFor('text').map((one) => one.is), ['contains', 'lacks', 'is', 'is_not', 'empty', 'filled']);
  assert.deepEqual(offeredFor('date').map((one) => one.is), ['is', 'before', 'after', 'on_or_before', 'on_or_after', 'empty', 'filled']);
  assert.deepEqual(offeredFor('flag').map((one) => one.is), ['checked', 'unchecked']);
  assert.deepEqual(offeredFor('time').at(-1)?.is, 'since');
  assert.deepEqual(offeredFor('nothing'), []);
});

test('a board’s order from before reads as the columns it comes to, and back', () => {
  assert.deepEqual(sortsOf({ sort: 'newest' }), [{ field: 'created', down: true }]);
  assert.deepEqual(sortsOf({ sort: 'placed' }), []);
  assert.deepEqual(sortsOf({ sort: 'due', sorts: [{ field: 'points', down: true }] }), [{ field: 'points', down: true }], 'what it says now stands over it');
  assert.equal(orderOf([{ field: 'due', down: false }]), 'due');
  assert.equal(orderOf([]), 'placed');
  assert.equal(orderOf([{ field: 'due', down: true }]), null);
  assert.equal(sortsSaid([{ field: 'due', down: false }, { field: 'points', down: true }]), 'due,-points');
});

test('rows alike in one sort are sorted by the next, each its own way, what says nothing last either way', () => {
  const fields = [field('title', 'text'), field('points', 'number'), field('state', 'choice', ['queued', 'passed', 'failed'])];
  const rows = [row(1, { title: 'A', points: 5, state: 'passed' }), row(2, { title: 'B', points: 1, state: 'failed' }), row(3, { title: 'C', points: 8, state: 'passed' }), row(4, { title: 'D', state: 'queued' }), row(5, { title: 'E', points: 3 })];
  const titles = (sorts: { field: string; down: boolean }[]) => sorted(rows, fields, sorts).map((one) => one.data.title);
  assert.deepEqual(titles([{ field: 'state', down: false }, { field: 'points', down: true }]), ['D', 'C', 'A', 'B', 'E']);
  assert.deepEqual(titles([{ field: 'state', down: true }, { field: 'points', down: true }]), ['B', 'C', 'A', 'D', 'E']);
  assert.deepEqual(titles([{ field: 'points', down: true }, { field: 'gone', down: false }]), ['C', 'A', 'E', 'B', 'D'], 'a column that is gone sorts nothing');
  assert.deepEqual(titles([]), ['A', 'B', 'C', 'D', 'E']);
});

test('a sort carried or moved by the arrows stands where it was put', () => {
  const sorts = [{ field: 'a', down: false }, { field: 'b', down: true }, { field: 'c', down: false }];
  assert.deepEqual(movedTo(sorts, 2, 0).map((one) => one.field), ['c', 'a', 'b']);
  assert.deepEqual(movedTo(sorts, 0, 1).map((one) => one.field), ['b', 'a', 'c']);
  assert.deepEqual(movedTo(sorts, 1, 9).map((one) => one.field), ['a', 'c', 'b']);
});
