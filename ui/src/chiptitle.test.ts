import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chipTitle } from './chiptitle.ts';

test('a chip says what its option means, else its words only where they are cut, else nothing', () => {
  // What an option means is said whether or not its words are cut (card 999).
  assert.equal(chipTitle('Lane C: processors 16-23', 'c', false), 'Lane C: processors 16-23');
  assert.equal(chipTitle('processors 0-7', 'a', true), 'processors 0-7');
  // A word nothing describes, shown whole, says nothing more than itself (card 1199).
  assert.equal(chipTitle(undefined, 'b', false), null);
  assert.equal(chipTitle(null, 'b', false), null);
  // Cut with an ellipsis, it says its whole words (card 1181); an empty one says nothing however narrow.
  assert.equal(chipTitle(undefined, 'a long tag of several words', true), 'a long tag of several words');
  assert.equal(chipTitle('', 'a long tag', true), 'a long tag');
  assert.equal(chipTitle(undefined, '', true), null);
});
