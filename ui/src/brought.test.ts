import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addressFrom, besideOf, carriesFiles, fileFrom, filesIn, picturesIn, picturesUsed, progressSaid, refusedBefore, shownOf, stepped, withLines, writtenAs, zoomed } from './brought.ts';

test("a document's files go in a folder beside it named as it is", () => {
  assert.equal(besideOf('docs/guides/install.md'), 'docs/guides/install');
  assert.equal(besideOf('README.md'), 'README');
  assert.equal(besideOf('notes/Day One.markdown'), 'notes/Day One');
});

test('a file is written in a document as an address from where the document is', () => {
  const cases: [string, string, string, string][] = [
    // [what it is, the document, the file, the address]
    ['beside it', 'docs/guides/install.md', 'docs/guides/install/map.png', 'install/map.png'],
    ['in the same folder', 'docs/a.md', 'docs/b.png', 'b.png'],
    ['up a folder', 'docs/guides/install.md', 'docs/art/shore.jpg', '../art/shore.jpg'],
    ['up to the top', 'docs/guides/install.md', 'cover.png', '../../cover.png'],
    ['a document at the top', 'README.md', 'README/map.png', 'README/map.png'],
    ['a name with what would end an address', 'docs/a.md', 'docs/a/Map (old) #2.png', 'a/Map%20%28old%29%20%232.png'],
    ['letters of any language as they are', 'docs/a.md', 'docs/a/Küste.png', 'a/Küste.png'],
  ];
  for (const [what, document, file, address] of cases) {
    assert.equal(addressFrom(document, file), address, what);
    // And read back as the file it leads to.
    assert.equal(fileFrom(document, address), file, `${what}, read back`);
  }
});

test('an address in a document leads to a file of the project, or to nothing here', () => {
  const doc = 'docs/guides/install.md';
  assert.equal(fileFrom(doc, './install/map.png'), 'docs/guides/install/map.png');
  assert.equal(fileFrom(doc, '<install/a map.png>'), 'docs/guides/install/a map.png');
  assert.equal(fileFrom(doc, 'install/map.png?v=2'), 'docs/guides/install/map.png');
  for (const elsewhere of ['https://example.com/a.png', 'attachment:ratt_1', '/library/shop/docs/a.png', '#install', 'mailto:ada@example.com', '../../../outside.png', '', 'install/%E0%A4%A.png']) {
    assert.equal(fileFrom(doc, elsewhere), null, elsewhere);
  }
});

test('a file brought in is written as a picture where it is one, and otherwise as a link by its name', () => {
  const doc = 'docs/guides/install.md';
  assert.equal(writtenAs({ path: 'docs/guides/install/map.png', name: 'map.png', shown: 'picture' }, doc), '![](install/map.png)');
  assert.equal(writtenAs({ path: 'docs/guides/install/notes.pdf', name: 'notes.pdf', shown: 'pdf' }, doc), '[notes.pdf](install/notes.pdf)');
  assert.equal(writtenAs({ path: 'docs/guides/install/odd[1].zip', name: 'odd[1].zip', shown: 'file' }, doc), '[odd\\[1\\].zip](install/odd%5B1%5D.zip)');
  // A drawing with script in it is only a file, whatever its name says.
  assert.equal(writtenAs({ path: 'docs/guides/install/run.svg', name: 'run.svg', shown: 'file' }, doc), '[run.svg](install/run.svg)');
});

test('what is written goes on lines of its own where the caret is', () => {
  assert.deepEqual(withLines('', 0, ['![](a.png)']), { text: '![](a.png)\n', caret: 11 });
  assert.deepEqual(withLines('Before.', 7, ['![](a.png)', '![](b.png)']), { text: 'Before.\n![](a.png)\n![](b.png)\n', caret: 30 });
  assert.deepEqual(withLines('One\n\nTwo', 4, ['![](a.png)']), { text: 'One\n![](a.png)\nTwo', caret: 15 });
});

test('a file is shown by what its name says, and one whose name says nothing is opened to see', () => {
  const cases: [string, ReturnType<typeof shownOf>][] = [
    ['a/b.PNG', 'picture'],
    ['b.jpeg', 'picture'],
    ['b.svg', 'picture'],
    ['b.avif', 'picture'],
    ['b.mp4', 'video'],
    ['b.webm', 'video'],
    ['b.mp3', 'sound'],
    ['b.flac', 'sound'],
    ['b.pdf', 'pdf'],
    ['b.md', 'text'],
    ['b.csv', 'text'],
    ['b.zip', 'file'],
    ['b.psd', 'file'],
    ['b.tiff', 'file'],
    ['b.bmp', 'picture'],
    ['png', null],
    ['b.rs', null],
    ['Makefile', null],
  ];
  for (const [path, shown] of cases) assert.equal(shownOf(path), shown, path);
});

