import assert from 'node:assert/strict';
import { test } from 'node:test';
import { heardFrom, scrubbed, speedFor, stateSaid, stopAfter, toldAs } from './simproto.ts';
import type { SimState } from './simproto.ts';

/** The product's id, as `/api/meta` says it; any word does for the cases. */
const K = 'factory';
const still: SimState = { playing: false, step: null, steps: null, speed: null, speeds: null, n: null, at: null };

test('a page that follows the protocol is heard by its state, and what it did not say is nothing', () => {
  assert.deepEqual(heardFrom({ [K]: 'sim', state: { playing: true, step: 2, speed: 5, n: 40 } }, K), {
    dialect: 'sim',
    state: { playing: true, step: 2, steps: null, speed: 5, speeds: null, n: 40, at: null },
  });
  const said = heardFrom({ [K]: 'sim', state: { playing: 'yes', steps: 6, speeds: [1, 'x', 5, 20], at: 1.4 } }, K);
  assert.deepEqual(said?.state, { playing: false, step: null, steps: 6, speed: null, speeds: [1, 5, 20], n: null, at: 1 });
});

test('a visual made before the protocol is heard by where it said it is', () => {
  assert.deepEqual(heardFrom({ visual: 'time', at: 0.25, playing: true }, K), { dialect: 'visual', state: { ...still, playing: true, at: 0.25 } });
  assert.equal(heardFrom({ visual: 'time' }, K), null);
});

test('anything else a frame says is no state', () => {
  for (const said of [null, 'sim', 3, {}, { [K]: 'sim' }, { [K]: 'sim', do: 'toggle' }, { [K]: 'other', state: {} }, { visual: 'play' }]) {
    assert.equal(heardFrom(said, K), null, JSON.stringify(said));
  }
});

test('a page of the protocol is told what to do by its word, with a value where there is one', () => {
  assert.deepEqual(toldAs(K, 'sim', 'toggle', still), { [K]: 'sim', do: 'toggle' });
  assert.deepEqual(toldAs(K, 'sim', 'speed', still, 5), { [K]: 'sim', do: 'speed', value: 5 });
  assert.deepEqual(toldAs(K, 'sim', 'next', still), { [K]: 'sim', do: 'next' });
});

test('a visual of the older tongue is told play, pause and where to go, and nothing it does not know', () => {
  assert.deepEqual(toldAs(K, 'visual', 'toggle', still), { visual: 'play' });
  assert.deepEqual(toldAs(K, 'visual', 'toggle', { ...still, playing: true }), { visual: 'pause' });
  assert.deepEqual(toldAs(K, 'visual', 'seek', still, 0.4), { visual: 'seek', at: 0.4 });
  assert.deepEqual(toldAs(K, 'visual', 'restart', still), { visual: 'seek', at: 0 });
  for (const what of ['step', 'next', 'prev', 'speed'] as const) assert.equal(toldAs(K, 'visual', what, still, 2), null, what);
  assert.equal(toldAs(K, 'visual', 'seek', still), null);
});

test('1, 2 and 3 name the speeds a page said it has, and are the figure itself where it said none', () => {
  const speeds = { ...still, speeds: [1, 5, 20] };
  assert.deepEqual([1, 2, 3].map((level) => speedFor(speeds, level)), [1, 5, 20]);
  assert.equal(speedFor({ ...still, speeds: [1, 4] }, 3), 4);
  assert.equal(speedFor(still, 2), 2);
});

test('scrubbing goes by a share of the whole, held between the ends, and only where the page says how far through it is', () => {
  assert.equal(scrubbed({ ...still, at: 0.5 }, 0.05), 0.55);
  assert.equal(scrubbed({ ...still, at: 0.02 }, -0.05), 0);
  assert.equal(scrubbed({ ...still, at: 0.99 }, 0.05), 1);
  assert.equal(scrubbed(still, 0.05), null);
});

test('the line beside a page says whether it plays, the step and how fast', () => {
  assert.equal(stateSaid({ ...still, playing: true, step: 2, steps: 5, speed: 5 }), 'Playing · step 2 of 5 · speed 5×');
  assert.equal(stateSaid({ ...still, step: 3 }), 'Paused · step 3');
  assert.equal(stateSaid({ ...still, at: 0.42 }), 'Paused · 42% through');
});

test("]v and [v go one visual on or back, from where the page is read where none has the keyboard, and stop at either end", () => {
  assert.equal(stopAfter(3, 0, 1), 1);
  assert.equal(stopAfter(3, 2, 1), null);
  assert.equal(stopAfter(3, 0, -1), null);
  assert.equal(stopAfter(3, null, 1, 1), 1);
  assert.equal(stopAfter(3, null, -1, 1), 0);
  assert.equal(stopAfter(3, null, -1, 0), null);
  assert.equal(stopAfter(3, null, 1, 3), null);
  assert.equal(stopAfter(0, null, 1), null);
});
