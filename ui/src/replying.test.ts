import assert from 'node:assert/strict';
import { test } from 'node:test';
import { heardTurn, lasted, noneWillAnswer, standing } from './replying.ts';
import type { Replying } from './replying.ts';

const event = (topic: string, ts: number, data: Record<string, unknown>) => ({ topic, ts, data });
const thread = 'topic:@-topics-1:25';

test('a turn asked in a conversation waits, answers, and is gone once it has answered', () => {
  let now: Replying[] = [];
  now = heardTurn(now, event('agent.turn.queued', 1000, { turn: 't1', slot: 'tutor', thread }));
  assert.deepEqual(now, [{ turn: 't1', slot: 'tutor', thread, stage: 'waiting', since: 1000 }]);
  assert.equal(standing(now[0]!, 2000), 'tutor is waiting its turn');
  now = heardTurn(now, event('agent.turn.started', 3000, { turn: 't1', slot: 'tutor', thread }));
  assert.equal(now[0]!.stage, 'answering');
  assert.equal(standing(now[0]!, 15_500), 'tutor is answering… 12s');
  // Queued again after it began says nothing new.
  assert.equal(heardTurn(now, event('agent.turn.queued', 4000, { turn: 't1', slot: 'tutor', thread })), now);
  assert.deepEqual(heardTurn(now, event('agent.turn.finished', 9000, { turn: 't1', ok: true })), []);
  // Called off is no failure of the agent's.
  assert.deepEqual(heardTurn(now, event('agent.turn.finished', 9000, { turn: 't1', ok: false, called_off: true })), []);
});

test('a turn that ends badly says why, until the agent is asked there again', () => {
  let now = heardTurn([], event('agent.turn.started', 1000, { turn: 't1', slot: 'tutor', thread }));
  now = heardTurn(now, event('agent.turn.finished', 5000, { turn: 't1', ok: false, error: 'its program stopped' }));
  assert.equal(standing(now[0]!, 6000), 'tutor could not answer: its program stopped');
  assert.equal(standing(heardTurn([], event('agent.turn.started', 1, { turn: 't', slot: 'a', thread }))[0]!, 1), 'a is answering… 0s');
  const again = heardTurn(now, event('agent.turn.queued', 7000, { turn: 't2', slot: 'tutor', thread }));
  assert.deepEqual(again.map((one) => [one.turn, one.stage]), [['t2', 'waiting']]);
  // An end with no reason is still said.
  const bare = heardTurn(heardTurn([], event('agent.turn.started', 1, { turn: 't3', slot: 'b', thread })), event('agent.turn.finished', 2, { turn: 't3', ok: false }));
  assert.equal(bare[0]!.why, 'it gave no reason');
  // What is not a turn of a conversation, or not a turn's event, changes nothing.
  assert.deepEqual(heardTurn([], event('agent.turn.started', 1, { turn: 't4', slot: 'c' })), []);
  assert.deepEqual(heardTurn([], event('agent.turn.finished', 1, { turn: 'nope', ok: true })), []);
  assert.deepEqual(heardTurn([], event('agent.output', 1, { turn: 't5', slot: 'c', thread })), []);
});

test('how long is said in seconds, then minutes and seconds', () => {
  const cases: [number, string][] = [
    [0, '0s'],
    [999, '0s'],
    [16_400, '16s'],
    [61_000, '1m 01s'],
    [-5, '0s'],
  ];
  for (const [ms, said] of cases) assert.equal(lasted(ms), said, String(ms));
});

test('where everybody named is an agent that will not answer, that is said at once', () => {
  const agents = [
    { name: 'tutor', active: true, adapter: 'builtin' },
    { name: 'sleepy', active: false, adapter: 'builtin' },
    { name: 'scout', active: true, adapter: 'external' },
    { name: 'parting', active: true, leaving: true, adapter: 'builtin' },
  ];
  const cases: [string, string | null][] = [
    ['@tutor what is it?', null],
    ['@sleepy what is it?', 'Nobody named will answer: sleepy is stopped.'],
    ['@sleepy and @tutor', null],
    ['@scout look', null],
    ['@sleepy @parting', 'Nobody named will answer: sleepy is stopped, parting is leaving.'],
    ['@ada only a person', null],
    ['no names at all', null],
  ];
  for (const [words, said] of cases) assert.equal(noneWillAnswer(words, agents), said, words);
});
