import assert from 'node:assert/strict';
import { test } from 'node:test';
import { makeOffered } from './designmade.ts';

test('Make one is offered to whoever may write the page and run blueprints', () => {
  assert.deepEqual(makeOffered(['blueprints'], true), { may: true });
  assert.deepEqual(makeOffered(['blueprints:run'], true), { may: true });
});

test('whoever may not is told why in one sentence, and offered nothing', () => {
  const reader = makeOffered(['blueprints'], false);
  assert.equal(reader.may, false);
  assert.ok(!reader.may && reader.said === 'Only someone who may write this page makes its project a design library.');
  const unrun = makeOffered(['pages', 'files'], true);
  assert.ok(!unrun.may && unrun.said === 'Making one takes running blueprints (`blueprints:run`), which you have not: ask whoever manages the factory.');
});
