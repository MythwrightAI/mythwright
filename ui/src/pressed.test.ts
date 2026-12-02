import assert from 'node:assert/strict';
import { test } from 'node:test';
import { answered, pressed, shownWith } from './pressed.ts';
import type { Presses } from './pressed.ts';

const line = (name: string, shown: boolean) => ({ field: { name }, shown });
const none: Presses = new Map();

test('a switch pressed shows what it was pressed for, whatever the view as heard of says, until the press is answered', () => {
  // Created was saved; Last edited was pressed and the tables read again before its save was answered.
  const heard = [line('created', true), line('edited', false)];
  const presses = pressed(none, 'edited', true, 2);
  assert.deepEqual(shownWith(heard, presses), [line('created', true), line('edited', true)]);
  // Answered, the view as heard of says it.
  assert.deepEqual(shownWith(heard, answered(presses, 'edited', 2)), heard);
});

test('a press refused leaves the switch as the view says it is', () => {
  const presses = answered(pressed(none, 'edited', true, 1), 'edited', 1);
  assert.equal(presses.size, 0);
  assert.deepEqual(shownWith([line('edited', false)], presses), [line('edited', false)]);
});

test('a switch pressed again before the first press was answered shows the last press, which an answer to the first does not take away', () => {
  let presses = pressed(none, 'edited', true, 1);
  presses = pressed(presses, 'edited', false, 2);
  assert.deepEqual(shownWith([line('edited', true)], presses), [line('edited', false)]);
  presses = answered(presses, 'edited', 1);
  assert.deepEqual(shownWith([line('edited', true)], presses), [line('edited', false)]);
  assert.equal(answered(presses, 'edited', 2).size, 0);
});

test('with nothing on its way the switches are the very lines handed in, and each other switch is left as it is', () => {
  const heard = [line('created', false), line('edited', false)];
  assert.equal(shownWith(heard, none), heard);
  const drawn = shownWith(heard, pressed(none, 'created', true, 1));
  assert.equal(drawn[1], heard[1]);
});
