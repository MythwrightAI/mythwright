import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Entry } from './api.ts';
import { FIRST, byFolder, moreSays, turnedIn } from './repotree.ts';

const entry = (path: string, dir = false): Entry => ({ path, name: path.split('/').pop()!, dir, size: 1, modified: 0 });

test('what is in each folder is listed under it, folders first and then files, each by name', () => {
  const entries = [entry('notes/weeks', true), entry('README.md'), entry('notes', true), entry('notes/days', true), entry('notes/b.md'), entry('notes/a.md'), entry('src', true), entry('notes/days/1.md')];
  const under = byFolder(entries);
  assert.deepEqual(under.get('')!.map((one) => one.name), ['notes', 'src', 'README.md']);
  assert.deepEqual(under.get('notes')!.map((one) => one.name), ['days', 'weeks', 'a.md', 'b.md']);
  assert.deepEqual(under.get('notes/days')!.map((one) => one.name), ['1.md']);
  assert.equal(under.get('src'), undefined, 'an empty folder holds nothing');
});

test('a folder turned is unfolded where it was folded and folded where it was not, the others as they were', () => {
  assert.deepEqual(turnedIn([], 'notes'), ['notes']);
  assert.deepEqual(turnedIn(['notes', 'src'], 'notes'), ['src']);
  assert.deepEqual(turnedIn(['src'], 'notes/days'), ['src', 'notes/days']);
});

test('a folder of a great many entries offers the next of them, and says how many are left', () => {
  assert.equal(moreSays(12), 'Show 12 more');
  assert.equal(moreSays(FIRST), `Show ${FIRST} more`);
  assert.equal(moreSays(FIRST * 3), `Show ${FIRST} more of ${FIRST * 3}`);
});
