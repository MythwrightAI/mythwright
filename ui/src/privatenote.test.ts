import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { keepsNotes, sendingOf } from './privatenote.ts';

test('a note of nothing but spaces is cleared, and anything else is kept as it was written', () => {
  assert.equal(sendingOf(''), 'clear');
  assert.equal(sendingOf('  \n\t'), 'clear');
  assert.equal(sendingOf(' Prefers mornings. '), 'keep');
});

test('notes are kept by whoever holds both their scopes, by their area or everything', () => {
  assert.equal(keepsNotes(['*']), true);
  assert.equal(keepsNotes(['notes']), true);
  assert.equal(keepsNotes(['notes:read', 'notes:write']), true);
  assert.equal(keepsNotes(['notes:read']), false);
  assert.equal(keepsNotes(['channels']), false);
  assert.equal(keepsNotes(undefined), false);
});
