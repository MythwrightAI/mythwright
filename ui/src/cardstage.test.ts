import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { HistoryLine } from './api.ts';
import type { CostTurn } from './cardcost.ts';
import { spentSaid } from './cardcost.ts';
import type { Stay } from './cardpath.ts';
import { againSaid, cameTo, spentOf, stayTimes, stepSaid, stretchOf, wentFrom } from './cardstage.ts';

const stay = (column: string, more: Partial<Stay> = {}): Stay => ({ column, since: 1_000, until: 61_000, came: 'on', by: 'conductor', seq: 1, note: '', who: [], went: 'moved', words: '', decided: 0, asked: [], round: 0, now: false, ...more });
const line = (seq: number, topic: string, said: string, data: Record<string, unknown> = {}): HistoryLine => ({ seq, ts: seq * 1000, topic, actor: 'user:ada', who: 'Ada', said, data });
const turn = (more: Partial<CostTurn> = {}): CostTurn => ({ id: 't', agent: 'shop-worker-1', does: 'works', status: 'done', chose: null, sent: 1000, wrote: 200, cost_usd: 0.25, cost_said: true, asked: 0, took_ms: 21_000, says: true, ...more });

test('a stay came and left when its history says, for as long as between, and one it is in now so far', () => {
  assert.deepEqual(stayTimes(stay('doing', { since: 1_000, until: 22_000 }), 99_000), { entered: 1_000, left: 22_000, ms: 21_000, sofar: false });
  assert.deepEqual(stayTimes(stay('done', { since: 50_000, until: null, now: true }), 80_000), { entered: 50_000, left: null, ms: 30_000, sofar: true });
  // Its history does not say when it came: nothing is said of how long.
  assert.deepEqual(stayTimes(stay('ready', { since: 0, until: 5_000, came: 'unread' }), 80_000), { entered: null, left: 5_000, ms: null, sofar: false });
  // A clock behind the stay says nothing rather than a time below nought.
  assert.equal(stayTimes(stay('done', { since: 90_000, until: null, now: true }), 80_000).ms, null);
});

test("a stay's stretch of the history is from the line that brought it there to the one before the next stay's, by number", () => {
  const past = [stay('backlog', { seq: 1 }), stay('doing', { seq: 3 }), stay('done', { seq: 6 }), stay('backlog', { seq: 9, now: true })];
  const lines = [
    line(1, 'board.item.created', 'Ada added it to backlog'),
    line(2, 'record.commented', 'Ada said: Mind the cart.', { body: 'Mind the cart.', by: 'user:ada' }),
    line(3, 'board.item.moved', 'conductor moved it from backlog to doing'),
    line(5, 'card.worked', 'shop-worker-1 worked on it'),
    line(6, 'board.item.moved', 'conductor moved it from doing to done'),
    line(7, 'record.commented', 'Ada said: Still wrong.', { body: 'Still wrong.', by: 'user:ada' }),
    line(9, 'board.item.moved', 'Ada moved it from done to backlog'),
    line(12, 'board.item.updated', 'Ada changed its title'),
  ];
  const of = (index: number) => {
    const { said, happened } = stretchOf(past, index, lines);
    return { said: said.map((one) => one.line.seq), happened: happened.map((one) => one.seq) };
  };
  assert.deepEqual(of(0), { said: [2], happened: [1] });
  assert.deepEqual(of(1), { said: [], happened: [3, 5] });
  assert.deepEqual(of(2), { said: [7], happened: [6] }, 'the line that sent it back is of where it went');
  assert.deepEqual(of(3), { said: [], happened: [9, 12] }, 'where it is now goes on to the end');
  // A first stay its history does not say the beginning of begins with the history.
  assert.deepEqual(stretchOf([stay('ready', { seq: 0, came: 'unread' }), stay('doing', { seq: 3 })], 0, lines).happened.map((one) => one.seq), [1]);
});

test('how it came says who brought it and the note given whole; how it left the whole of what it was said with and its round', () => {
  assert.deepEqual(cameTo(stay('backlog', { came: 'added', by: 'Ada' })), { said: 'Added here by Ada', note: '' });
  assert.deepEqual(cameTo(stay('backlog', { came: 'back', by: 'Ada', note: ' A long reason.\n\nWith a second paragraph. ' })), { said: 'Sent back here by Ada', note: 'A long reason.\n\nWith a second paragraph.' });
  assert.equal(cameTo(stay('doing', { came: 'given', by: 'Ada' })).said, 'Moved here by Ada, given more rounds');
  assert.equal(cameTo(stay('ready', { came: 'unread', by: '' })).said, 'Its history does not say how it came here');
  const reason = 'Sent back by the hand-off gate: the build failed. '.repeat(6).trim();
  assert.deepEqual(wentFrom(stay('done', { went: 'back', words: reason, round: 1 })), { said: 'Sent back', words: reason, round: 1 });
  assert.equal(wentFrom(stay('review', { went: 'passed' })).said, 'Passed');
  assert.equal(wentFrom(stay('review', { went: 'left' })).said, 'Left for a person');
  assert.equal(wentFrom(stay('doing', { went: 'asks', now: true })).said, 'Waits on an answer to what it asked');
  assert.equal(wentFrom(stay('done', { went: '', now: true })).said, 'It is here now');
});

test("a stay's turns come to what the cost would say of them, a turn that said nothing of its cost never nought", () => {
  const spent = spentOf([turn(), turn({ id: 'u', sent: 600, wrote: 100, cost_usd: 0.12, took_ms: 9_000 })]);
  assert.deepEqual(spent, { turns: 2, sent: 1600, wrote: 300, cost_usd: 0.37, cost_unsaid: 0, took_ms: 30_000, unsaid: 0 });
  assert.equal(spentSaid(spent), '2 turns · 1.6k sent · 300 written · $0.37 · 30s');
  const unsaid = spentOf([turn({ cost_said: false, cost_usd: 0 }), turn({ says: false, sent: 0, wrote: 0, cost_usd: 0, cost_said: false, took_ms: null, status: 'running' })]);
  assert.deepEqual(unsaid, { turns: 2, sent: 1000, wrote: 200, cost_usd: 0, cost_unsaid: 1, took_ms: 21_000, unsaid: 1 }, 'a turn in hand has said nothing of its cost yet');
  assert.deepEqual(spentOf([]), { turns: 0, sent: 0, wrote: 0, cost_usd: 0, cost_unsaid: 0, took_ms: 0, unsaid: 0 });
});

test('a step ahead says where, what, when, whose; and a stay the how-manyeth time the card came to its column', () => {
  const step = { column: 'doing', says: 'sent back to Doing, worked again', when: 'on fail', also: ['1 round left'], who: 'shop-worker-1', again: true, kind: 'work' as const };
  assert.deepEqual(stepSaid(step), { title: 'Doing again', says: step.says, when: 'on fail', also: ['1 round left'], who: 'shop-worker-1' });
  assert.equal(stepSaid({ ...step, again: false, kind: 'asks' }).title, 'Asks, in Doing');
  const past = [stay('backlog'), stay('doing'), stay('done'), stay('backlog'), stay('doing'), stay('done'), stay('doing')];
  assert.deepEqual(past.map((_, at) => againSaid(past, at)), ['', '', '', 'the second time here', 'the second time here', 'the second time here', 'the third time here']);
});
