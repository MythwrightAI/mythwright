import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { bookmarkOfLine, held } from './bookmarks.ts';
import { read } from './prose.ts';
import type { Span } from './prose.ts';

interface Cases {
  held: { says: string; body: string; marks: [string, string, string | null][] }[];
  mentions: { says: string; body: string; marks: [string, string][] }[];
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

test('a mention of a page outside is read among the words as the daemon reads it', () => {
  const mentions = (all: Span[]): [string, string][] =>
    all.flatMap((span) => (span.is === 'link' && span.mention ? [[span.to, span.inside.map((one) => ('text' in one ? one.text : '')).join('')] as [string, string]] : 'inside' in span ? mentions(span.inside) : []));
  for (const one of cases.mentions) {
    const found = read(one.body).flatMap((block) => ('spans' in block ? mentions(block.spans) : []));
    assert.deepEqual(found, one.marks, one.says);
  }
});
