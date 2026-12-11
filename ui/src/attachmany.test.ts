import assert from 'node:assert/strict';
import { test } from 'node:test';
import { askedSaid, asksFirst, cameSaid, inMessages, megabytes, overTheMost, queueSaid } from './attachmany.ts';

const MB = 1024 * 1024;

test('more files than the setting says are asked about first, as many are not, and off never asks', () => {
  const cases: [number, string, boolean][] = [
    [10, '10', false],
    [11, '10', true],
    [1000, '10', true],
    [5, '5', false],
    [6, '5', true],
    [49, '50', false],
    [1000, 'off', false],
    // A word that is no number is read as the usual ten.
    [11, 'many', true],
    [10, '', false],
  ];
  for (const [count, word, asks] of cases) assert.equal(asksFirst(count, word), asks, `${count} past ${word}`);
  assert.equal(askedSaid(23), 'Attach 23 files?');
});

test('a file over the most is named with its size in one line, and the rest go in their order', () => {
  const files = [
    { name: 'a.png', size: 10 },
    { name: 'hamlet_on_mountainous_ground.png', size: 41 * MB },
    { name: 'b.png', size: 32 * MB },
    { name: 'scan.tiff', size: 32 * MB + 1 },
  ];
  const { going, said } = overTheMost(files, 32 * MB);
  assert.deepEqual(
    going.map((one) => one.name),
    ['a.png', 'b.png'],
  );
  assert.equal(said, 'hamlet_on_mountainous_ground.png is 41 MB, scan.tiff is 33 MB: the most is 32 MB.');
  assert.deepEqual(overTheMost([{ name: 'a.png', size: 1 }], 32 * MB), { going: [{ name: 'a.png', size: 1 }], said: null });
  assert.equal(overTheMost([{ name: '', size: 40 * MB }], 32 * MB).said, 'A file is 40 MB: the most is 32 MB.');
  assert.equal(megabytes(32 * MB), '32 MB');
});

test('the line says which file of how many is on its way, never past the last', () => {
  assert.equal(queueSaid(0, 23), 'Attaching 1 of 23');
  assert.equal(queueSaid(3, 23), 'Attaching 4 of 23');
  assert.equal(queueSaid(23, 23), 'Attaching 23 of 23');
});

test('how far a file has come is a share of it, or that it waits', () => {
  assert.equal(cameSaid(0, 100, false), 'Waiting');
  assert.equal(cameSaid(0, 0, true), 'Sending');
  assert.equal(cameSaid(50, 200, true), '25%');
  assert.equal(cameSaid(300, 200, true), '100%');
});

test('what is attached goes as messages that carry no more than a message may', () => {
  const ids = Array.from({ length: 23 }, (_, nth) => nth);
  assert.deepEqual(
    inMessages(ids, 10).map((one) => one.length),
    [10, 10, 3],
  );
  assert.deepEqual(inMessages([], 10), [[]]);
  assert.deepEqual(inMessages([1, 2], 10), [[1, 2]]);
  assert.deepEqual(
    inMessages([1, 2, 3], 0).map((one) => one.length),
    [1, 1, 1],
  );
});
