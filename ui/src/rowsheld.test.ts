import assert from 'node:assert/strict';
import { test } from 'node:test';
import { answered, changing, drawnOver, NO_CHANGES, settled } from './rowsheld.ts';
import type { Row } from './table.ts';

const row = (data: Record<string, unknown>, updated: number): Row => ({ id: 'r1', number: 1, data, position: 1, created: 1, updated });
const read = row({ note: 'as it came', shelf: 'none' }, 10);

test('a cell changed is drawn as it was changed while its save is on its way, whatever is read of the row meanwhile', () => {
  const changes = changing(NO_CHANGES, 'r1', { note: 'first' }, 1);
  assert.deepEqual(drawnOver(read, changes).data, { note: 'first', shelf: 'none' });
  // Answered, and the row not yet read again: still drawn as changed.
  const saved = answered(changes, 'r1', 1, 20);
  assert.deepEqual(drawnOver(read, saved).data, { note: 'first', shelf: 'none' });
});

test('a row read as written at the save or after is drawn as read, a later writer included', () => {
  const saved = answered(changing(NO_CHANGES, 'r1', { note: 'first' }, 1), 'r1', 1, 20);
  const theirs = row({ note: 'somebody else', shelf: 'none' }, 25);
  assert.equal(drawnOver(theirs, saved), theirs);
  assert.equal(settled(saved, [theirs]).size, 0);
});

test('a reading asked before a save and answered after it does not draw the row as it was', () => {
  const saved = answered(changing(NO_CHANGES, 'r1', { note: 'first' }, 1), 'r1', 1, 20);
  const stale = row({ note: 'as it came', shelf: 'none' }, 10);
  assert.deepEqual(drawnOver(stale, saved).data.note, 'first');
  assert.equal(settled(saved, [stale]), saved);
});

test('two cells of a row changed in a moment are each drawn as changed until what is read has caught up with each', () => {
  let changes = changing(NO_CHANGES, 'r1', { note: 'first' }, 1);
  changes = changing(changes, 'r1', { shelf: 'top' }, 2);
  changes = answered(changes, 'r1', 1, 20);
  // Read after the first save and before the second: the first is caught up with, the second is still drawn over it.
  const between = row({ note: 'first', shelf: 'none' }, 20);
  assert.deepEqual(drawnOver(between, changes).data, { note: 'first', shelf: 'top' });
  changes = settled(changes, [between]);
  assert.deepEqual([...changes.get('r1')!.keys()], ['shelf']);
});

test('a cell changed again before the first save was answered shows the last change, which the first answer does not take away', () => {
  let changes = changing(NO_CHANGES, 'r1', { note: 'first' }, 1);
  changes = changing(changes, 'r1', { note: 'second' }, 2);
  changes = answered(changes, 'r1', 1, 20);
  const afterFirst = row({ note: 'first', shelf: 'none' }, 20);
  assert.equal(drawnOver(afterFirst, changes).data.note, 'second');
  changes = answered(changes, 'r1', 2, 30);
  assert.equal(drawnOver(afterFirst, changes).data.note, 'second');
  assert.equal(drawnOver(row({ note: 'second', shelf: 'none' }, 30), changes).data.note, 'second');
});

test('a row read saying what a cell was changed to is drawn as read, before the save is answered too', () => {
  const changes = changing(NO_CHANGES, 'r1', { note: 'first' }, 1);
  const caught = row({ note: 'first', shelf: 'none' }, 20);
  assert.equal(drawnOver(caught, changes), caught);
  // Not answered, it is held still: the answer says when it was written.
  assert.equal(settled(changes, [caught]), changes);
});

test('a change refused is let go, and the row is drawn as read', () => {
  const changes = answered(changing(NO_CHANGES, 'r1', { note: 'first' }, 1), 'r1', 1, null);
  assert.equal(changes.size, 0);
  assert.equal(drawnOver(read, changes), read);
});

test('a row nobody changed here is drawn as read, the same row', () => {
  const changes = changing(NO_CHANGES, 'r2', { note: 'first' }, 1);
  assert.equal(drawnOver(read, changes), read);
});
