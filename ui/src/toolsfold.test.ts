import assert from 'node:assert/strict';
import { test } from 'node:test';
import { DROPS, droppedOf, moreOf } from './toolsfold.ts';

const ROW = ['bold', 'italic', 'underline', 'strike', 'lines', 'numbers', 'bullets', 'quote', 'code', 'block', 'comment'];

test('the tools drop from the row end first, the kind of line after the lists, and Comment last of all', () => {
  assert.deepEqual(droppedOf(0, ROW), []);
  assert.deepEqual(droppedOf(3, ROW), ['block', 'code', 'quote']);
  assert.deepEqual(droppedOf(6, ROW), ['block', 'code', 'quote', 'bullets', 'numbers', 'lines']);
  assert.equal(DROPS.at(-1), 'comment');
  assert.deepEqual(droppedOf(99, ROW).length, ROW.length, 'no more than there are');
  assert.deepEqual(droppedOf(2, ['bold', 'comment']), ['bold', 'comment'], 'only what the row has');
});

test('"…" offers what dropped in the row\'s order, the kind of line as each kind', () => {
  assert.deepEqual(moreOf(['block', 'code', 'quote'], ROW, ['text', 'h1']), ['quote', 'code', 'block']);
  assert.deepEqual(moreOf(['lines', 'strike', 'comment'], ROW, ['text', 'h1', 'h2', 'h3']), ['strike', 'text', 'h1', 'h2', 'h3', 'comment']);
});
