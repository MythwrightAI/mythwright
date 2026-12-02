import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileName, held, matches, opened, opensFile, pieces, readerSaid, stepped } from './machinefile.ts';

const projects = [
  { id: 'shop', path: '/home/ada/shop' },
  { id: 'shop-docs', path: '/home/ada/shop/docs' },
];

test('only words say where a file is, as somebody chose over what the table declared', () => {
  assert.equal(opensFile({ kind: 'text' }), false);
  assert.equal(opensFile({ kind: 'text', file: true }), true);
  assert.equal(opensFile({ kind: 'text', file: true, file_chosen: false }), false);
  assert.equal(opensFile({ kind: 'text', file_chosen: true }), true);
  assert.equal(opensFile({ kind: 'number', file: true, file_chosen: true }), false);
});

test("a path in a project's folder opens as that project's file, one from where it is as the table's project's, any other as the machine's", () => {
  assert.deepEqual(opened('/srv/runs/x.log', 'shop', projects), { kind: 'machine', path: '/srv/runs/x.log' });
  assert.deepEqual(opened('  /srv/runs/x.log\n'.trimEnd(), 'shop', projects), { kind: 'machine', path: '/srv/runs/x.log' });
  assert.deepEqual(opened('/home/ada/shop/logs/x.log', undefined, projects), { kind: 'file', project: 'shop', path: 'logs/x.log' });
  // The project whose folder is deepest is the one it is of.
  assert.deepEqual(opened('/home/ada/shop/docs/a.md', undefined, projects), { kind: 'file', project: 'shop-docs', path: 'a.md' });
  // A folder whose name only begins as a project's is no part of it.
  assert.deepEqual(opened('/home/ada/shopping/x.log', undefined, projects), { kind: 'machine', path: '/home/ada/shopping/x.log' });
  assert.deepEqual(opened('./logs/x.log', 'shop', projects), { kind: 'file', project: 'shop', path: 'logs/x.log' });
  assert.equal(opened('logs/x.log', undefined, projects), null);
  assert.equal(opened('   ', 'shop', projects), null);
  assert.equal(opened('two\nlines', 'shop', projects), null);
  assert.deepEqual(opened('C:\\runs\\x.log', 'shop', projects), { kind: 'machine', path: 'C:\\runs\\x.log' });
  assert.equal(fileName('/srv/runs/x.log'), 'x.log');
  assert.equal(fileName('C:\\runs\\x.log'), 'x.log');
});

test('what arrives is put after what is held where it follows on, before it where it ends there, and in its place otherwise', () => {
  const first = held(null, { size: 100, from: 90, upto: 100, text: 'tenletters', binary: false });
  assert.deepEqual(first, { from: 90, upto: 100, size: 100, text: 'tenletters' });
  const after = held(first, { size: 104, from: 100, upto: 104, text: 'more', binary: false });
  assert.deepEqual(after, { from: 90, upto: 104, size: 104, text: 'tenlettersmore' });
  const before = held(after, { size: 104, from: 85, upto: 90, text: 'five\n', binary: false });
  assert.deepEqual(before, { from: 85, upto: 104, size: 104, text: 'five\ntenlettersmore' });
  const again = held(before, { size: 20, from: 0, upto: 20, text: 'begun again, shorter', binary: false });
  assert.deepEqual(again, { from: 0, upto: 20, size: 20, text: 'begun again, shorter' });
});

test('past what a tab keeps, the far end from what arrived is let go of at the start of a line', () => {
  const was = { from: 0, upto: 12, size: 12, text: 'one\ntwo\nsix\n' };
  const grown = held(was, { size: 20, from: 12, upto: 20, text: 'ten\nend\n', binary: false }, 10);
  assert.deepEqual(grown, { from: 12, upto: 20, size: 20, text: 'ten\nend\n' });
  const kept = held(was, { size: 16, from: 12, upto: 16, text: 'ten\n', binary: false }, 14);
  assert.deepEqual(kept, { from: 4, upto: 16, size: 16, text: 'two\nsix\nten\n' });
  const earlier = held({ from: 8, upto: 20, size: 20, text: 'six\nten\nend\n' }, { size: 20, from: 0, upto: 8, text: 'one\ntwo\n', binary: false }, 14);
  assert.deepEqual(earlier, { from: 0, upto: 12, size: 20, text: 'one\ntwo\nsix\n' });
});

test('what is sought is found whatever its capitals, stepped through round from one end to the other, and cut out to be marked', () => {
  const text = 'Error here\nfine\nan error there\nERROR';
  assert.deepEqual(matches(text, 'error'), [0, 19, 31]);
  assert.deepEqual(matches(text, ''), []);
  assert.deepEqual(matches('aaaa', 'aa'), [0, 2]);
  assert.equal(stepped(3, -1, 1), 0);
  assert.equal(stepped(3, -1, -1), 2);
  assert.equal(stepped(3, 2, 1), 0);
  assert.equal(stepped(3, 0, -1), 2);
  assert.equal(stepped(0, -1, 1), -1);
  assert.deepEqual(pieces('a b a', [0, 4], 1, 0), [{ text: 'a', match: 0 }, { text: ' b ' }, { text: 'a', match: 1 }]);
  assert.deepEqual(pieces('plain', [], 0, -1), [{ text: 'plain' }]);
});

test('who reads a folder is said in words: a group by its name where it is known', () => {
  assert.equal(readerSaid('admin', []), 'whoever manages the factory');
  assert.equal(readerSaid('records:read', []), 'whoever holds records:read');
  assert.equal(readerSaid('group:g-1', [{ id: 'g-1', name: 'Testers' }]), 'the members of Testers');
  assert.equal(readerSaid('group:g-9', []), 'the members of g-9');
});
