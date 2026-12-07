import assert from 'node:assert/strict';
import { test } from 'node:test';
import { filesOf, handedBack, headingsOf, isDocument, partsOf, sideBySide, statSaid } from './worked.ts';

const PATCH = [
  'diff --git a/src/cart.ts b/src/cart.ts',
  'index 1111111..2222222 100644',
  '--- a/src/cart.ts',
  '+++ b/src/cart.ts',
  '@@ -1,4 +1,5 @@',
  ' export function cart() {',
  '-  return [];',
  '+  const items = [];',
  '+  return items;',
  ' }',
  ' ',
  'diff --git a/docs/cart.md b/docs/cart.md',
  'new file mode 100644',
  'index 0000000..3333333',
  '--- /dev/null',
  '+++ b/docs/cart.md',
  '@@ -0,0 +1,2 @@',
  '+# The cart',
  '+It holds what is bought.',
  'diff --git a/old.txt b/old.txt',
  'deleted file mode 100644',
  'index 4444444..0000000',
  '--- a/old.txt',
  '+++ /dev/null',
  '@@ -1 +0,0 @@',
  '-gone',
  'diff --git a/logo.png b/logo.png',
  'new file mode 100644',
  'Binary files /dev/null and b/logo.png differ',
  '',
].join('\n');

test('a change is cut into its files, each with the lines it adds and takes away', () => {
  const files = filesOf(PATCH);
  assert.deepEqual(
    files.map((one) => [one.path, one.added, one.removed, one.made, one.gone, one.binary]),
    [
      ['src/cart.ts', 2, 1, false, false, false],
      ['docs/cart.md', 2, 0, true, false, false],
      ['old.txt', 0, 1, false, true, false],
      ['logo.png', 0, 0, true, false, true],
    ],
  );
  const cart = files[0]!;
  assert.deepEqual(
    cart.lines.map((line) => [line.kind, line.old, line.new, line.text]),
    [
      ['hunk', null, null, '@@ -1,4 +1,5 @@'],
      ['same', 1, 1, 'export function cart() {'],
      ['del', 2, null, '  return [];'],
      ['add', null, 2, '  const items = [];'],
      ['add', null, 3, '  return items;'],
      ['same', 3, 4, '}'],
      ['same', 4, 5, ''],
    ],
  );
  assert.deepEqual(files[1]!.lines.slice(1).map((line) => line.text), ['# The cart', 'It holds what is bought.'], 'a new file shown whole');
});

test('side by side, what is taken away stands beside what is added after it', () => {
  const rows = sideBySide(filesOf(PATCH)[0]!.lines);
  assert.deepEqual(
    rows.map((row) => [row.hunk ?? null, row.left?.text ?? null, row.right?.text ?? null]),
    [
      ['@@ -1,4 +1,5 @@', null, null],
      [null, 'export function cart() {', 'export function cart() {'],
      [null, '  return [];', '  const items = [];'],
      [null, null, '  return items;'],
      [null, '}', '}'],
      [null, '', ''],
    ],
  );
});

test("git's summary is said short", () => {
  assert.equal(statSaid(' src/a.ts | 3 ++-\n 2 files changed, 57 insertions(+), 3 deletions(-)'), '2 files, +57 −3 lines');
  assert.equal(statSaid(' 1 file changed, 1 insertion(+)'), '1 file, +1 line');
  assert.equal(statSaid(' 1 file changed, 4 deletions(-)'), '1 file, −4 lines');
  assert.equal(statSaid(''), null);
});

test('a hand-back is cut into its three parts, however each is headed, and one that lacks them is not', () => {
  const said = '## What I did\nAdded the cart.\n\n## How I checked it\nRan the tests.\n\n## What is left / what I need from you\nNothing.';
  assert.deepEqual(partsOf(said), ['Added the cart.', 'Ran the tests.', 'Nothing.']);
  assert.deepEqual(partsOf('**What I did**\nA.\n**How I checked it:**\nB.\nWhat is left:\nC.'), ['A.', 'B.', 'C.']);
  assert.equal(partsOf('I added the cart. Nothing is left.'), null);
  assert.equal(partsOf('## What I did\nA.\n## What is left\nC.'), null, 'a part missing');
  assert.equal(partsOf('Before.\n## What I did\nA.\n## How I checked it\nB.\n## What is left\nC.'), null, 'words before the first part');
});

test('what was handed back is the last thing the round said on the card for its worker', () => {
  const line = (seq: number, through: string | null, body = 'Done.') => ({ seq, topic: 'record.commented', actor: 'agent:shop-worker-1', who: 'shop-worker-1', ts: seq, data: { body, ...(through ? { through } : {}) } });
  const lines = [line(1, 'std/asks'), line(2, null, 'A person said this.'), line(3, 'std/asks', 'Again.'), line(4, 'std/told')];
  assert.equal(handedBack(lines)?.seq, 3);
  assert.equal(handedBack([line(1, null)]), null);
});

test('a document among the changes is a Markdown file there at the tip, and its outline is its headings outside code', () => {
  const file = (path: string, more = {}) => ({ path, was: null, added: 1, removed: 0, made: true, gone: false, binary: false, lines: [], ...more });
  assert.equal(isDocument(file('notes/research.md')), true);
  assert.equal(isDocument(file('README.MARKDOWN')), true);
  assert.equal(isDocument(file('src/cart.ts')), false);
  assert.equal(isDocument(file('old.md', { gone: true })), false, 'a document taken away has nothing at the tip');
  const text = '# Pricing\n\nWords.\n\n## Mugs ##\n\n```md\n# not a heading\n```\n\n### Blue\n#### too deep\n';
  assert.deepEqual(headingsOf(text), [
    { level: 1, words: 'Pricing' },
    { level: 2, words: 'Mugs' },
    { level: 3, words: 'Blue' },
  ]);
});
