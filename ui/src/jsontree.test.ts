import assert from 'node:assert/strict';
import { test } from 'node:test';
import { copyOf, countSays, hasTree, isOpen, leafOf, linesIn, OPEN_TO, SAYS_AT_MOST, shownOf, turnedWith } from './jsontree.ts';

test('an object’s fields and a list’s items are its lines, each object or list a branch with its count', () => {
  const lines = linesIn({ name: 'shop', fields: [{ a: 1 }, { b: 2 }], meta: {}, ok: true, gone: null });
  assert.deepEqual(
    lines.map((one) => [one.key, one.kind, one.depth]),
    [
      ['name', 'leaf', 1],
      ['fields', 'branch', 1],
      ['meta', 'branch', 1],
      ['ok', 'leaf', 1],
      ['gone', 'leaf', 1],
    ],
  );
  const fields = lines[1]!;
  assert.ok(fields.kind === 'branch');
  assert.equal(countSays(fields), '[2]');
  assert.deepEqual(
    linesIn(fields.value, fields.path, 2).map((one) => [one.key, one.depth]),
    [
      ['0', 2],
      ['1', 2],
    ],
  );
  const meta = lines[2]!;
  assert.ok(meta.kind === 'branch');
  assert.equal(countSays(meta), '{0}');
});

test('no two keys come to one path, whatever the keys hold', () => {
  const lines = linesIn({ 'a/b': 1, a: { b: 2 } });
  const inner = lines[1]!;
  assert.ok(inner.kind === 'branch');
  const paths = [lines[0]!.path, ...linesIn(inner.value, inner.path, 2).map((one) => one.path)];
  assert.equal(new Set(paths).size, 2, paths.join(' '));
});

test('a value says itself as JSON writes it, a long string cut with its whole kept', () => {
  assert.deepEqual(leafOf('two\nlines'), { says: '"two\\nlines"', whole: 'two\nlines', type: 'string' });
  assert.deepEqual(leafOf(3), { says: '3', whole: '3', type: 'number' });
  assert.deepEqual(leafOf(false), { says: 'false', whole: 'false', type: 'boolean' });
  assert.deepEqual(leafOf(null), { says: 'null', whole: 'null', type: 'null' });
  const long = 'x'.repeat(SAYS_AT_MOST * 2);
  const said = leafOf(long);
  assert.equal(said.says.length, SAYS_AT_MOST + 1);
  assert.ok(said.says.endsWith('…'));
  assert.equal(said.whole, long);
});

test('the first two levels are unfolded, and a turned line is the other way until turned back', () => {
  assert.equal(OPEN_TO, 2);
  const none = new Set<string>();
  assert.equal(isOpen('/a', 1, none), true);
  assert.equal(isOpen('/a/b', 2, none), true);
  assert.equal(isOpen('/a/b/c', 3, none), false);
  const turned = turnedWith(turnedWith(none, '/a'), '/a/b/c');
  assert.equal(isOpen('/a', 1, turned), false);
  assert.equal(isOpen('/a/b/c', 3, turned), true);
  assert.equal(isOpen('/a', 1, turnedWith(turned, '/a')), true);
});

test('Copy gives the JSON whichever way it is shown, and a string as it is', () => {
  assert.equal(copyOf({ a: [1, 'b'] }), '{\n  "a": [\n    1,\n    "b"\n  ]\n}');
  assert.equal(copyOf('plain words'), 'plain words');
  assert.equal(copyOf(4), '4');
});

test('only an object or a list with something in it has a tree, and a word kept that is not Tree is Raw', () => {
  assert.deepEqual([{ a: 1 }, [1], {}, [], 'a', 1, null].map(hasTree), [true, true, false, false, false, false, false]);
  assert.deepEqual(['tree', 'raw', 'other', null, undefined].map(shownOf), ['tree', 'raw', 'raw', 'raw', 'raw']);
});
