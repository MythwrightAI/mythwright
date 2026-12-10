import assert from 'node:assert/strict';
import { test } from 'node:test';
import { endKept, enoughOfTable, linesOf, moreSaid, peekKind, Reading, TABLE_ROWS, tableOf, tabbed } from './peeked.ts';

test('a file is shown as a picture, a table, text, a PDF, or not at all, by its name or else its type', () => {
  const cases: [string, string, string][] = [
    ['photo.png', 'image/png', 'picture'],
    ['quarterly-report-2026.csv', 'text/csv', 'table'],
    ['export.CSV', 'application/octet-stream', 'table'],
    ['sheet.tsv', '', 'table'],
    ['data', 'text/tab-separated-values', 'table'],
    ['notes.txt', 'text/plain', 'text'],
    ['README.md', '', 'text'],
    ['config.json', 'application/json', 'text'],
    ['main.rs', 'application/octet-stream', 'text'],
    ['Makefile', '', 'text'],
    ['page.html', 'text/html', 'text'],
    ['paper.pdf', 'application/pdf', 'pdf'],
    ['scan', 'application/pdf', 'pdf'],
    ['archive.zip', 'application/zip', 'none'],
    ['clip.mp4', 'video/mp4', 'none'],
    ['blob', '', 'none'],
  ];
  for (const [name, media, kind] of cases) assert.equal(peekKind(name, media), kind, `${name} ${media}`);
  assert.equal(tabbed('sheet.tsv', ''), true);
  assert.equal(tabbed('sheet.csv', 'text/csv'), false);
});

test('a table read whole shows its header, its first rows and exactly how many more', () => {
  const lines = ['name,count', ...Array.from({ length: TABLE_ROWS + 37 }, (_, nth) => `row ${nth},${nth}`)];
  const text = `${lines.join('\n')}\n`;
  const shown = tableOf({ text, bytes: text.length, whole: true }, text.length, false);
  assert.deepEqual(shown.head, ['name', 'count']);
  assert.equal(shown.rows.length, TABLE_ROWS);
  assert.deepEqual(shown.rows[0], ['row 0', '0']);
  assert.deepEqual({ more: shown.more, about: shown.about }, { more: 37, about: false });
  assert.equal(moreSaid(shown), 'And 37 more rows.');
  const small = tableOf({ text: 'a,b\n"x, y",2\n', bytes: 12, whole: true }, 12, false);
  assert.deepEqual(small, { head: ['a', 'b'], rows: [['x, y', '2']], more: 0, about: false });
  assert.equal(moreSaid(small), null);
});

test('a table not read to its end leaves out its cut line and reckons the rest from its size', () => {
  // Every line ten bytes; 1,000 read of a file of 100,000: about 9,900 lines more, less the 100 read.
  const line = (nth: number) => `r${String(nth).padStart(4, '0')},abc`;
  const read = ['head,more', ...Array.from({ length: 99 }, (_, nth) => line(nth))].join('\n') + '\nr0099,a';
  const shown = tableOf({ text: read, bytes: 1000, whole: false }, 100_000, false);
  assert.equal(shown.rows.length, 99, 'the cut line is not shown');
  assert.equal(shown.about, true);
  assert.equal(shown.more, 9900);
  assert.equal(moreSaid(shown), 'And about 9,900 more rows, not read here.');
});

test('a table with tabs between its cells is read by them', () => {
  const shown = tableOf({ text: 'a\tb\r\n1\t2\r\n', bytes: 10, whole: true }, 10, true);
  assert.deepEqual([shown.head, shown.rows], [['a', 'b'], [['1', '2']]]);
});

test('enough of a table is read a few lines past the rows shown', () => {
  assert.equal(enoughOfTable('a\n'.repeat(TABLE_ROWS)), false);
  assert.equal(enoughOfTable('a\n'.repeat(TABLE_ROWS + 9)), true);
});

test('a text shows its lines, the last left out where it was cut', () => {
  assert.deepEqual(linesOf({ text: 'one\r\ntwo\n', bytes: 9, whole: true }), ['one', 'two']);
  assert.deepEqual(linesOf({ text: 'one\ntwo\nthr', bytes: 11, whole: false }), ['one', 'two']);
  assert.deepEqual(linesOf({ text: '﻿only', bytes: 7, whole: true }), ['only']);
});

test('a text is read as far as the most shown, whether it is handed over in pieces or all at once', () => {
  const file = new TextEncoder().encode(Array.from({ length: 900 }, (_, nth) => `step ${nth}: all well`).join('\n'));
  const readIn = (size: number, most: number, pieces: number) => {
    const reading = new Reading(size, most);
    for (let at = 0; at < file.byteLength; at += pieces) if (reading.heard(file.subarray(at, at + pieces))) return reading.read();
    reading.ended();
    return reading.read();
  };
  // Busy, the browser hands the whole file over in one piece: no more of it is kept than in small ones.
  const long = [readIn(file.byteLength, 4096, 1000), readIn(file.byteLength, 4096, file.byteLength), readIn(file.byteLength, 4096, 7)];
  for (const read of long) assert.deepEqual({ bytes: read.bytes, whole: read.whole, length: read.text.length }, { bytes: 4096, whole: false, length: 4096 });
  assert.equal(long[1]?.text, long[0]?.text);
  const short = [readIn(file.byteLength, file.byteLength + 1, 1000), readIn(file.byteLength, file.byteLength + 1, file.byteLength)];
  for (const read of short) assert.deepEqual({ bytes: read.bytes, whole: read.whole }, { bytes: file.byteLength, whole: true });
  // A letter cut in two where the most falls is not shown half.
  const letters = new TextEncoder().encode('ab\u00e9cd');
  const cut = new Reading(letters.byteLength, 3);
  assert.equal(cut.heard(letters), true);
  assert.deepEqual(cut.read(), { text: 'ab', bytes: 3, whole: false });
  // A file that ends before its size said is whole at its end.
  const ended = new Reading(100, 50);
  assert.equal(ended.heard(new TextEncoder().encode('only')), false);
  ended.ended();
  assert.deepEqual(ended.read(), { text: 'only', bytes: 4, whole: true });
});

test('a name is cut with its ending kept whole', () => {
  assert.deepEqual(endKept('quarterly-report-2026.csv'), ['quarterly-report-', '2026.csv']);
  assert.deepEqual(endKept('notes.txt'), ['notes.txt', ''], 'short enough to need no cut');
  assert.deepEqual(endKept('a-long-name-with-no-ending'), ['a-long-name-with-no-en', 'ding']);
  assert.deepEqual(endKept('archive.backup-of-everything'), ['archive.backup-of-everyt', 'hing'], 'a long "ending" is no ending');
});
