import assert from 'node:assert/strict';
import { test } from 'node:test';
import { breaksInside, cellParts } from './prosedrawn.ts';
import { spans } from './prose.ts';
import type { Span } from './prose.ts';

/** A cell's parts written short: a word held whole as `[word]`, the rest as what it says. */
const short = (all: Span[]): unknown[] => cellParts(all).map((part) => (part.whole ? [said(part.spans)] : said(part.spans)));
const said = (all: Span[]): string => all.map((one) => (one.is === 'text' || one.is === 'code' ? one.text : 'inside' in one ? said(one.inside) : '')).join('');

test('a word a line could be broken inside is one with a hyphen, a dash or a slash in it and no space', () => {
  for (const [words, breaks] of [
    ['bigleagues-41', true],
    ['42–46', true],
    ['read/write', true],
    ['well—said', true],
    ['1,250,000', false],
    ['queues', false],
    ['two words-here', false],
    ['', false],
  ] as const) {
    assert.equal(breaksInside(words), breaks, words);
  }
});

test("a table cell's ids and dashed words are each held whole, and the words round them are left as they are", () => {
  assert.deepEqual(short(spans('bigleagues-42 to bigleagues-46')), [['bigleagues-42'], ' to ', ['bigleagues-46']]);
  assert.deepEqual(short(spans('The answer is written, then read again.')), ['The answer is written, then read again.']);
  assert.deepEqual(short(spans('see shop-41.')), ['see ', ['shop-41.']]);
});

test("a link whose words are one word a line could break inside is held whole, and one of several words is not", () => {
  assert.deepEqual(short(spans('[bigleagues-47](http://127.0.0.1:9/47) and `match-v5` read')), [['bigleagues-47'], ' and match-v5 read']);
  assert.deepEqual(short(spans('[the contracts page](http://127.0.0.1:9/contracts)')), ['the contracts page']);
});
