import assert from 'node:assert/strict';
import { test } from 'node:test';
import { AWAKE_NODES, KEPT_AWAKE, awayOf, shownLately, withinBudget } from './awake.ts';

const open = (...keys: string[]) => new Set(keys);

test('the tab shown comes first, and the one it took the place of stays drawn behind it', () => {
  const lately = shownLately(['a'], ['b'], open('a', 'b'));
  assert.deepEqual(lately, ['b', 'a']);
  assert.deepEqual(awayOf(lately, ['b']), ['a']);
});

test('a tab shown again is shown, and so is not among those away', () => {
  const lately = shownLately(['b', 'a', 'c'], ['a'], open('a', 'b', 'c'));
  assert.deepEqual(lately, ['a', 'b', 'c']);
  assert.deepEqual(awayOf(lately, ['a']), ['b', 'c']);
});

test('no more than so many stay drawn beyond those showing, and the one shown longest ago goes first', () => {
  const was = Array.from({ length: KEPT_AWAKE + 3 }, (_, at) => `k${at}`);
  const lately = shownLately(was, ['new'], open('new', ...was));
  assert.deepEqual(awayOf(lately, ['new']), was.slice(0, KEPT_AWAKE));
  assert.deepEqual(shownLately(['a', 'b', 'c'], ['x'], open('a', 'b', 'c', 'x'), 2), ['x', 'a', 'b']);
});

test('each group showing a tab of its own counts none of the hidden', () => {
  const lately = shownLately(['a', 'b', 'c'], ['x', 'y'], open('a', 'b', 'c', 'x', 'y'), 2);
  assert.deepEqual(awayOf(lately, ['x', 'y']), ['a', 'b']);
});

test('a tab closed stays drawn no longer', () => {
  assert.deepEqual(shownLately(['a', 'b'], ['c'], open('b', 'c')), ['c', 'b']);
});

test('those hidden come to no more than the budget between them, the latest kept first', () => {
  const sizes: Record<string, number> = { a: 15_000, b: 15_000, c: 15_000 };
  assert.deepEqual(withinBudget(['a', 'b', 'c'], (key) => sizes[key]!), ['a', 'b']);
  assert.deepEqual(withinBudget(['a', 'b', 'c'], (key) => sizes[key]!, 30_000), ['a', 'b']);
  assert.deepEqual(withinBudget(['a', 'b', 'c'], (key) => sizes[key]!, 29_999), ['a']);
});

test('one that alone draws more than the budget is let go of, and those after it with it', () => {
  assert.deepEqual(withinBudget(['huge', 'small'], (key) => (key === 'huge' ? AWAKE_NODES + 1 : 10)), []);
});
