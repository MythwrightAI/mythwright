import assert from 'node:assert/strict';
import { test } from 'node:test';
import { facesOf } from './faced.ts';
import { presentOn } from './present.ts';

test('a card assigned to somebody always has their face first, whether or not anybody said anything', () => {
  assert.deepEqual(facesOf('agent:builder', 'builder', []), [{ actor: 'agent:builder', name: 'builder', assignee: true, marks: 'assignee' }]);
  assert.deepEqual(facesOf(null, '', []), [], 'nobody assigned and nobody here: no faces');
});

test('whoever else is here joins the assignee, who is counted once and marked as both', () => {
  const here = presentOn([{ actor: 'user:1', who: 'Ada' }, { actor: 'agent:builder', who: 'builder' }], [], ['scout']);
  const faces = facesOf('agent:builder', 'builder', here);
  assert.deepEqual(
    faces.map((one) => [one.actor, one.marks]),
    [
      ['agent:builder', 'assignee · said something'],
      ['user:1', 'said something'],
      ['agent:scout', 'answering now'],
    ],
  );
  assert.deepEqual(facesOf(null, '', here).map((one) => one.actor), ['user:1', 'agent:builder', 'agent:scout']);
});
