import assert from 'node:assert/strict';
import { test } from 'node:test';
import { askedSaid, asksFirst, stoppedSaid } from './workstopped.ts';

test('a project whose work is stopped says by whom, through what, and until when where that was said', () => {
  const held = { stands: 'held' as const, since: 1, by: 'user:ada', by_name: 'Ada' };
  const at = (ms: number) => `at ${ms}`;
  assert.equal(stoppedSaid(held, at), 'Its work is stopped, by Ada');
  assert.equal(stoppedSaid({ ...held, until: 5 }, at), 'Its work is stopped until at 5, by Ada');
  assert.equal(stoppedSaid({ ...held, through: 'the editor' }, at), 'Its work is stopped, by Ada through the editor');
  assert.equal(stoppedSaid({ ...held, stands: 'holding' }, at), 'Its work is being stopped, by Ada');
  assert.equal(stoppedSaid({ ...held, stands: 'holding', how: 'safe' }, at), 'Its work is being stopped, what is at work finishing, by Ada');
});

test('a stop is asked about only where something is at work, and the question names it', () => {
  assert.equal(asksFirst({ cut: [], finishes: [] }), false);
  const now = { cut: ['shop-worker-1 is working on shop-3'], finishes: ['the step `merge`'] };
  assert.equal(asksFirst(now), true);
  assert.deepEqual(askedSaid('Shop', now), {
    title: 'Stop the work of Shop?',
    lines: ['At work now: shop-worker-1 is working on shop-3.', 'Not cut half way, and finished first: the step `merge`.'],
  });
});