test("a folder's pictures are those directly in it, in the order their names are read", () => {
  const entries = [
    { path: 'docs/a', dir: true, size: 0 },
    { path: 'docs/a/10.png', dir: false, size: 1 },
    { path: 'docs/a/2.png', dir: false, size: 1 },
    { path: 'docs/a/Beach.jpg', dir: false, size: 1 },
    { path: 'docs/a/notes.pdf', dir: false, size: 1 },
    { path: 'docs/a/deeper/x.png', dir: false, size: 1 },
    { path: 'docs/a.md', dir: false, size: 1 },
  ];
  assert.deepEqual(picturesIn(entries, 'docs/a').map((one) => one.path), ['docs/a/2.png', 'docs/a/10.png', 'docs/a/Beach.jpg']);
  assert.deepEqual(filesIn(entries, 'docs/a').map((one) => one.path), ['docs/a/2.png', 'docs/a/10.png', 'docs/a/Beach.jpg', 'docs/a/notes.pdf']);
  assert.deepEqual(filesIn(entries, 'docs').map((one) => one.path), ['docs/a.md']);
});

test('the next and the one before go round, and there is none where there is no other', () => {
  const list = ['a.png', 'b.png', 'c.png'];
  assert.equal(stepped(list, 'a.png', 1), 'b.png');
  assert.equal(stepped(list, 'c.png', 1), 'a.png');
  assert.equal(stepped(list, 'a.png', -1), 'c.png');
  assert.equal(stepped(['a.png'], 'a.png', 1), null);
  assert.equal(stepped([], 'a.png', 1), null);
  // One that is no longer there steps to the first.
  assert.equal(stepped(list, 'gone.png', 1), 'a.png');
});

test('the pictures a document uses are the files they lead to, each once, in the order written', () => {
  const text = [
    '# Installing it',
    '![](install/map.png)',
    'Words, and ![the coast](../art/shore.jpg "side") among them.',
    '![](install/map.png)',
    '![a page](https://example.com/far.png)',
    '![](attachment:ratt_1)',
    '[a link, not a picture](install/notes.pdf)',
    '![](install/notes.pdf)',
  ].join('\n');
  assert.deepEqual(picturesUsed(text, 'docs/guides/install.md'), ['docs/guides/install/map.png', 'docs/art/shore.jpg']);
});

test('a file is refused before it is sent where it holds nothing or is past the most the daemon takes', () => {
  const most = 32 * 1024 * 1024;
  assert.equal(refusedBefore({ name: 'map.png', size: 10 }, most), null);
  assert.equal(refusedBefore({ name: 'map.png', size: most }, most), null);
  assert.equal(refusedBefore({ name: 'map.png', size: 0 }, most), 'There is nothing in map.png to put in.');
  assert.equal(refusedBefore({ name: 'walk.mp4', size: 40 * 1024 * 1024 }, most), 'walk.mp4 is too large to put in: it is 40 MB, and the most a file can be here is 32 MB.');
});

test('how far a file has been sent is said in megabytes where it is large', () => {
  assert.equal(progressSaid(512, 1024), '50%');
  assert.equal(progressSaid(3.2 * 1024 * 1024, 12 * 1024 * 1024), '3.2 of 12 MB');
  assert.equal(progressSaid(0, 0), '0%');
});

test('a drag is of files only where it carries files from outside the page', () => {
  assert.equal(carriesFiles(['Files']), true);
  assert.equal(carriesFiles(['text/plain', 'Files']), true);
  assert.equal(carriesFiles(['text/plain']), false);
  assert.equal(carriesFiles(undefined), false);
});

test('a picture is drawn a step larger or smaller from as it is drawn now, fitted or not', () => {
  assert.equal(zoomed('fit', 1, 0.4), 0.5);
  assert.equal(zoomed('fit', -1, 0.4), 0.25);
  assert.equal(zoomed('fit', 1, 1), 1.5);
  assert.equal(zoomed(1, -1, 0.3), 0.75);
  assert.equal(zoomed(8, 1, 0.3), 8);
  assert.equal(zoomed(0.1, -1, 0.3), 0.1);
});
