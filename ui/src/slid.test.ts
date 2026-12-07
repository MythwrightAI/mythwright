import assert from 'node:assert/strict';
import { test } from 'node:test';
import { arrangementOf, cut, flight, goesOn, leaves, moved, shownIn, slidNow } from './slid.ts';
import type { Box } from './slid.ts';

const box = (left: number, top: number, width = 200, height = 60): Box => ({ left, top, width, height });
const boxes = (pairs: [string, Box][]) => new Map(pairs);

test('a card that changed columns moved by how far it was from where it is now', () => {
  const before = boxes([['shop-1', box(20, 100)], ['shop-2', box(20, 170)], ['shop-3', box(240, 100)]]);
  const after = boxes([['shop-1', box(240, 170)], ['shop-2', box(20, 100)], ['shop-3', box(240, 100)]]);
  assert.deepEqual(moved(before, after), [
    { id: 'shop-1', x: -220, y: -70 },
    // The card it left closes up.
    { id: 'shop-2', x: 0, y: 70 },
  ]);
});

test('nothing moved is nothing, and less than a pixel is nothing', () => {
  const same = boxes([['a', box(0, 0)]]);
  assert.deepEqual(moved(same, same), []);
  assert.deepEqual(moved(same, boxes([['a', box(0.4, 0.6)]])), []);
  assert.deepEqual(moved(new Map(), new Map()), []);
});

test('a card on the page only once goes at once: added, taken away, in a column folded or a view held to fewer', () => {
  assert.deepEqual(moved(boxes([['a', box(0, 0)]]), boxes([['b', box(0, 80)]])), []);
});

test('a card out of sight either time goes at once', () => {
  const view = box(0, 0, 1000, 600);
  assert.deepEqual(moved(boxes([['a', box(20, 100)]]), boxes([['a', box(240, 900)]]), view), [], 'into a column scrolled far');
  assert.deepEqual(moved(boxes([['a', box(20, -400)]]), boxes([['a', box(240, 100)]]), view), [], 'from far');
  assert.deepEqual(moved(boxes([['a', box(20, 100)]]), boxes([['a', box(240, 550)]]), view), [{ id: 'a', x: -220, y: -450 }], 'partly in sight is in sight');
});

test('nothing under the pointer moves: a card it is on, or one coming to where it is', () => {
  const before = boxes([['a', box(20, 100)], ['b', box(20, 170)]]);
  const after = boxes([['a', box(240, 100)], ['b', box(20, 100)]]);
  assert.deepEqual(moved(before, after, null, { x: 30, y: 110 }), [], 'a leaves from under it, b comes to it');
  assert.deepEqual(moved(before, after, null, { x: 30, y: 190 }), [{ id: 'a', x: -220, y: 0 }], 'b leaves from under it');
  assert.deepEqual(moved(before, after, null, { x: 900, y: 900 }), [{ id: 'a', x: -220, y: 0 }, { id: 'b', x: 0, y: 70 }]);
});

test('the arrangement of the cards is one word, another for any card elsewhere or in another order', () => {
  const one = arrangementOf([['ready', ['a', 'b']], ['doing', []]]);
  assert.equal(one, 'ready:a,b\ndoing:');
  assert.notEqual(one, arrangementOf([['ready', ['b', 'a']], ['doing', []]]));
  assert.notEqual(one, arrangementOf([['ready', ['a']], ['doing', ['b']]]));
});

test('a card is flown over the page where where it was is outside the list it is in now', () => {
  const list = box(240, 80, 220, 500);
  assert.equal(leaves(box(250, 300), list), false, 'within its column');
  assert.equal(leaves(box(20, 300), list), true, 'from another column');
  assert.equal(leaves(box(250, 560), list), true, 'from below what the list shows');
});

test('a card that went to another column slides however the pointer stands; one closing up in its own column under it goes at once', () => {
  const before = boxes([['a', box(20, 100)], ['b', box(20, 170)]]);
  const after = boxes([['a', box(240, 100)], ['b', box(20, 100)]]);
  const resting = { x: 30, y: 110 };
  assert.deepEqual(moved(before, after, null, resting, new Set(['a'])), [{ id: 'a', x: -220, y: 0 }], 'let go where the pointer still is, and taken on by the fleet');
  assert.deepEqual(moved(before, after, null, { x: 250, y: 110 }, new Set(['a'])), [{ id: 'a', x: -220, y: 0 }, { id: 'b', x: 0, y: 70 }], 'coming to where the pointer rests');
});

