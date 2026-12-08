import assert from 'node:assert/strict';
import { test } from 'node:test';
import { finds, moved, picked } from './pinpick.ts';

const one = (name: string, space: string | null) => ({ id: name, name, space });
const all = [one('zeta', 'shop'), one('yard', 'shop'), one('atlas-talk', 'studio'), one('drafts', 'studio'), one('orders', 'shop')];
const names = (list: { name: string }[]) => list.map((channel) => channel.name);

test("the side panel's workspace's channels come first, by name, and the rest after them, each once", () => {
  const { here, rest } = picked(all, '', 'shop');
  assert.deepEqual(names(here), ['orders', 'yard', 'zeta']);
  assert.deepEqual(names(rest), ['atlas-talk', 'drafts']);
});

test('with the side panel of no one workspace, every channel is one run by name', () => {
  const { here, rest } = picked(all, '', null);
  assert.deepEqual(names(here), ['atlas-talk', 'drafts', 'orders', 'yard', 'zeta']);
  assert.deepEqual(rest, []);
});

test('what is typed narrows both runs by name, in any case, with or without its #', () => {
  assert.deepEqual(picked(all, 'A', 'shop'), { here: [one('yard', 'shop'), one('zeta', 'shop')], rest: [one('atlas-talk', 'studio'), one('drafts', 'studio')] });
  assert.deepEqual(names(picked(all, '#dra', 'shop').rest), ['drafts']);
  assert.deepEqual(picked(all, 'nothing', 'shop'), { here: [], rest: [] });
  assert.equal(finds('design-review', '  review '), true);
  assert.equal(finds('design-review', ''), true);
});

test('the keys move a line at a time and stop at the ends, Left and Right choose for me or for everyone where the line has it', () => {
  const shares = (line: number) => line !== 1;
  assert.deepEqual(moved('ArrowDown', { line: 0, everyone: true }, 3, shares), { line: 1, everyone: false }, 'a line not shared for everyone is pinned for me');
  assert.deepEqual(moved('ArrowDown', { line: 2, everyone: false }, 3, shares), { line: 2, everyone: false });
  assert.deepEqual(moved('ArrowUp', { line: 0, everyone: false }, 3, shares), { line: 0, everyone: false });
  assert.equal(moved('End', { line: 0, everyone: true }, 3, shares), null, 'Home and End are the box\'s');
  assert.deepEqual(moved('ArrowRight', { line: 0, everyone: false }, 3, shares), { line: 0, everyone: true });
  assert.deepEqual(moved('ArrowRight', { line: 1, everyone: false }, 3, shares), { line: 1, everyone: false });
  assert.deepEqual(moved('ArrowLeft', { line: 0, everyone: true }, 3, shares), { line: 0, everyone: false });
  assert.equal(moved('Enter', { line: 0, everyone: false }, 3, shares), null);
  assert.equal(moved('ArrowDown', { line: 0, everyone: false }, 0, shares), null);
});
