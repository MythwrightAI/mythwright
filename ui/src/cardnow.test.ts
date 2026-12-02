import assert from 'node:assert/strict';
import { test } from 'node:test';
import { doingOf, heardStep, lastLine, turnsNow } from './cardnow.ts';
import type { NowTurn } from './cardnow.ts';

const turn = (more: Partial<NowTurn> = {}): NowTurn => ({ turn: 't1', slot: 'shop-worker-1', does: 'works', waiting: false, ahead: 0, since: 1_000, last: null, ...more });

test('the step a program says it is on is the last line it printed', () => {
  assert.equal(lastLine('Reading the card\n\nrunning the tests  \n'), 'running the tests');
  assert.equal(lastLine('  '), '');
});

test('only what a program prints in a conversation about the card is heard as its step, the last one kept', () => {
  const output = (thread: string, text: string, ts = 5) => ({ topic: 'agent.output', ts, data: { turn: 't1', thread, text } });
  let heard = heardStep({}, output('lane:shop-1', 'reading the card'), 'shop-1');
  assert.deepEqual(heard, { t1: { words: 'reading the card', at: 5 } });
  heard = heardStep(heard, output('lane:shop-1', 'editing src/sim/engine.js', 9), 'shop-1');
  assert.deepEqual(heard.t1, { words: 'editing src/sim/engine.js', at: 9 });
  assert.equal(heardStep(heard, output('lane:shop-2', 'other'), 'shop-1'), heard, "another card's turn");
  assert.equal(heardStep(heard, output('thread:m1', 'other'), 'shop-1'), heard, 'a channel');
  assert.equal(heardStep(heard, { topic: 'agent.turn.started', ts: 1, data: { turn: 't1', thread: 'lane:shop-1' } }, 'shop-1'), heard);
  assert.equal(heardStep(heard, output('review:shop-1:1', ''), 'shop-1'), heard, 'nothing said');
});

test('the turns as the page knows them: begun since the reading, ended badly gone, a new one heard added, in hand first', () => {
  const read = [turn({ waiting: true, ahead: 2, since: 500 }), turn({ turn: 't2', slot: 'shop-reviewer-1', does: 'looks' })];
  const begun = turnsNow(read, [{ turn: 't1', slot: 'shop-worker-1', thread: 'lane:shop-1', stage: 'answering', since: 900 }], 'shop-1');
  assert.deepEqual(
    begun.map((one) => [one.turn, one.waiting, one.since, one.ahead]),
    [
      ['t1', false, 900, 0],
      ['t2', false, 1_000, 0],
    ],
  );
  const failed = turnsNow(read, [{ turn: 't2', slot: 'shop-reviewer-1', thread: 'review:shop-1:1', stage: 'failed', since: 9, why: 'no' }], 'shop-1');
  assert.deepEqual(failed.map((one) => one.turn), ['t1']);
  const more = turnsNow([], [{ turn: 't9', slot: 'shop-worker-2', thread: 'lane:shop-1', stage: 'waiting', since: 4 }, { turn: 't8', slot: 'x', thread: 'lane:shop-7', stage: 'answering', since: 4 }], 'shop-1');
  assert.deepEqual(more.map((one) => [one.turn, one.waiting]), [['t9', true]]);
});

test('a turn in hand is live, says who and how long so far, the later of what it said, and opens its log', () => {
  const read = turn({ last: { words: 'reading the card', at: 2_000 } });
  const doing = doingOf([read], null, {}, 66_000)!;
  assert.deepEqual([doing.live, doing.sub, doing.said, doing.opens], [true, 'shop-worker-1 working · 1m 05s', 'reading the card', { turn: 't1', slot: 'shop-worker-1' }]);
  const later = doingOf([read], null, { t1: { words: 'running the tests', at: 3_000 } }, 66_000)!;
  assert.equal(later.said, 'running the tests');
  const earlier = doingOf([read], null, { t1: { words: 'old', at: 1_500 } }, 66_000)!;
  assert.equal(earlier.said, 'reading the card', 'what was read is later than what was heard');
  assert.ok(later.full.includes('for 1m 05s so far') && later.full.includes('running the tests'), later.full);
  const seats = doingOf([turn({ slot: 'a', does: 'looks' }), turn({ turn: 't2', slot: 'b', does: 'looks' })], null, {}, 2_000)!;
  assert.equal(seats.sub, 'a, b reviewing · 1s');
});

test('a card waiting for an agent says whom and how many are ahead, and is not live', () => {
  const doing = doingOf([turn({ waiting: true, ahead: 2 })], null, {}, 9_000)!;
  assert.deepEqual([doing.live, doing.sub, doing.said, doing.opens], [false, 'waiting for shop-worker-1, 2 ahead', '', null]);
  assert.equal(doingOf([turn({ waiting: true })], null, {}, 9_000)!.sub, 'waiting for shop-worker-1');
});

test('a card held outside the turns says who holds it and the last they said on it with when; nobody, nothing', () => {
  const held = doingOf([], { actor: 'agent:outside-hand', who: 'outside-hand', last: { words: 'Landed on release.', at: 0 } }, {}, 7_200_000)!;
  assert.deepEqual([held.live, held.sub, held.said], [false, 'held by outside-hand', '“Landed on release.” · 2h ago']);
  assert.equal(doingOf([], { actor: 'user:acct_1', who: 'Ada', last: null }, {}, 0)!.said, '');
  assert.equal(doingOf([], null, {}, 0), null);
});
