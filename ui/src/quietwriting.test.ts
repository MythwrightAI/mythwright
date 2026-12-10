import assert from 'node:assert/strict';
import { test } from 'node:test';
import { AWAKE, STIRRED, overOpen, stirred } from './quietwriting.ts';
import type { Quiet, Stir } from './quietwriting.ts';
import { railHiddenOf } from './railshown.ts';

const typed = (more: Partial<Extract<Stir, { kind: 'typed' }>> = {}): Stir => ({ kind: 'typed', writer: true, fades: true, over: false, ...more });
const quietAt = (x: number, y: number): Quiet => ({ quiet: true, from: { x, y }, pointer: { x, y } });

test('typing in a long-form writer quiets the frame, from where the pointer was', () => {
  const seen = stirred(AWAKE, { kind: 'moved', x: 10, y: 20 });
  assert.deepEqual(seen, { quiet: false, from: null, pointer: { x: 10, y: 20 } }, 'moving while awake only says where the pointer is');
  assert.deepEqual(stirred(seen, typed()), quietAt(10, 20));
  assert.deepEqual(stirred(AWAKE, typed()), { quiet: true, from: null, pointer: null }, 'the pointer never seen: from where it is next seen');
});

test('typing anywhere else, with the setting kept as stays, or with a dialog or a menu open, quiets nothing', () => {
  for (const one of [typed({ writer: false }), typed({ fades: false }), typed({ over: true })]) assert.deepEqual(stirred(AWAKE, one), AWAKE, JSON.stringify(one));
});

test('a menu or a dialog kept on the page while hidden keeps nothing in sight; one shown does', () => {
  // Stands in for an element: `closest('[hidden]')` finds itself or an ancestor marked hidden.
  const element = (hidden: boolean) => ({ closest: (selector: string) => (selector === '[hidden]' && hidden ? {} : null) });
  assert.equal(overOpen([]), false, 'nothing found');
  assert.equal(overOpen([element(true)]), false, 'the Paste as menu waiting, hidden, beside the writer');
  assert.equal(overOpen([element(true), element(false)]), true, 'a hidden menu and a dialog shown');
  assert.equal(overOpen([element(false)]), true, 'a menu shown');
});

test('more typing keeps it quiet, and from where it went quiet', () => {
  const quiet = quietAt(10, 20);
  assert.equal(stirred(quiet, typed()), quiet);
  assert.equal(stirred(quiet, typed({ writer: false })), quiet);
});

test('the pointer moved far enough brings the frame back at once; a hand resting on it does not', () => {
  const quiet = quietAt(100, 100);
  const rested = stirred(quiet, { kind: 'moved', x: 101, y: 102 });
  assert.equal(rested.quiet, true, 'moved less than STIRRED');
  assert.deepEqual(rested.from, { x: 100, y: 100 }, 'still measured from where it went quiet');
  assert.equal(stirred(rested, { kind: 'moved', x: 100 + STIRRED, y: 100 }).quiet, false, 'drifted as far as STIRRED');
  assert.deepEqual(stirred(quiet, { kind: 'moved', x: 300, y: 40 }), { quiet: false, from: null, pointer: { x: 300, y: 40 } });
});

test('quiet before the pointer was seen, its first move is where it is measured from', () => {
  const quiet = stirred(AWAKE, typed());
  const first = stirred(quiet, { kind: 'moved', x: 50, y: 50 });
  assert.deepEqual(first, quietAt(50, 50));
  assert.equal(stirred(first, { kind: 'moved', x: 80, y: 50 }).quiet, false);
});

test('a press, Escape, leaving the writer or the setting made stays wakes it, and wakes nothing awake', () => {
  assert.deepEqual(stirred(quietAt(1, 2), { kind: 'woken' }), { quiet: false, from: null, pointer: { x: 1, y: 2 } });
  assert.equal(stirred(AWAKE, { kind: 'woken' }), AWAKE);
});

test('the rail is hidden only where this browser kept it so', () => {
  for (const [saved, hidden] of [['hidden', true], ['shown', false], [null, false], ['', false], ['closed', false]] as const) assert.equal(railHiddenOf(saved), hidden, String(saved));
});
