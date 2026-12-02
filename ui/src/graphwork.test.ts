import assert from 'node:assert/strict';
import { test } from 'node:test';
import { alongOf, merged, Working } from './graphwork.ts';
import type { Asked, Told } from './graphwork.ts';

/** A ring of `n` things, each linked to the next, asked as the page asks. */
function ring(n: number, more: Partial<Asked> = {}): Asked {
  const ids = Array.from({ length: n }, (_, i) => `n${i}`);
  const links = new Int32Array(ids.flatMap((_, i) => [i, (i + 1) % n]));
  return { asked: 1, ids, links, dims: 2, seed: 1, ...more };
}

/** Each step it takes until it has nothing more to say, with a clock that moves a millisecond each time it is read. */
function steps(working: Working): Told[] {
  let clock = 0;
  const told: Told[] = [];
  for (let n = 0; n < 10_000 && working.busy; n++) {
    const one = working.step(() => clock++, 3);
    if (one) told.push(one);
  }
  return told;
}

test('a graph laid out for the first time is handed over only once still, how far along it is said meanwhile', () => {
  const working = new Working();
  working.ask(ring(30));
  const told = steps(working);
  const handed = told.filter((one) => one.pos);
  assert.equal(handed.length, 1, 'where each stands, once');
  assert.ok(handed[0]!.settled && handed[0]!.pos!.length === 60);
  const along = told.filter((one) => !one.pos).map((one) => one.along);
  assert.ok(along.length > 5, 'how far along, as it went');
  assert.ok(along.every((one, i) => one >= (along[i - 1] ?? 0) && one < 1), 'only ever further along');
  assert.equal(working.busy, false, 'nothing more once still');
  assert.equal(working.step(() => 0), null);
});

test('a graph read again moves from where its things stood, and is handed over as it moves', () => {
  const working = new Working();
  working.ask(ring(30));
  const first = steps(working).at(-1)!.pos!;
  const stood = { ids: ring(30).ids, pos: first };
  const more = ring(31, { asked: 2, was: stood });
  more.links = new Int32Array([...ring(30).links, 30, 4]);
  working.ask(more);
  const told = steps(working);
  assert.ok(told.length > 1 && told.every((one) => one.pos && one.asked === 2), 'each step handed over as it moves');
  assert.ok(told.at(-1)!.settled && !told.slice(0, -1).some((one) => one.settled));
  const [x, y] = [told[0]!.pos![60]!, told[0]!.pos![61]!];
  assert.ok(Math.hypot(x - first[8]!, y - first[9]!) < 60, 'the new thing begins beside what it is linked to');
});

test('the graph as it was left is handed over at once, still, where it stood', () => {
  const working = new Working();
  working.ask(ring(12));
  const first = steps(working).at(-1)!.pos!;
  working.ask(ring(12, { asked: 3, was: { ids: ring(12).ids, pos: first }, still: true }));
  const told = steps(working);
  assert.equal(told.length, 1);
  assert.deepEqual([...told[0]!.pos!], [...first]);
  assert.ok(told[0]!.settled);
});

test('how far along a layout is goes from nought, hot, to one, still', () => {
  assert.equal(alongOf(1), 0);
  assert.ok(alongOf(0.03) > 0.4 && alongOf(0.03) < 0.6);
  assert.equal(alongOf(0.0001), 1);
});

test('where things stood is kept of what was filtered out, the newer place of what was in both', () => {
  const older = { ids: ['a', 'b', 'c'], pos: new Float32Array([1, 1, 2, 2, 3, 3]) };
  const newer = { ids: ['b', 'd'], pos: new Float32Array([20, 20, 40, 40]) };
  const both = merged(newer, older, 2);
  assert.deepEqual(both.ids, ['b', 'd', 'a', 'c']);
  assert.deepEqual([...both.pos], [20, 20, 40, 40, 1, 1, 3, 3]);
  assert.deepEqual(merged(newer, null, 2), newer);
  const unplaced = merged({ ids: ['b', 'e'], pos: new Float32Array([5, 5, NaN, NaN]) }, older, 2);
  assert.deepEqual(unplaced.ids, ['b', 'a', 'c'], 'a place not yet worked out is none');
});
