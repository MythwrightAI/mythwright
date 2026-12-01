import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FOLD_PAST, folds, isLong, LONG_LINES, linesOf, moreSaid, names, shownOf, startsFolded, startsShort } from './threadfold.ts';

const said = (...words: string[]) => words.map((one, at) => ({ seq: 10 + at, words: one }));
const long = Array.from({ length: LONG_LINES + 2 }, (_, at) => `Line ${at + 1}.`).join('\n');
const drawn = (list: ReturnType<typeof said>, folded: boolean, handle: string | null = null) =>
  shownOf(list, folded, handle).map((one) => ('more' in one ? `+${one.more}` : one.comment.words));

test('a comment is as many lines as it is written in, each as many as it is longer than a line', () => {
  const cases: [string, number][] = [
    ['One line.', 1],
    ['One\nTwo\nThree', 3],
    ['x'.repeat(100), 3],
    ['  \nPadded\n  ', 1],
  ];
  for (const [words, lines] of cases) assert.equal(linesOf(words), lines, words);
  assert.ok(isLong(long));
  assert.ok(!isLong('Short.'));
});

test('a thread starts folded past two comments, or with a long one in it', () => {
  assert.equal(FOLD_PAST, 2);
  const cases: [string[], boolean][] = [
    [['One.'], false],
    [['One.', 'Two.'], false],
    [['One.', 'Two.', 'Three.'], true],
    [[long], true],
    [['One.', long], true],
  ];
  for (const [words, folded] of cases) assert.equal(startsFolded(said(...words)), folded, words.join('|'));
});

test('folded, a thread is its first comment, how many more, and its newest; unfolded, all of it', () => {
  const four = said('First.', 'Second.', 'Third.', 'Newest.');
  assert.deepEqual(drawn(four, true), ['First.', '+2', 'Newest.']);
  assert.deepEqual(drawn(four, false), ['First.', 'Second.', 'Third.', 'Newest.']);
  assert.deepEqual(drawn(said('First.', 'Second.'), true), ['First.', 'Second.'], 'nothing to fold away');
  assert.deepEqual(drawn(said('Only.'), true), ['Only.']);
  assert.ok(folds(four, null));
  assert.ok(!folds(said('First.', 'Second.'), null));
});

test('a comment that names whoever reads stays in sight where it stands, folded or not', () => {
  const five = said('First.', 'Second.', 'Over to @ada here.', 'Fourth.', 'Newest.');
  assert.deepEqual(drawn(five, true, 'ada'), ['First.', '+1', 'Over to @ada here.', '+1', 'Newest.']);
  assert.deepEqual(drawn(five, true, 'grace'), ['First.', '+3', 'Newest.']);
  assert.ok(names('Hi @Ada.', 'ada'));
  assert.ok(!names('Mail ada@example.com', 'ada'), 'an address names nobody');
  assert.ok(!names('Hi @ada.', null));
});

test('a long comment starts as its first lines, the only one or the newest too, but for one that names whoever reads', () => {
  const cases: [string, boolean][] = [
    [long, true],
    [`${long}\n@ada`, false],
    ['Short.', false],
  ];
  for (const [words, short] of cases) assert.equal(startsShort(words, 'ada'), short, words);
  assert.equal(startsShort(`${long}\n@ada`, 'grace'), true);
  assert.equal(moreSaid(1), '1 more');
  assert.equal(moreSaid(3), '3 more');
});
