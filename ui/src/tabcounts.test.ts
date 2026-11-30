import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { HistoryLine } from './api.ts';
import { countSaid, countsOf } from './tabcounts.ts';

let seq = 0;
const line = (topic: string, data: Record<string, unknown> = {}, said = ''): HistoryLine => ({ seq: ++seq, ts: 0, topic, actor: 'user:ada', who: 'Ada', said, data });

test('a tab says how many it holds in parentheses, and nothing where it holds none or that is not known', () => {
  assert.equal(countSaid(5), ' (5)');
  assert.equal(countSaid(0), '');
  assert.equal(countSaid(null), '');
});

test('Comments counts every comment and reply, and History the rest of what happened, as each tab shows them', () => {
  const lines = [
    line('board.item.created', {}, 'Ada added it to backlog'),
    line('record.commented', { body: 'Blue ones sell best.', by: 'user:ada' }),
    line('record.commented', { body: 'Agreed.', by: 'user:ada', parent: 2 }),
    line('board.item.moved', {}, 'Ada moved it from backlog to ready'),
  ];
  assert.deepEqual(countsOf(lines), { comments: 2, history: 2 });
  assert.deepEqual(countsOf([]), { comments: 0, history: 0 });
  assert.deepEqual(countsOf(null), { comments: null, history: null });
});
