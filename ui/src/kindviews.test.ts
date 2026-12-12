import assert from 'node:assert/strict';
import { test } from 'node:test';
import { heldTo, kindView, kindViews, parentsOfKind, plural } from './kindviews.ts';
import type { Row, View } from './table.ts';

const kind = (number: number, data: Record<string, unknown>): Row => ({ id: `shop-kinds-${number}`, number, data, position: number, created: 0, updated: 0 });
const KINDS = [kind(1, { title: 'Feature' }), kind(2, { title: 'Task', parents: ['shop-kinds-1', 'shop-kinds-3'] }), kind(3, { title: 'Bug', parents: [] }), kind(4, { title: 'Story' })];
const view = (name: string, more: Partial<View> = {}): View => ({ name, kind: 'board', by: 'status', ...more });

test('a type is called in the plural as a board of them', () => {
  assert.deepEqual(['Feature', 'Bug', 'Story', 'Day', 'Fix', 'Batch', 'Bus'].map(plural), ['Features', 'Bugs', 'Stories', 'Days', 'Fixes', 'Batches', 'Buses']);
});

test('a view held to one type alone is that type’s board, and one held to more or to anything else is none', () => {
  assert.equal(heldTo({ filter: [{ field: 'kind', is: 'any', value: ['shop-kinds-1'] }] }), 'shop-kinds-1');
  assert.equal(heldTo({ filter: [{ field: 'kind', is: 'any', value: ['shop-kinds-1', 'shop-kinds-2'] }] }), null);
  assert.equal(heldTo({ filter: [{ field: 'kind', is: 'none', value: ['shop-kinds-1'] }] }), null);
  assert.equal(heldTo({ filter: [{ field: 'kind', is: 'any', value: ['shop-kinds-1'] }, { field: 'labels', is: 'any', value: ['x'] }] }), null);
  assert.equal(heldTo({ filter: null }), null);
  assert.deepEqual(parentsOfKind(KINDS[1]!), ['shop-kinds-1', 'shop-kinds-3']);
  assert.deepEqual(parentsOfKind(KINDS[0]!), []);
});

test('each type is offered as a board of its own, gathered by parent where it may be part of others, and opened where it has one', () => {
  const views = [view('Board'), view('Bugs', { filter: [{ field: 'kind', is: 'any', value: ['shop-kinds-3'] }] })];
  const offered = kindViews(KINDS, views, true);
  assert.deepEqual(
    offered.map((one) => [one.name, one.existing, one.grouped]),
    [
      ['Features', null, false],
      ['Tasks', null, true],
      ['Bugs', 'Bugs', false],
      ['Stories', null, false],
    ],
  );
  // A board whose cards are part of nothing is gathered by nothing.
  assert.equal(kindViews(KINDS, views, false)[1]!.grouped, false);
  assert.deepEqual(kindView(offered[1]!, ['Board', 'tasks']), { name: 'Tasks 2', kind: 'board', filter: [{ field: 'kind', is: 'any', value: ['shop-kinds-2'] }], group: 'part_of' });
  assert.equal(kindView(offered[0]!, ['Board']).group, null);
});
