import assert from 'node:assert/strict';
import { test } from 'node:test';
import { coverCalled, coverOf, coverWritten, dragged, GRADIENTS, isPicture, libraryPictures, overOf, positionOf } from './pagecover.ts';

test('a cover is a picture of the page or of its library or one of the gallery, as the daemon reads one, and anything else is none', () => {
  // The cases of `cover_of` in the kernel's suite.
  const kept: [string, ReturnType<typeof coverOf>][] = [
    ['attachment:ratt_1a2b3c', { kind: 'attachment', id: 'ratt_1a2b3c' }],
    ['library:docs/Pictures/Harbour Map.PNG', { kind: 'library', path: 'docs/Pictures/Harbour Map.PNG' }],
    ['library:map.svg', { kind: 'library', path: 'map.svg' }],
    ['gradient:dusk', { kind: 'gradient', name: 'dusk' }],
    ['colour:blue', { kind: 'colour', name: 'blue' }],
  ];
  for (const [said, is] of kept) {
    assert.deepEqual(coverOf(said), is, said);
    assert.equal(coverWritten(is!), said, 'written back as it was');
  }
  for (const wrong of [
    '',
    null,
    undefined,
    'https://example.com/a.png',
    '//example.com/a.png',
    'data:image/png;base64,AAAA',
    'a.png',
    'attachment:',
    'attachment:msg_1',
    'attachment:ratt_../x',
    'library:',
    'library:/etc/a.png',
    'library:../a.png',
    'library:docs/../../a.png',
    'library:docs//a.png',
    'library:docs\\a.png',
    'library:notes.md',
    'gradient:rainbow',
    'gradient:Dusk',
    'colour:mauve',
    'none',
  ]) {
    assert.equal(coverOf(wrong), null, String(wrong));
  }
  assert.equal(coverOf(`library:${'a'.repeat(600)}.png`), null, 'a path is not too long');
  assert.equal(GRADIENTS.length, 8);
  assert.ok(isPicture(coverOf('library:a.png')) && isPicture(coverOf('attachment:ratt_1')));
  assert.ok(!isPicture(coverOf('gradient:sea')) && !isPicture(null));
  assert.equal(coverCalled({ kind: 'gradient', name: 'dusk' }), 'Dusk');
  assert.equal(coverCalled({ kind: 'library', path: 'docs/harbour.png' }), 'harbour.png');
});

test('a band stands on its picture from its top to its foot, the middle where nothing is said', () => {
  assert.equal(positionOf(null), 50);
  assert.equal(positionOf(undefined), 50);
  assert.equal(positionOf(Number.NaN), 50);
  assert.equal(positionOf(0), 0);
  assert.equal(positionOf(130), 100);
  assert.equal(positionOf(-4), 0);
  assert.equal(positionOf(37.5), 37.5);
});

test('a picture dragged down shows more of its top, and one no taller than its band has nowhere to go', () => {
  // A picture drawn 200px taller than its band: half of that dragged down is a quarter of the way up.
  assert.equal(dragged(50, 50, 200), 25);
  assert.equal(dragged(50, -100, 200), 100);
  assert.equal(dragged(50, 1000, 200), 0, 'held at its top');
  assert.equal(dragged(10, -1000, 200), 100, 'held at its foot');
  assert.equal(dragged(30, 40, 0), 30, 'no taller than its band');
  assert.equal(dragged(30, 1, 3), 0);
  assert.equal(dragged(50, 1, 300), 49.7, 'kept to a tenth');

  // Fitted as `object-fit: cover` fits it: a wide picture in a wide band is as wide as the band, and taller.
  assert.equal(overOf({ width: 1000, height: 1000 }, { width: 800, height: 240 }), 560);
  // A picture wider than its band is tall enough already: as tall as the band, and nothing over.
  assert.equal(overOf({ width: 4000, height: 500 }, { width: 800, height: 240 }), 0);
  assert.equal(overOf({ width: 0, height: 0 }, { width: 800, height: 240 }), 0, 'not read yet');
});

test('a library offers its own pictures, and nothing of the project outside it', () => {
  const paths = ['README.md', 'docs/guide.md', 'docs/map.png', 'docs/pictures/harbour.JPG', 'docs/notes.txt', 'src/logo.png', 'docsy/fake.png', 'design/sketch.svg'];
  assert.deepEqual(libraryPictures(paths, ['docs']), ['docs/map.png', 'docs/pictures/harbour.JPG']);
  assert.deepEqual(libraryPictures(paths, ['docs/', 'design']), ['docs/map.png', 'docs/pictures/harbour.JPG', 'design/sketch.svg']);
  assert.deepEqual(libraryPictures(paths, []), []);
});
