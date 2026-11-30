import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HOWS, changedOf, changesParts, meetsSaid, waitingOf } from './parts.ts';
import type { Parts } from './parts.ts';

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
