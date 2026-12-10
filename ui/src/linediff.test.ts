import assert from 'node:assert/strict';
import { test } from 'node:test';
import { foldSaid, folded, isLong, linesCounted, linesDiff, linesIn, linesSaid } from './linediff.ts';
import type { DiffLine, Fold } from './linediff.ts';

/** A difference written short, a line each: ` kept`, `-taken out`, `+put in`, with changed words in brackets. */
const said = (lines: (DiffLine | Fold)[]) =>
  lines.map((line) => {
    if (line.kind === 'fold') return `… ${foldSaid(line)}`;
    const mark = line.kind === 'same' ? ' ' : line.kind === 'added' ? '+' : '-';
    return mark + line.pieces.map((piece) => (piece.kind === 'same' ? piece.text : `[${piece.text}]`)).join('');
  });

/** The text a side of the difference makes again, from its lines on that side. */
const side = (lines: DiffLine[], which: 'older' | 'newer') =>
  lines
    .filter((line) => line[which] !== null)
    .map((line) => line.pieces.map((piece) => piece.text).join(''))
    .join('\n');

test('a text is its lines without their ends, and a last end makes no empty line', () => {
  assert.deepEqual(linesIn(''), []);
  assert.deepEqual(linesIn('one'), ['one']);
  assert.deepEqual(linesIn('one\ntwo\n'), ['one', 'two']);
  assert.deepEqual(linesIn('one\n\ntwo'), ['one', '', 'two']);
  assert.equal(isLong('one line'), false);
  assert.equal(isLong('one line\n'), false, 'a single line that ends is still one line');
  assert.equal(isLong('one\ntwo'), true);
});

test('lines kept, taken out and put in are said as a review shows them, taken out before put in', () => {
  const lines = linesDiff('a\nb\nc\n', 'a\nx\nc\nd\n');
  assert.deepEqual(said(lines), [' a', '-b', '+x', ' c', '+d']);
  assert.equal(side(lines, 'older'), 'a\nb\nc');
  assert.equal(side(lines, 'newer'), 'a\nx\nc\nd');
  assert.deepEqual(linesCounted(lines), { added: 2, removed: 1 });
  assert.equal(linesSaid(lines), '+2 −1 lines');
  assert.equal(linesSaid(linesDiff('a', 'a\nb')), '+1 −0 line');
});

test('each line has its number on each side it is on, and none on the other', () => {
  const lines = linesDiff('a\nb\nc', 'a\nx\nc');
  assert.deepEqual(
    lines.map((line) => [line.older, line.newer]),
    [
      [1, 1],
      [2, null],
      [null, 2],
      [3, 3],
    ],
  );
});

test('inside a line taken out and the line put in its place, only the words that changed are marked', () => {
  const lines = linesDiff('The door is quiet.\nKeep it shut.', 'The door is loud.\nKeep it shut.');
  assert.deepEqual(said(lines), ['-The door is [quiet].', '+The door is [loud].', ' Keep it shut.']);
});

test('a line that shares no word with the one put in its place is marked whole by its line, not word by word', () => {
  const lines = linesDiff('alpha beta\nkept', 'gamma delta\nkept');
  assert.deepEqual(said(lines), ['-alpha beta', '+gamma delta', ' kept']);
});

test('a run of lines put in with fewer taken out pairs them in order, the rest put in plain', () => {
  const lines = linesDiff('one two\nend', 'one three\nfour five\nend');
  assert.deepEqual(said(lines), ['-one [two]', '+one [three]', '+four five', ' end']);
});

test('a text from nothing, or to nothing, is every line put in or taken out', () => {
  assert.deepEqual(said(linesDiff('', 'a\nb')), ['+a', '+b']);
  assert.deepEqual(said(linesDiff('a\nb', '')), ['-a', '-b']);
  assert.deepEqual(linesDiff('', ''), []);
});

test('long runs of kept lines are folded, three kept beside each change', () => {
  const older = Array.from({ length: 20 }, (_, at) => `line ${at + 1}`).join('\n');
  const newer = older.replace('line 10', 'line ten');
  const shown = said(folded(linesDiff(older, newer)));
  assert.deepEqual(shown, ['… 6 unchanged lines', ' line 7', ' line 8', ' line 9', '-line [10]', '+line [ten]', ' line 11', ' line 12', ' line 13', '… 7 unchanged lines']);
});

test('a fold of one line is the line, and nothing is folded where nothing changed', () => {
  const older = 'a\nb\nc\nd\ne\nf\ng';
  // Between two changes seven kept lines apart: three beside each, and one between, which is shown.
  const shown = said(folded(linesDiff(`x\n${older}\ny`, `X\n${older}\nY`)));
  assert.equal(shown.filter((one) => one.startsWith('…')).length, 0);
  const same = linesDiff(older, older);
  assert.equal(folded(same).length, same.length);
  assert.equal(foldSaid({ kind: 'fold', lines: same.slice(0, 1) }), '1 unchanged line');
});

test('what is folded is every kept line, in order, and nothing else', () => {
  const older = Array.from({ length: 50 }, (_, at) => `l${at}`).join('\n');
  const newer = older.replace('l3\n', 'l3!\n').replace('l40', 'L40');
  const lines = linesDiff(older, newer);
  const opened = folded(lines).flatMap((one) => (one.kind === 'fold' ? one.lines : [one]));
  assert.deepEqual(opened, lines);
});