test('a card still on its way waits to land, and every other card that moved slides now', () => {
  const all = [{ id: 'a', x: -220, y: 0 }, { id: 'b', x: 0, y: 70 }];
  assert.deepEqual(slidNow(all, new Set(['a'])), [{ id: 'b', x: 0, y: 70 }]);
  assert.deepEqual(slidNow(all, new Set()), all);
});

test('a card that lands where it is no longer drawn goes on from where it landed, and one that lands where it is stays', () => {
  const inReady = box(240, 100);
  assert.deepEqual(goesOn('a', inReady, box(460, 100)), { id: 'a', x: -220, y: 0 }, 'taken on to Doing while it was on its way to Ready');
  assert.equal(goesOn('a', inReady, box(240, 100.4)), null, 'there already');
  assert.equal(goesOn('a', inReady, box(460, 2000), box(0, 0, 1000, 600)), null, 'gone on out of sight: it is there at once');
});

test('a card that went to another column is let through from out of sight, for its flight to say where it flies', () => {
  const view = box(0, 0, 1000, 600);
  const far = moved(boxes([['a', box(20, -400)]]), boxes([['a', box(240, 100)]]), view, null, new Set(['a']));
  assert.deepEqual(far, [{ id: 'a', x: -220, y: -500 }]);
  assert.deepEqual(moved(boxes([['b', box(20, -400)]]), boxes([['b', box(20, 100)]]), view, null, new Set()), [], 'one closing up in its own column out of sight goes at once, as before');
});

test('two boxes share what both cover, and nothing where they do not meet', () => {
  assert.deepEqual(cut(box(0, 0, 100, 100), box(50, 60, 100, 100)), box(50, 60, 50, 40));
  assert.equal(cut(box(0, 0, 100, 100), box(100, 0, 50, 50)), null);
  assert.equal(shownIn(box(0, 0, 100, 100), box(0, 50, 100, 100)), 0.5);
  assert.equal(shownIn(box(0, 0, 100, 100), null), 0);
});

test('a card flies as it always did between two places in sight', () => {
  const backlog = box(20, 120, 220, 480);
  const ready = box(260, 120, 220, 480);
  assert.deepEqual(flight(box(28, 200), backlog, box(268, 300), ready), { from: box(28, 200), to: box(268, 300), shownFrom: 1, shownTo: 1 });
});

test('a card from a part of its column scrolled away enters at the edge it is beyond, faded in from there', () => {
  const backlog = box(20, 120, 220, 480);
  const ready = box(260, 120, 220, 480);
  assert.deepEqual(flight(box(28, -300), backlog, box(268, 300), ready), { from: box(28, 120), to: box(268, 300), shownFrom: 0, shownTo: 1 }, 'from above');
  assert.deepEqual(flight(box(28, 900), backlog, box(268, 300), ready), { from: box(28, 540), to: box(268, 300), shownFrom: 0, shownTo: 1 }, 'from below');
  assert.deepEqual(flight(box(28, 90), backlog, box(268, 300), ready), { from: box(28, 120), to: box(268, 300), shownFrom: 0.5, shownTo: 1 }, 'half out of sight');
});

test('a card going to a part of a column scrolled away leaves at its edge in sight, fading there', () => {
  const backlog = box(20, 120, 220, 480);
  const ready = box(260, 120, 220, 480);
  assert.deepEqual(flight(box(28, 200), backlog, box(268, 1400), ready), { from: box(28, 200), to: box(268, 540), shownFrom: 1, shownTo: 0 });
  assert.deepEqual(flight(box(28, 200), backlog, box(268, 570), ready), { from: box(28, 200), to: box(268, 540), shownFrom: 1, shownTo: 0.5 });
});

test('no card flies where neither end is in sight, or a column is out of sight sideways', () => {
  const backlog = box(20, 120, 220, 480);
  const ready = box(260, 120, 220, 480);
  assert.equal(flight(box(28, -300), backlog, box(268, 1400), ready), null);
  assert.equal(flight(box(28, 200), backlog, box(268, 300), null), null);
  assert.equal(flight(box(28, 200), null, box(268, 300), ready), null);
});
