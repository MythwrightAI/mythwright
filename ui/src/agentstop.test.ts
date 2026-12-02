import assert from 'node:assert/strict';
import { test } from 'node:test';
import { asksFirst, firstWay, stoppedSaid, waySaid } from './agentstop.ts';

test('stopping asks what becomes of what waits only where something does, the slots own way first', () => {
  assert.equal(asksFirst(0), false);
  assert.equal(asksFirst(2), true);
  assert.equal(firstWay('keep'), 'keep');
  assert.equal(firstWay('hand_on'), 'hand_on');
  assert.equal(firstWay(undefined), 'fail');
  assert.equal(firstWay('drop'), 'fail');
  assert.match(waySaid('keep', 1), /^Keep it:/);
  assert.match(waySaid('hand_on', 3), /^Hand them to another agent of its role/);
});

test('what is said once stopped says what became of each that waited', () => {
  assert.equal(stoppedSaid('maker', { queue: 'fail', failed: 0 }), 'maker has stopped.');
  assert.equal(stoppedSaid('maker', { queue: 'fail', failed: 2 }), 'maker has stopped; 2 waiting failed.');
  const handed = [
    { turn: 't1', to: 'second' },
    { turn: 't2', to: 'second' },
  ];
  assert.equal(stoppedSaid('first', { queue: 'hand_on', handed, kept: 1 }), 'first has stopped; 2 handed to second; 1 kept until it is back.');
});
