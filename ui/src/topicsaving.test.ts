import assert from 'node:assert/strict';
import { test } from 'node:test';
import { afterSave, savedSaid, sittingName } from './topicsaving.ts';

test('a sitting is named as the daemon takes one, and afresh each time', () => {
  const one = sittingName(1_733_000_000_000, 0.25);
  assert.match(one, /^[a-z0-9-]{1,64}$/);
  assert.notEqual(one, sittingName(1_733_000_000_001, 0.25));
  assert.notEqual(one, sittingName(1_733_000_000_000, 0.5));
});

test('the head says Saving while anything typed waits or is sent, Saved once all is, and nothing before', () => {
  assert.equal(savedSaid([], false), null);
  assert.equal(savedSaid(['saved'], false), null, 'opened and read: nothing to say');
  assert.equal(savedSaid(['waiting'], false), 'Saving…');
  assert.equal(savedSaid(['saved', 'saving'], true), 'Saving…', 'the summary saved, the article on its way');
  assert.equal(savedSaid(['saved', 'saved'], true), 'Saved');
  assert.equal(savedSaid(['saving', 'failed'], true), 'Not saved', 'a failure is said over anything on its way');
});

test('a save taken where nothing was typed since, shown where it was put together with a change made elsewhere', () => {
  assert.deepEqual(afterSave('a b', 'a b', 'a b'), { base: 'a b', show: null, again: false });
  assert.deepEqual(afterSave('a b', 'a b', 'z a b'), { base: 'z a b', show: 'z a b', again: false });
});

test('typed since it was sent, the next save goes from what was sent, so that the change elsewhere is put together again', () => {
  assert.deepEqual(afterSave('a b', 'a b c', 'z a b'), { base: 'a b', show: null, again: true });
});

test('typed on while a save was on its way, kept by the daemon in its own form, the next save still goes from what was sent', () => {
  // The daemon reads the sitting's own save back as its own (`Topics::save`, card 847): nothing to choose between.
  assert.deepEqual(afterSave('Open late ', 'Open late on Fridays', 'Open late'), { base: 'Open late ', show: null, again: true });
  // Nothing typed since: what the daemon keeps is shown, and is the base.
  assert.deepEqual(afterSave('Open late ', 'Open late ', 'Open late'), { base: 'Open late', show: 'Open late', again: false });
});
