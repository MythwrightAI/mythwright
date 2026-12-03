import assert from 'node:assert/strict';
import { test } from 'node:test';
import { folded, lasted, SITTING_MS, sittingSaid, writes } from './sittings.ts';

interface L {
  seq: number;
  ts: number;
  said: string;
  record: string;
  actor: string;
}
const MIN = 60000;
const at = (seq: number, minute: number, said = 'changed its body', record = 'days:3', actor = 'user:adam'): L => ({ seq, ts: minute * MIN, said, record, actor });
const whose = (line: L) => `${line.record} ${line.actor}`;

test('a line that writes is a change of a long field, said with no from and to', () => {
  assert.equal(writes('changed its body'), true);
  assert.equal(writes('changed its summary'), true);
  assert.equal(writes('changed its priority from low to high'), false);
  assert.equal(writes('made it'), false);
  assert.equal(writes('commented'), false);
});

test("one person's saves of one thing in one sitting are one line, its newest's place, lines of other things between them or not", () => {
  // The newest first: eight saves between minute 26 and 39, a line of another record among them, then the conductor's.
  const lines = [at(9, 39), at(8, 37), at(50, 36, 'wrote it', 'days:3', 'system'), at(7, 35), at(6, 33), at(5, 31), at(4, 29), at(3, 28), at(2, 26), at(1, 10)];
  const shown = folded(lines, whose);
  assert.deepEqual(
    shown.map((one) => [one.line.seq, one.saves.map((save) => save.seq)]),
    [
      [9, [9, 8, 7, 6, 5, 4, 3, 2]],
      [50, [50]],
      [1, [1]],
    ],
    'the save at minute 10 is more than a sitting before the one at 26: a sitting of its own',
  );
  assert.equal(sittingSaid(shown[0]!), 'wrote in its body · 8 saves over 13 min');
  assert.equal(sittingSaid(shown[2]!), 'changed its body', 'a save alone says what it said');
});

test('saves of another somebody, another thing or another field are sittings apart', () => {
  const lines = [at(4, 4), at(3, 3, 'changed its body', 'days:3', 'user:eve'), at(2, 2, 'changed its body', 'days:4'), at(1, 1, 'changed its summary')];
  assert.equal(folded(lines, whose).length, 4);
  assert.equal(folded([at(2, 0 + SITTING_MS / MIN), at(1, 0)], whose).length, 1, 'a sitting allows its whole span between two saves');
  assert.equal(folded([at(2, 1 + SITTING_MS / MIN), at(1, 0)], whose).length, 2);
  assert.equal(folded([at(2, 2), at(1, 1)], () => null).length, 2, 'a line said to be of nothing folds with nothing');
});

test('how long a sitting took is said in minutes and hours', () => {
  assert.equal(lasted(20_000), 'under a minute');
  const quick = folded([at(3, 0.3), at(2, 0.15), at(1, 0)], () => 'ada');
  assert.equal(sittingSaid(quick[0]!), 'wrote in its body · 3 saves in under a minute');
  assert.equal(lasted(13 * MIN), '13 min');
  assert.equal(lasted(60 * MIN), '1 h');
  assert.equal(lasted(125 * MIN), '2 h 5 min');
});

test('a history that says who before what folds by what was done, and says who first', () => {
  const lines = [3, 2, 1].map((seq) => ({ seq, ts: seq * MIN, said: 'Ada changed its body', who: 'Ada' }));
  const shown = folded([...lines, { seq: 0, ts: 0, said: 'Ada changed its title from Bread to Loaves', who: 'Ada' }], () => 'ada');
  assert.deepEqual(
    shown.map((one) => one.saves.length),
    [3, 1],
  );
  assert.equal(sittingSaid(shown[0]!), 'Ada wrote in its body · 3 saves over 2 min');
});
