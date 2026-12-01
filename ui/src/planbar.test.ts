import assert from 'node:assert/strict';
import { test } from 'node:test';
import { doingSaid, nowDoing, planSaid, segmentSaid, segmentsOf, tasksOf } from './planbar.ts';

test('a plan is read as it is said, each task with words, a state it does not know being waiting', () => {
  const said = [{ words: ' Read the card ', state: 'done' }, { words: '', state: 'doing' }, { words: 'Run the tests', state: 'later' }, null];
  assert.deepEqual(tasksOf(said), [
    { words: 'Read the card', state: 'done' },
    { words: 'Run the tests', state: 'pending' },
  ]);
  assert.deepEqual(tasksOf(undefined), []);
});

test('the task being done is lit, and where none is said to be, the first not done', () => {
  const doing = segmentsOf([
    { words: 'Read', state: 'done' },
    { words: 'Change', state: 'pending' },
    { words: 'Test', state: 'doing' },
  ]);
  assert.deepEqual(doing.map((one) => one.is), ['done', 'pending', 'current']);
  const unsaid = segmentsOf([
    { words: 'Read', state: 'done' },
    { words: 'Change', state: 'pending' },
    { words: 'Test', state: 'pending' },
  ]);
  assert.deepEqual(unsaid.map((one) => one.is), ['done', 'current', 'pending']);
  assert.equal(planSaid(unsaid), '1 of 3 done: Change');
  assert.equal(planSaid(segmentsOf([{ words: 'Read', state: 'done' }])), '1 of 1 done');
  assert.equal(segmentSaid(unsaid[1]!, 1, 3), 'Task 2 of 3, being done now: Change');
  assert.equal(segmentSaid(unsaid[2]!, 2, 3), 'Task 3 of 3, not begun: Test');
});

test('with no plan, what it does is its last line, a tool in brackets said as running it', () => {
  assert.equal(nowDoing('Looking at the board.\n[Bash]'), 'Running Bash');
  assert.equal(nowDoing('[npm test]'), 'Running npm test');
  assert.equal(nowDoing('working on shop-2'), 'working on shop-2');
  assert.equal(nowDoing(''), 'Working');
});

test('said in words where there is no room for the bar: the plan as the bar says it, or what it last did, or nothing', () => {
  assert.equal(doingSaid([{ words: 'Read', state: 'done' }, { words: 'Change', state: 'doing' }], '[Edit]'), '1 of 2 done: Change');
  assert.equal(doingSaid([], '[Edit]'), 'Running Edit');
  assert.equal(doingSaid(undefined, ''), '');
});
