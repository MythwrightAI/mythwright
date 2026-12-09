import assert from 'node:assert/strict';
import { test } from 'node:test';
import { receipts, receiptSaid, waitingAfter, waitingFrom, workingAfter, workingFrom } from './athand.ts';

const at = (ms: number) => `@${ms}`;

test('a page opened while an agent was at work knows it from the list, and one the list says is idle is idle', () => {
  const before = { old: { channel: 'ch_1', text: 'gone by', turn: 't0' }, still: { channel: 'ch_1', text: 'reading the board', turn: 't1' } };
  const now = workingFrom(
    [
      { name: 'still', working: { turn: 't1', channel: 'ch_1', reply_to: 'm1', started: 10 } },
      { name: 'old' },
      { name: 'fresh', working: { turn: 't2', channel: 'ch_2', started: 20 } },
    ],
    before,
  );
  assert.deepEqual(Object.keys(now).sort(), ['fresh', 'still']);
  // What one still at the same turn printed is kept; a new turn begins with nothing printed.
  assert.equal(now.still!.text, 'reading the board');
  assert.equal(now.fresh!.text, '');
  assert.equal(now.still!.reply_to, 'm1');
});

test('a message waited on is had by its agent in line, and said of no more once the turn for it begins', () => {
  let working = workingFrom([{ name: 'arch', working: { turn: 't1', channel: 'ch', started: 100 } }], {});
  let waiting = waitingFrom([{ name: 'arch', waiting: [{ turn: 't2', channel: 'ch', reply_to: 'm2' }] }]);
  const heard = (topic: string, data: Record<string, unknown>) => {
    const event = { topic, data: { slot: 'arch', ...data } };
    working = workingAfter(working, event, 500);
    waiting = waitingAfter(waiting, event, 500);
  };
  heard('agent.turn.queued', { turn: 't3', channel: 'ch', reply_to: 'm3' });
  let got = receipts(working, waiting);
  assert.equal(receiptSaid(got.get('m2')![0]!, at), 'arch has it, after the turn it began at @100');
  assert.equal(receiptSaid(got.get('m3')![0]!, at), 'arch has it, with 2 turns ahead of it');
  // Heard twice, it is in line once.
  heard('agent.turn.queued', { turn: 't3', channel: 'ch', reply_to: 'm3' });
  assert.equal(waiting.arch!.length, 2);

  heard('agent.turn.finished', { turn: 't1' });
  got = receipts(working, waiting);
  assert.equal(receiptSaid(got.get('m2')![0]!, at), 'arch has it, and takes it next');

  heard('agent.turn.started', { turn: 't2', channel: 'ch', reply_to: 'm2', kind: 'message' });
  got = receipts(working, waiting);
  // At work on it, the agent says so by its own ⏳ on the message (card 1177): nothing is said under it.
  assert.equal(got.get('m2'), undefined);
  assert.equal(receiptSaid(got.get('m3')![0]!, at), 'arch has it, after the turn it began at @500');

  heard('agent.turn.finished', { turn: 't2' });
  heard('agent.turn.started', { turn: 't3', channel: 'ch', reply_to: 'm3', kind: 'message' });
  heard('agent.turn.finished', { turn: 't3' });
  assert.equal(receipts(working, waiting).size, 0);
  assert.deepEqual(waiting, {});
});

test('what an agent prints goes to the turn it is at and to nobody idle', () => {
  const working = workingAfter({}, { topic: 'agent.output', data: { slot: 'idle', text: 'hello' } }, 0);
  assert.deepEqual(working, {});
});

test('a turn handed on as its agent was stopped waits for the agent it was handed to', () => {
  let waiting = waitingAfter({}, { topic: 'agent.turn.queued', data: { slot: 'first', turn: 't1', channel: 'ch', reply_to: 'm1' } }, 100);
  waiting = waitingAfter(waiting, { topic: 'agent.turn.queued', data: { slot: 'first', turn: 't2', channel: 'ch', reply_to: 'm2' } }, 200);
  waiting = waitingAfter(waiting, { topic: 'agent.turn.handed', data: { slot: 'second', turn: 't1', from: 'first' } }, 300);
  assert.deepEqual(
    waiting.first!.map((one) => one.turn),
    ['t2'],
  );
  assert.deepEqual(
    waiting.second!.map((one) => [one.turn, one.reply_to, one.created]),
    [['t1', 'm1', 100]],
  );
  // Heard again, or of a turn not known, it changes nothing.
  assert.equal(waitingAfter(waiting, { topic: 'agent.turn.handed', data: { slot: 'second', turn: 't1', from: 'first' } }, 400), waiting);
});
