import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addresses, articleKey, articleOf, articlePart, isArticlePart } from './articlepart.ts';

test('an articles key is the one the daemon keeps it by', () => {
  // As `kernel::onarticle::part_of` says it, in the CLI suite's `articlecomment.rs`.
  assert.equal(articlePart('https://example.com/queues'), 'article:5372139002166be372fe77d6ee42aa98');
  assert.equal(articleKey('').length, 32);
  assert.ok(isArticlePart('article:00') && !isArticlePart('references') && !isArticlePart(undefined));
});

test('the address a part names is found among a pages words, and none where the page does not say it', () => {
  const body = 'Read [the queues](https://example.com/queues) and <http://example.org/b?x=1>, then "https://x.io/c".';
  assert.deepEqual(addresses(body), ['https://example.com/queues', 'http://example.org/b?x=1', 'https://x.io/c']);
  assert.equal(articleOf([null, body], articlePart('http://example.org/b?x=1')), 'http://example.org/b?x=1');
  assert.equal(articleOf(['no links'], articlePart('http://example.org/b?x=1')), null);
  assert.equal(articleOf([body], 'references'), null);
});
