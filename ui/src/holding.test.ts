import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NOBODY, heard, holdSaid, holdingFrom, holdsOf, rereads } from './holding.ts';
import type { Holding, Said } from './holding.ts';

const queued = (turn: string, slot: string, thread: string): Said => ({ topic: 'agent.turn.queued', data: { turn, slot, thread } });
const started = (turn: string, slot: string, thread: string): Said => ({ topic: 'agent.turn.started', data: { turn, slot, thread } });
const finished = (turn: string, slot: string): Said => ({ topic: 'agent.turn.finished', data: { turn, slot } });
const said = (now: Holding, card: string) => holdsOf(now, card).map(holdSaid);

test('a card being worked says who works it, and nothing once its worker hands it on', () => {
  let now = heard(NOBODY, queued('t1', 'shop-worker-1', 'lane:shop-1'));
  assert.deepEqual(said(now, 'shop-1'), ['Waiting for shop-worker-1']);
  now = heard(now, started('t1', 'shop-worker-1', 'lane:shop-1'));
  assert.deepEqual(said(now, 'shop-1'), ['Being worked by shop-worker-1']);
  assert.deepEqual(said(now, 'shop-2'), [], 'another card is nobody’s');
  now = heard(now, finished('t1', 'shop-worker-1'));
  assert.deepEqual(said(now, 'shop-1'), []);
});

test('a card in review says each reviewer at it, and a seat that waits its turn waits for a reviewer', () => {
  let now = heard(NOBODY, queued('r1', 'shop-reviewer-1', 'review:shop-1:1'));
  now = heard(now, queued('r2', 'shop-reviewer-2', 'review:shop-1:2'));
  assert.deepEqual(said(now, 'shop-1'), ['Waiting for a reviewer: next for shop-reviewer-1, shop-reviewer-2']);
  now = heard(now, started('r1', 'shop-reviewer-1', 'review:shop-1:1'));
  assert.deepEqual(said(now, 'shop-1'), ['In review with shop-reviewer-1 and waiting for another reviewer']);
  now = heard(now, started('r2', 'shop-reviewer-2', 'review:shop-1:2'));
  assert.deepEqual(said(now, 'shop-1'), ['In review with shop-reviewer-1, shop-reviewer-2']);
  now = heard(heard(now, finished('r1', 'shop-reviewer-1')), finished('r2', 'shop-reviewer-2'));
  assert.deepEqual(said(now, 'shop-1'), []);
});

test('each way a card is had is a line of its own, in the order a card goes', () => {
  let now = heard(NOBODY, started('t1', 'shop-worker-1', 'lane:shop-1'));
  now = heard(now, started('t2', 'shop-architect', 'card:shop-1'));
  now = heard(now, queued('t3', 'shop-planner', 'plan:shop-1'));
  assert.deepEqual(said(now, 'shop-1'), ['Being worked by shop-worker-1', 'Waiting for shop-planner', 'Being answered by shop-architect']);
  // Several pieces of work on it are each worked; their judges look at it as reviewers do.
  now = heard(NOBODY, started('c1', 'a', 'contend:shop-1:otter'));
  now = heard(now, started('c2', 'b', 'contend:shop-1:fox'));
  now = heard(now, started('j1', 'c', 'judge:shop-1'));
  assert.deepEqual(said(now, 'shop-1'), ['Being worked by a, b', 'In review with c']);
  // Answering what was said on it, not yet begun.
  assert.deepEqual(said(heard(NOBODY, queued('q', 'shop-architect', 'card:shop-1')), 'shop-1'), ['Waiting for shop-architect to answer']);
});

test('work that is no agent’s says what is being done for the card', () => {
  const work = (what: 'command' | 'merge' | 'train' | 'gates', cards: string[]) => ({ instance: `i-${what}`, key: `k-${what}`, what, cards });
  const now: Holding = { turns: [], work: [work('command', ['shop-1']), work('merge', ['shop-2']), work('train', ['shop-3', 'shop-4']), work('gates', ['shop-3'])], behaviours: [] };
  assert.deepEqual(said(now, 'shop-1'), ['Its command is running']);
  assert.deepEqual(said(now, 'shop-2'), ['Being merged']);
  assert.deepEqual(said(now, 'shop-3'), ["Its train's gates are running"], 'the gates running say more than being in the train');
  assert.deepEqual(said(now, 'shop-4'), ['Waiting in its merge train']);
});

test('what was heard while the reading was on its way is put after it, and never adds a turn twice or keeps one that ended', () => {
  const read: Holding = { turns: [{ turn: 't1', slot: 'w', card: 'shop-1', thread: 'lane:shop-1', waiting: true }], work: [], behaviours: [] };
  const now = holdingFrom(read, [queued('t1', 'w', 'lane:shop-1'), started('t1', 'w', 'lane:shop-1')]);
  assert.deepEqual(now.turns, [{ turn: 't1', slot: 'w', card: 'shop-1', thread: 'lane:shop-1', waiting: false }]);
  // Begun and ended while it was read: what the reading had of it is gone, and one it had not is never added.
  assert.deepEqual(holdingFrom(read, [started('t1', 'w', 'lane:shop-1'), finished('t1', 'w')]).turns, []);
  assert.deepEqual(holdingFrom(NOBODY, [finished('t9', 'w')]).turns, []);
  // A turn that is no card's is not kept.
  assert.deepEqual(heard(NOBODY, started('t2', 'w', 'ch_1')).turns, []);
  assert.deepEqual(heard(NOBODY, { topic: 'agent.output', data: { turn: 't3', slot: 'w', thread: 'lane:shop-1' } }).turns, []);
});

test('work that is no agent’s is read again as an instance doing it begins on this board or one it holds ends', () => {
  const now: Holding = { turns: [], work: [{ instance: 'in_1', key: 'segment-shop-1-2', what: 'command', cards: ['shop-1'] }], behaviours: ['std/run', 'std/merge'] };
  assert.equal(rereads(now, { topic: 'instance.started', data: { blueprint: 'std/run', project: 'shop' } }, 'shop'), true);
  assert.equal(rereads(now, { topic: 'instance.started', data: { blueprint: 'std/run@9', project: 'shop' } }, 'shop'), true, 'by its version');
  assert.equal(rereads(now, { topic: 'instance.started', data: { blueprint: 'std/run', project: 'other' } }, 'shop'), false);
  assert.equal(rereads(now, { topic: 'instance.started', data: { blueprint: 'std/work', project: 'shop' } }, 'shop'), false);
  assert.equal(rereads(now, { topic: 'instance.finished', data: { key: 'segment-shop-1-2' } }, 'shop'), true);
  assert.equal(rereads(now, { topic: 'instance.finished', data: {}, source: { instance: 'in_1' } }, 'shop'), true);
  assert.equal(rereads(now, { topic: 'instance.finished', data: { key: 'segment-shop-9-1' } }, 'shop'), false);
});
