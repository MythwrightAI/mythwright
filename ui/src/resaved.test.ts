import assert from 'node:assert/strict';
import { test } from 'node:test';
import { followed, followedFiles, goneSaid, heardOf, stampOf, versioned, whole } from './resaved.ts';
import type { Heard, Listed } from './resaved.ts';

const listing: Listed[] = [
  { path: 'docs/models/ship.gltf', size: 900, modified: 1000 },
  { path: 'docs/models/ship.bin', size: 4800, modified: 1000 },
  { path: 'docs/models/textures/hull.png', size: 120, modified: 1000 },
  { path: 'docs/models/crate.glb', size: 2000, modified: 1000 },
  { path: 'docs/map.png', size: 64, modified: 1000 },
];
const ship = followedFiles('docs/models/ship.gltf', ['docs/models/ship.bin', 'docs/models/textures/hull.png', 'docs/models/ship.bin']);
const keyOf = (files: string[], heard: Record<string, Heard>, listed: Listed[] | undefined = listing) => followed('shop', files, heard, listed).key;
const heard = (path: string, data: Record<string, unknown>, seq = 1): Record<string, Heard> => ({ [`shop:${path}`]: heardOf({ path, ...data }, seq)! });

test('a view follows its file and the files beside it that it reads, each once', () => {
  assert.deepEqual(ship, ['docs/models/ship.gltf', 'docs/models/ship.bin', 'docs/models/textures/hull.png']);
  assert.deepEqual(followedFiles('docs/map.png'), ['docs/map.png']);
  assert.deepEqual(followedFiles('a.gltf', ['a.gltf', 'a.bin']), ['a.gltf', 'a.bin'], 'a file that names itself is followed once');
});

test('what a change says of its file is how large it is and when it was written, or that it is gone', () => {
  assert.deepEqual(heardOf({ path: 'a.png', change: 'modified', size: 10, modified: 5 }, 7), { size: 10, modified: 5, seq: 7 });
  assert.equal(heardOf({ path: 'a.png', change: 'removed' }, 7), 'removed');
  assert.deepEqual(heardOf({ path: 'a.png', change: 'added' }, 7), { size: null, modified: null, seq: 7 }, 'a change that says nothing of its size is still a change');
  assert.equal(heardOf({ project: 'shop', changed: 400 } as never, 7), null, 'so many changes that none is said of a file');
  assert.equal(heardOf(null, 7), null);
});

test('a change to the open file concerns it, and a change to any other file does not', () => {
  const at = keyOf(['docs/map.png'], {});
  assert.equal(keyOf(['docs/map.png'], heard('docs/models/crate.glb', { change: 'modified', size: 2100, modified: 2000 })), at, 'another file of its folder');
  assert.equal(keyOf(['docs/map.png'], { 'depot:docs/map.png': { size: 70, modified: 2000, seq: 1 } }), at, 'the same path in another project');
  assert.notEqual(keyOf(['docs/map.png'], heard('docs/map.png', { change: 'modified', size: 70, modified: 2000 })), at);
  // Said again just as the listing has it, it is the same version: not read again.
  assert.equal(keyOf(['docs/map.png'], heard('docs/map.png', { change: 'modified', size: 64, modified: 1000 })), at);
});

test("a change to a glTF's buffer or picture concerns it, and one to a file it does not read does not", () => {
  const at = keyOf(ship, {});
  assert.notEqual(keyOf(ship, heard('docs/models/ship.bin', { change: 'modified', size: 5000, modified: 2000 })), at, 'its buffer');
  assert.notEqual(keyOf(ship, heard('docs/models/textures/hull.png', { change: 'modified', size: 130, modified: 2000 })), at, 'its picture');
  assert.notEqual(keyOf(ship, heard('docs/models/ship.bin', { change: 'removed' })), at, 'its buffer gone');
  assert.equal(keyOf(ship, heard('docs/models/crate.glb', { change: 'modified', size: 2100, modified: 2000 })), at, 'a model beside it');
  assert.equal(keyOf(ship, heard('docs/map.png', { change: 'modified', size: 70, modified: 2000 })), at, 'a picture it does not name');
});

test('a file heard to be gone is gone until it is heard of again, and so is one the listing does not have', () => {
  const gone = followed('shop', ['docs/map.png'], heard('docs/map.png', { change: 'removed' }), listing).own;
  assert.equal(gone.there, false);
  const back = followed('shop', ['docs/map.png'], heard('docs/map.png', { change: 'added', size: 64, modified: 3000 }), listing).own;
  assert.deepEqual([back.there, back.size, back.told], [true, 64, true]);
  assert.equal(stampOf(undefined, undefined, true).there, false, 'not listed');
  assert.equal(stampOf(undefined, undefined, false).there, null, 'nothing known yet: the listing is not read');
  assert.match(goneSaid('docs/map.png'), /^map\.png is not there any more: .*Put it back where it was/);
});

test('what was read is drawn only where it is as large as the daemon last said, which it is not while a program is still writing it', () => {
  const told = stampOf({ size: 4000, modified: 2, seq: 1 }, undefined, true);
  assert.equal(whole(4000, told), true);
  assert.equal(whole(1500, told), false, 'it changed again while it was read: the next change is drawn');
  // A file of whose size nothing was said as it changed, or only listed, is drawn as it was read.
  assert.equal(whole(1500, stampOf(undefined, { path: 'a', size: 4000, modified: 1 }, true)), true);
  assert.equal(whole(1500, stampOf({ size: null, modified: null, seq: 3 }, undefined, true)), true);
});

test("a version of a file is asked for at an address of its own, which the browser has kept nothing of", () => {
  assert.equal(versioned('/api/projects/shop/raw?path=a.png', '1000.64'), '/api/projects/shop/raw?path=a.png&v=1000.64');
  assert.equal(versioned('/api/projects/shop/raw?path=a.png', ''), '/api/projects/shop/raw?path=a.png');
  assert.notEqual(keyOf(['docs/map.png'], heard('docs/map.png', { change: 'modified', size: 64, modified: 1001 })), keyOf(['docs/map.png'], {}), 'saved again as large as it was');
});
