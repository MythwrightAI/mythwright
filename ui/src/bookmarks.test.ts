import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { bookmarkOfLine, held } from './bookmarks.ts';

interface Cases {
  held: { says: string; body: string; marks: [string, string, string | null][] }[];
}
const cases = JSON.parse(readFileSync(new URL('./bookmarkcases.json', import.meta.url), 'utf8')) as Cases;

test('which paragraph is a bookmark is read as the daemon reads it', () => {
  for (const one of cases.held) {
    const found = held(one.body).map((mark) => [mark.url, mark.words, mark.summary]);
    assert.deepEqual(found, one.marks, one.says);
  }
});

test('a bookmark drawn in the editor is read back from the line it is written as', () => {
  assert.deepEqual(bookmarkOfLine('[Queues](https://example.com/q "Why it backs up")'), { url: 'https://example.com/q', words: 'Queues', summary: 'Why it backs up' });
  assert.equal(bookmarkOfLine('See [Queues](https://example.com/q)'), null);
});
