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
    const line = laid.nodes.filter((one) => one.tense !== 'ahead' || ['e3', 'e4'].includes(one.key));
    // Where it is and what is to happen there are one node.
    assert.deepEqual(
      line.map((one) => `${one.tense} ${one.title}`),
      ['past Ready', 'past Doing', 'past Review', 'past Doing', 'now Review', 'ahead Staging', 'ahead Done'],
    );
    assert.ok(!laid.nodes.some((one) => one.key === 'e1'), 'the step of where it is is not drawn again');
    for (let at = 1; at < line.length; at++) assert.ok(line[at]!.y >= line[at - 1]!.y + line[at - 1]!.h, `${line[at]!.title} under ${line[at - 1]!.title}`);
    for (const one of laid.nodes) assert.ok(one.x >= 0 && one.x + one.w <= width, `${one.key} within ${width}: ${one.x}+${one.w}`);
    for (const a of laid.nodes) for (const b of laid.nodes) if (a !== b) assert.ok(!overlaps(a, b), `${a.key} over ${b.key}`);
    assert.ok(laid.height >= Math.max(...laid.nodes.map((one) => one.y + one.h)));
    // The branch on fail: beside the council where there is room, under it where there is not.
    const council = laid.nodes.find((one) => one.key === 'stay-4')!;
    const back = laid.nodes.find((one) => one.key === 'e2')!;
    assert.equal(laid.narrow, width < NARROW);
    if (laid.narrow) assert.ok(back.y >= council.y + council.h && back.x > council.x, 'under it, a little in');
    else assert.ok(back.x >= council.x + council.w && back.y >= council.y && back.y < council.y + 2 * council.h, 'beside it');
    assert.equal(back.title, '↺ Doing');
  });
}

test('past edges are solid, those to what is expected dashed, and each says its condition', () => {
  const laid = laidOut(path(), 640, { now: 120_000 });
  const into = (key: string) => laid.edges.find((one) => one.key.endsWith(`>${key}`))!;
  assert.equal(into('stay-1').dashed, false);
  assert.deepEqual(into('stay-3').label, ['sent back by conductor']);
  assert.equal(into('e3').dashed, true);
  assert.deepEqual(into('e2').label, ['on fail · 1 round left']);
  assert.ok(laid.edges.some((one) => one.key === 'stay-4>e2'), 'the branch leaves where it is now');
  assert.ok(into('e3').label.join(' ').startsWith('on pass'));
  assert.equal(laid.edges.length, laid.nodes.length - 1, 'one edge into every node but the first');
});

test('where it is now is marked, how long each stay took said, and how each ended in its tone', () => {
  const laid = laidOut(path(), 640, { now: 121_000 });
  const [ready, , review, , now] = laid.nodes;
  assert.equal(ready!.right, '1m 00s');
  assert.equal(ready!.sub, 'added by Ada');
  assert.deepEqual([review!.mark, review!.tone, review!.sub], ['sent back', 'bad', 'shop-reviewer-1']);
  assert.deepEqual([now!.tense, now!.sub, now!.right, now!.said], ['now', 'now · shop-reviewer-1', '2m 00s', '1 reviewer looks it over, 1 to pass']);
  assert.ok(now!.full.includes('then: 1 reviewer looks it over'), now!.full);
  assert.equal(now!.h, NODE_H + 13, 'a line taller for what is to happen there');
  assert.ok(review!.full.includes('sent back: The total is wrong.'), review!.full);
});

test('a node opens its round of the cost, what it asked, or the rule that says the step', () => {
  const laid = laidOut(path(), 640, { now: 0, rounds: [1] });
  const opens = (key: string) => laid.nodes.find((one) => one.key === key)!.opens;
  assert.deepEqual(opens('stay-2'), { round: 1 });
  assert.equal(opens('stay-3'), null, 'a round the cost does not have opens nothing');
  assert.equal(opens('stay-0'), null);
  assert.deepEqual(opens('stay-4'), { rule: 'shop-stages-2' }, 'where it is now opens the rule of what is to happen there');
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
  const before = laidOut(path(), 640, { now: 0 }).nodes.find((one) => one.key === 'stay-4')!;
  const after = laidOut(path('3 reviewers look it over, 2 to pass'), 640, { now: 0 }).nodes.find((one) => one.key === 'stay-4')!;
  assert.equal(before.said, '1 reviewer looks it over, 1 to pass');
  assert.equal(after.said, '3 reviewers look it over, 2 to pass');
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

test('where it is now says what is being done there: live with a pulse, opening the turn, the branch still leaving it', () => {
  const doing = { live: true, sub: 'shop-reviewer-1 reviewing · 1m 05s', said: 'running the tests', full: 'shop-reviewer-1 is reviewing', opens: { turn: 't7', slot: 'shop-reviewer-1' } };
  const laid = laidOut(path(), 640, { now: 0, rounds: [2], doing });
  const now = laid.nodes.find((one) => one.key === 'stay-4')!;
  assert.deepEqual([now.live, now.sub, now.said, now.opens], [true, doing.sub, 'running the tests', { turn: 't7', slot: 'shop-reviewer-1' }]);
  assert.ok(now.full.includes('shop-reviewer-1 is reviewing') && now.full.includes('then: '), now.full);
  assert.ok(laid.edges.some((one) => one.key === 'stay-4>e2'));
  for (const a of laid.nodes) for (const b of laid.nodes) if (a !== b) assert.ok(!overlaps(a, b), `${a.key} over ${b.key}`);
  const quiet = laidOut(path(), 640, { now: 0, doing: { ...doing, live: false, opens: null, said: '' } }).nodes.find((one) => one.key === 'stay-4')!;
  assert.deepEqual([quiet.live, quiet.said], [false, '1 reviewer looks it over, 1 to pass'], 'with nothing reported, what is to happen there');
});

test('on a narrow width the stage opened is given room in place under it, the stages after it moved down by that', () => {
  const plain = laidOut(path(), 390, { now: 100_000 });
  const roomy = laidOut(path(), 390, { now: 100_000, room: { key: 'stay-2', height: 120 } });
  const at = (laid: typeof plain, key: string) => laid.nodes.find((node) => node.key === key)!;
  assert.equal(plain.room, null);
  const room = roomy.room!;
  assert.ok(room.y >= at(roomy, 'stay-2').y + at(roomy, 'stay-2').h, 'under the stage opened');
  assert.ok(room.y + 120 <= at(roomy, 'stay-3').y, 'over the stage after it');
  assert.ok(room.x > 0 && room.x + room.w <= 390, 'a little in, inside the drawing');
  assert.equal(at(roomy, 'stay-2').y, at(plain, 'stay-2').y, 'nothing before it moved');
  for (const key of ['stay-3', 'stay-4', 'e3', 'e4']) assert.ok(at(roomy, key).y - at(plain, key).y >= 120, `${key} moved down past the room`);
  assert.ok(roomy.height - plain.height >= 120);
  // Under a branch, after the branches of the node it leaves; and on a wide width, none: it is under the drawing.
  const branch = laidOut(path(), 390, { now: 100_000, room: { key: 'e2', height: 50 } });
  assert.ok(branch.room!.y >= at(branch, 'e2').y + at(branch, 'e2').h);
  assert.equal(laidOut(path(), NARROW + 200, { now: 100_000, room: { key: 'stay-2', height: 120 } }).room, null);
});
