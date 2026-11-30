import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { branchesSaid, committedApart, fileSaid, hostedLinks, messageParts, patchLines } from './commitshown.ts';

test("a commit's message is its first line as the heading and the rest as words under it", () => {
  assert.deepEqual(messageParts('Add the cart\n\nIt holds what is **bought**.\n'), { subject: 'Add the cart', body: 'It holds what is **bought**.' });
  assert.deepEqual(messageParts('Only a line'), { subject: 'Only a line', body: '' });
});

test('who committed it is said apart only where it is somebody else, or another time', () => {
  const ada = { name: 'Ada', email: 'ada@example.com', at: 1 };
  assert.equal(committedApart({ author: ada, committer: ada }), false);
  assert.equal(committedApart({ author: ada, committer: { ...ada, at: 2 } }), true);
  assert.equal(committedApart({ author: ada, committer: { ...ada, name: 'Bo' } }), true);
});

test("a file's change is drawn from its first @@, each line by its letter, with what names the file left out", () => {
  const patch = 'diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n kept\n-old\n+new\n\\ No newline at end of file\n';
  assert.deepEqual(patchLines(patch), [
    { kind: 'hunk', text: '@@ -1,2 +1,2 @@' },
    { kind: 'same', text: 'kept' },
    { kind: 'removed', text: 'old' },
    { kind: 'added', text: 'new' },
    { kind: 'said', text: 'No newline at end of file' },
  ]);
  assert.deepEqual(patchLines('diff --git a/p.png b/p.png\nindex 1..2\nBinary files a/p.png and b/p.png differ\n'), [{ kind: 'said', text: 'Binary files a/p.png and b/p.png differ' }]);
  assert.deepEqual(patchLines(''), []);
});

test('a file, its branches and where it is hosted are said in words', () => {
  assert.equal(fileSaid({ how: 'modified', added: 2, removed: 1 }), 'modified, +2 −1');
  assert.equal(branchesSaid([]), 'on no branch');
  assert.equal(branchesSaid([{ name: 'main' }, { name: 'origin/main', remote: 'origin' }]), 'on main, origin/main');
  const hosted = [
    { remote: 'origin', host: 'example.org', link: 'https://example.org/a/b/commit/c' },
    { remote: 'odd', host: 'x', link: 'javascript:alert(1)' },
  ];
  assert.deepEqual(hostedLinks(hosted).map((one) => one.remote), ['origin']);
});
