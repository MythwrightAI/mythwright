import assert from 'node:assert/strict';
import { test } from 'node:test';
import { decidedAs, saidOf } from './behaving.ts';

test('what a blueprint says of itself is said a part a label, leaving out what it says nothing of', () => {
  const said = saidOf({
    name: 'std/flags',
    version: '3',
    takes: [
      { name: 'project', kind: 'text', sentence: 'The project whose flags these are.' },
      { name: 'looks_at', kind: 'text', default: '09:00 UTC', sentence: 'When each day it looks.' },
      { name: 'seats', kind: 'number', default: 3 },
      { name: 'agent', kind: 'text', default: '' },
    ],
    hears: [
      { on: 'instance.active', scope: 'own' },
      { on: 'record.*', where: { project: 'shop', collection: 'flags' } },
      { at: '09:00 UTC' },
    ],
    does: ['rows.read', 'flag.set'],
    ends: ['done'],
    one_at_a_time: true,
  });
  assert.deepEqual(said, [
    {
      label: 'Takes',
      lines: ['project (text): The project whose flags these are.', 'looks_at (text, unless said 09:00 UTC): When each day it looks.', 'seats (number, unless said 3)', 'agent (text, empty unless said)'],
    },
    { label: 'Begun for', lines: ['instance.active (its own)', 'record.* where project shop, collection flags', 'each day at 09:00 UTC'] },
    { label: 'May do', lines: ['rows.read, flag.set'] },
    { label: 'Ends with', lines: ['done'] },
    { label: 'How it runs', lines: ['Its runs take turns, one after another.'] },
  ]);
});

test('a blueprint that says only its name and version has nothing more said of it', () => {
  assert.deepEqual(saidOf({ name: 'council', version: '4a1c' }), []);
});

test('a step says the action a blueprint decided it as, and a text step says none', () => {
  assert.equal(decidedAs({ decided: { do: 'agent.task' } }), 'agent.task');
  assert.equal(decidedAs({ decided: null }), '');
  assert.equal(decidedAs({}), '');
});
