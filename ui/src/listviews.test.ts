import assert from 'node:assert/strict';
import { test } from 'node:test';
import { removedFrom, savedIn } from './listviews.ts';
import type { View } from './table.ts';

const view = (name: string, kind = 'table'): View => ({ name, kind, by: null, saved: true });

test('a new view of a list is saved after the rest', () => {
  const views = savedIn([view('All')], { name: 'Graph', kind: 'graph' });
  assert.deepEqual(
    views.map((one) => [one.name, one.kind]),
    [
      ['All', 'table'],
      ['Graph', 'graph'],
    ],
  );
});

test('a view saved again stands where it stood, as it is now', () => {
  const views = savedIn([view('All'), view('Fills'), view('Runs')], { name: 'Fills', kind: 'list', group: 'kind' });
  assert.deepEqual(
    views.map((one) => [one.name, one.kind, one.group ?? null]),
    [
      ['All', 'table', null],
      ['Fills', 'list', 'kind'],
      ['Runs', 'table', null],
    ],
  );
});

test('a view called something else keeps its place and leaves no view of its old name', () => {
  const views = savedIn([view('All'), view('Fills')], { name: 'Tables', kind: 'table', was: 'Fills' });
  assert.deepEqual(
    views.map((one) => one.name),
    ['All', 'Tables'],
  );
  assert.equal('was' in views[1]!, false);
});

test('a view called what another is called takes its place, and two never share a name', () => {
  const views = savedIn([view('All'), view('Fills'), view('Runs')], { name: 'Runs', kind: 'graph', was: 'Fills' });
  assert.deepEqual(
    views.map((one) => [one.name, one.kind]),
    [
      ['All', 'table'],
      ['Runs', 'graph'],
    ],
  );
});

test('a view removed from a list is gone and the rest stay in order', () => {
  assert.deepEqual(
    removedFrom([view('All'), view('Fills'), view('Runs')], 'Fills').map((one) => one.name),
    ['All', 'Runs'],
  );
});
