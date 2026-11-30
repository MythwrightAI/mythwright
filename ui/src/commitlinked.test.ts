import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { commitKey, commitOfKey, commitPieces, commitsAsked } from './commitlinked.ts';
import type { Knowing, Known } from './commitlinked.ts';

const WHOLE = '8f340d97a1b2c3d4e5f60718293a4b5c6d7e8f90';
const known = (own: string | null, said: Record<string, Knowing> = {}): Known => ({ own, knows: (project, word) => (project === own ? (said[word] ?? 'unknown') : 'unknown') });

test('the words that may be commits are found standing alone, each once, and only in words of a project', () => {
  const words = 'Landed on release at 8f340d97: see `8f340d97` and cafe1234, not 8f340d (short), docs/ab12cd34ef.md, /commit/abc1234, #1234567, v1.2.3, deadbeefz or ABCDEF12.';
  assert.deepEqual(commitsAsked(words, known('shop')), ['8f340d97', 'cafe1234']);
  assert.deepEqual(commitsAsked(words, known(null)), [], 'words of no project name no commit');
  assert.deepEqual(commitsAsked(words, known('shop', { '8f340d97': { commit: WHOLE } })), ['cafe1234'], 'what the page knows is not asked again');
  assert.deepEqual(commitsAsked(`${WHOLE} and ${WHOLE}0`, known('shop')), [WHOLE], 'forty letters at most');
});

test('a word is a link only where the daemon said it is a commit, and the pieces are the words letter for letter', () => {
  const words = 'Landed at 8f340d97, not at deadbeef.';
  const pieces = commitPieces(words, known('shop', { '8f340d97': { commit: WHOLE }, deadbeef: 'not' }));
  assert.deepEqual(pieces, [
    { text: 'Landed at ', commit: null },
    { text: '8f340d97', commit: { project: 'shop', commit: WHOLE } },
    { text: ', not at deadbeef.', commit: null },
  ]);
  assert.equal(pieces.map((piece) => piece.text).join(''), words);
  assert.deepEqual(commitPieces(words, known('shop')), [{ text: words, commit: null }], 'nothing is guessed while the daemon has not said');
  assert.deepEqual(commitPieces(words, known(null, { '8f340d97': { commit: WHOLE } })), [{ text: words, commit: null }]);
  assert.deepEqual(commitPieces('', known('shop')), []);
});

test("a commit's tab on the Git page is known by its id, and nothing else is taken for one", () => {
  assert.equal(commitKey(WHOLE), `commit:${WHOLE}`);
  assert.equal(commitOfKey(`commit:${WHOLE}`), WHOLE);
  assert.equal(commitOfKey('commit:8f340d9'), '8f340d9');
  for (const key of ['commits', 'commit:', 'commit:xyz1234', 'commit:8f34', null, undefined]) assert.equal(commitOfKey(key), null, String(key));
});
