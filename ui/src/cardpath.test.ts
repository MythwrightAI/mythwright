import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NARROW, NODE_H, SHOWN, fit, laidOut, stayOpens, triedQuery, wrap } from './cardpath.ts';
import type { CardPath, PathNode, Stay, Step } from './cardpath.ts';

const stay = (column: string, more: Partial<Stay> = {}): Stay => ({ column, since: 1_000, until: 61_000, came: 'on', by: 'conductor', seq: 1, note: '', who: [], went: 'moved', words: '', decided: 0, asked: [], round: 0, now: false, ...more });
const step = (id: string, after: string, column: string, more: Partial<Step> = {}): Step => ({ id, after, on: 'pass', when: '', column, kind: 'work', says: '', also: [], who: '', rule: '', here: false, again: false, main: true, ...more });

/** A card that went ready, doing, review, sent back, doing, and is in review again, with what is expected from there. */
const path = (council = '1 reviewer looks it over, 1 to pass'): CardPath => ({
  card: 'shop-1',
  project: 'shop',
  columns: ['backlog', 'ready', 'doing', 'review', 'staging', 'done'],
  status: 'review',
  past: [
    stay('ready', { came: 'added', by: 'Ada' }),
    stay('doing', { who: ['shop-worker-1'], round: 1 }),
    stay('review', { who: ['shop-reviewer-1'], went: 'back', words: 'The total is wrong.', decided: 9, round: 1 }),
    stay('doing', { came: 'back', who: ['shop-worker-1'], round: 2 }),
    stay('review', { who: ['shop-reviewer-1'], went: '', until: null, round: 2, now: true }),
  ],
  expected: [
    step('e1', 'now', 'review', { on: 'next', kind: 'review', says: council, here: true, rule: 'shop-stages-2' }),
    step('e2', 'e1', 'doing', { on: 'fail', when: 'on fail · 1 round left', says: 'sent back to Doing, worked again', again: true, main: false }),
    step('e3', 'e1', 'staging', { when: 'on pass · it approves, merged', kind: 'person', says: 'waits for a person to move it on' }),
    step('e4', 'e3', 'done', { on: 'person', when: 'a person moves it to Done', kind: 'end', says: 'finished' }),
  ],
  tried: {},
});

const overlaps = (a: PathNode, b: PathNode) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

for (const width of [320, NARROW, 640]) {
  test(`at ${width} wide, the line it takes is one node under the next, every node in the width and none over another`, () => {
    const laid = laidOut(path(), width, { now: 120_000, rounds: [1, 2] });
    const line = laid.nodes.filter((one) => one.tense !== 'ahead' || ['e1', 'e3', 'e4'].includes(one.key));
    assert.deepEqual(
      line.map((one) => `${one.tense} ${one.title}`),
      ['past Ready', 'past Doing', 'past Review', 'past Doing', 'now Review', 'ahead Review', 'ahead Staging', 'ahead Done'],
    );
    for (let at = 1; at < line.length; at++) assert.ok(line[at]!.y >= line[at - 1]!.y + NODE_H, `${line[at]!.title} under ${line[at - 1]!.title}`);
    for (const one of laid.nodes) assert.ok(one.x >= 0 && one.x + one.w <= width, `${one.key} within ${width}: ${one.x}+${one.w}`);
    for (const a of laid.nodes) for (const b of laid.nodes) if (a !== b) assert.ok(!overlaps(a, b), `${a.key} over ${b.key}`);
    assert.ok(laid.height >= Math.max(...laid.nodes.map((one) => one.y + one.h)));
    // The branch on fail: beside the council where there is room, under it where there is not.
    const council = laid.nodes.find((one) => one.key === 'e1')!;
    const back = laid.nodes.find((one) => one.key === 'e2')!;
    assert.equal(laid.narrow, width < NARROW);
    if (laid.narrow) assert.ok(back.y >= council.y + NODE_H && back.x > council.x, 'under it, a little in');
    else assert.ok(back.x >= council.x + council.w && back.y >= council.y && back.y < council.y + 2 * NODE_H, 'beside it');
    assert.equal(back.title, '↺ Doing');
  });
}

test('past edges are solid, those to what is expected dashed, and each says its condition', () => {
  const laid = laidOut(path(), 640, { now: 120_000 });
  const into = (key: string) => laid.edges.find((one) => one.key.endsWith(`>${key}`))!;
  assert.equal(into('stay-1').dashed, false);
  assert.deepEqual(into('stay-3').label, ['sent back by conductor']);
  assert.equal(into('e1').dashed, true);
  assert.deepEqual(into('e2').label, ['on fail · 1 round left']);
  assert.ok(into('e3').label.join(' ').startsWith('on pass'));
  assert.equal(laid.edges.length, laid.nodes.length - 1, 'one edge into every node but the first');
});

