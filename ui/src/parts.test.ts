import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HOWS, changedOf, changesParts, internalFirst, makesSaid, meetsSaid, waitingOf } from './parts.ts';
import type { Makes, Parts } from './parts.ts';

const all: Parts = {
  workspace: 'given',
  space: 'ws',
  application: 'app',
  internal: 'notes',
  gives: true,
  parts: [
    { path: 'prompts/turn.md', kind: 'prompt', standing: 'waiting', card: 'app-1', conflicts: 0 },
    { path: 'blueprints/std/told.js', kind: 'blueprint', standing: 'shipped' },
    { path: 'prompts/card.md', kind: 'prompt', standing: 'own' },
    { path: 'blueprints/std/docs.js', kind: 'blueprint', standing: 'waiting', card: 'app-2', conflicts: 2 },
    { path: 'themes/grid-iron.json', kind: 'theme', standing: 'gone' },
  ],
};

test('the parts that wait are listed by their paths, and what was changed is counted without what ships or is gone', () => {
  assert.deepEqual(waitingOf(all).map((part) => part.path), ['blueprints/std/docs.js', 'prompts/turn.md']);
  assert.deepEqual(waitingOf(null), []);
  assert.equal(changedOf(all), 3);
});

test('a waiting part says whether its merge is clean or how many places both changed', () => {
  assert.equal(meetsSaid({ path: 'a', kind: 'prompt', standing: 'waiting', conflicts: 0 }), 'the merge is clean');
  assert.equal(meetsSaid({ path: 'a', kind: 'prompt', standing: 'waiting', conflicts: 1 }), 'both changed one place');
  assert.equal(meetsSaid({ path: 'a', kind: 'prompt', standing: 'waiting', conflicts: 3 }), 'both changed 3 places');
});

test('four answers are offered, in the order a person weighs them, and what the parts are follows what the daemon says of them', () => {
  assert.deepEqual(HOWS.map(([how]) => how), ['take', 'keep', 'leave', 'hand']);
  assert.ok(changesParts('part.waiting') && changesParts('blueprint.current') && !changesParts('board.item.moved'));
});

test('the offer says the projects it makes, and the one it takes as the internal project where one is chosen', () => {
  const called = (id: string) => ({ 'mw-internal': 'MW internal', notes: 'Notes' })[id] ?? id;
  const both: Makes = { application: 'MW', internal: 'MW internal 2', internal_like: ['mw-internal'] };
  const cases: [string, Makes | undefined, string, string][] = [
    ['nothing known of it', undefined, '', ''],
    ['both made', { ...both, internal_like: [] }, '', 'Setting it up makes the resource groups MW and MW internal 2.'],
    ['one of the kind taken', both, 'mw-internal', 'Setting it up makes the resource group MW, and takes MW internal as its internal resource group.'],
    ['any other taken', both, 'notes', 'Setting it up makes the resource group MW, and takes Notes as its internal resource group.'],
    ['the application there already', { application: null, internal: 'MW internal', internal_like: [] }, '', 'Setting it up makes the resource group MW internal.'],
    ['nothing to make, one taken', { application: null, internal: 'MW internal', internal_like: [] }, 'notes', 'Setting it up takes Notes as its internal resource group.'],
    ['nothing at all', { application: null, internal: null, internal_like: [] }, '', ''],
  ];
  for (const [said, makes, internal, wanted] of cases) assert.equal(makesSaid(makes, internal, called), wanted, said);
  assert.equal(internalFirst(both), 'mw-internal', 'the first of the kind is offered first');
  assert.equal(internalFirst({ ...both, internal_like: [] }), '', 'none, and one is made');
  assert.equal(internalFirst(undefined), '');
});