test('where it is now is marked, how long each stay took said, and how each ended in its tone', () => {
  const laid = laidOut(path(), 640, { now: 121_000 });
  const [ready, , review, , now] = laid.nodes;
  assert.equal(ready!.right, '1m 00s');
  assert.equal(ready!.sub, 'added by Ada');
  assert.deepEqual([review!.mark, review!.tone, review!.sub], ['sent back', 'bad', 'shop-reviewer-1']);
  assert.deepEqual([now!.tense, now!.sub, now!.right], ['now', 'now · shop-reviewer-1', '2m 00s']);
  assert.ok(review!.full.includes('sent back: The total is wrong.'), review!.full);
});

test('a node opens its round of the cost, what it asked, or the rule that says the step', () => {
  const laid = laidOut(path(), 640, { now: 0, rounds: [1] });
  const opens = (key: string) => laid.nodes.find((one) => one.key === key)!.opens;
  assert.deepEqual(opens('stay-2'), { round: 1 });
  assert.equal(opens('stay-3'), null, 'a round the cost does not have opens nothing');
  assert.equal(opens('stay-0'), null);
  assert.deepEqual(opens('e1'), { rule: 'shop-stages-2' });
  assert.deepEqual(stayOpens(stay('doing', { went: 'asked', decided: 4, round: 1 }), [1]), { comment: 4 });
});

test('a long history keeps its latest stays and folds the rest into one node until it is unfolded', () => {
  const long = { ...path(), past: [...Array.from({ length: 9 }, (_, at) => stay(at % 2 ? 'review' : 'doing')), stay('review', { now: true, until: null })] };
  const folded = laidOut(long, 640, { now: 0 });
  assert.equal(folded.nodes[0]!.tense, 'fold');
  assert.equal(folded.nodes[0]!.title, `${10 - (SHOWN - 1)} earlier`);
  assert.equal(folded.nodes.filter((one) => one.tense === 'past' || one.tense === 'now').length, SHOWN - 1);
  const whole = laidOut(long, 640, { now: 0, unfolded: true });
  assert.equal(whole.nodes.filter((one) => one.tense === 'past' || one.tense === 'now').length, 10);
});

test('changed inputs redraw what is expected: the query asks what was changed, and the drawing says what came back', () => {
  assert.equal(triedQuery({}), '');
  assert.equal(triedQuery({ title: 'x', sprint: 'y' }), '', 'only how it is worked is tried');
  assert.equal(triedQuery({ needed: null, seats: 3 }), '?seats=3&needed=');
  assert.equal(triedQuery({ asks_first: 'channel', seats: 3 }), triedQuery({ seats: 3, asks_first: 'channel' }));
  const before = laidOut(path(), 640, { now: 0 }).nodes.find((one) => one.key === 'e1')!;
  const after = laidOut(path('3 reviewers look it over, 2 to pass'), 640, { now: 0 }).nodes.find((one) => one.key === 'e1')!;
  assert.equal(before.sub, '1 reviewer looks it over, 1 to pass');
  assert.equal(after.sub, '3 reviewers look it over, 2 to pass');
  assert.deepEqual([after.x, after.y], [before.x, before.y], 'redrawn where it was');
});

test('words are folded and cut to the room they have', () => {
  assert.equal(fit('waits for a person to move it on', 60, 11), 'waits fo…');
  assert.equal(fit('Done', 60, 11), 'Done');
  assert.deepEqual(wrap('on pass · 2 of 3 approve, merged', 90, 11), ['on pass · 2 of', '3 approve, merged'].map((line) => fit(line, 90, 11)));
  assert.equal(wrap('one two three four five six seven eight nine ten', 60, 11).length, 2);
});

test('a look with larger words lays it out taller, still with nothing over anything else', () => {
  const usual = laidOut(path(), 640, { now: 0 });
  const larger = laidOut(path(), 640, { now: 0, size: 1.25 });
  assert.ok(larger.height > usual.height);
  assert.equal(larger.nodes[0]!.h, Math.round(NODE_H * 1.25));
  for (const a of larger.nodes) for (const b of larger.nodes) if (a !== b) assert.ok(!overlaps(a, b), `${a.key} over ${b.key}`);
});
