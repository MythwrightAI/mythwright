import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HIDDEN_PAGE, PAGES, namesPages, pageOffers, pagesNamed } from './pagerelation.ts';
import { named } from './table.ts';
import type { Field } from './table.ts';
import type { TopicLine } from './topicpage.ts';

const line = (id: string, title: string, updated: number, more: Partial<TopicLine> = {}): TopicLine => ({
  id, number: 1, title, status: null, summary: null, workspace: 'ws', project: null, parent: null, icon: null, position: 0, replies: 0, created: 1, updated, ...more,
});
const lines = [
  line('@-topics-1', 'Caching', 30, { icon: '📘' }),
  line('@-topics-2', 'Cache eviction', 10),
  line('@-topics-3', 'Why caches lie', 20),
  line('learn-docs', 'Docs', 40, { kind: 'library' }),
  line('learn-docs:practice:rates', 'Rates', 50, { kind: 'document' }),
];
const field = { name: 'page', kind: 'record', of: [PAGES] } as Field;

test('a field names pages where it is a relation of @pages, and a table called pages is a table', () => {
  assert.equal(namesPages(field), true);
  assert.equal(namesPages({ kind: 'records', of: [PAGES] }), true);
  assert.equal(namesPages({ kind: 'record', of: ['pages'] }), false);
  assert.equal(namesPages({ kind: 'text', of: [PAGES] }), false);
});

test('before anything is typed the pages last changed are offered, a library and its folders never', () => {
  assert.deepEqual(pageOffers(lines, '', [], 3).map((one) => one.id), ['learn-docs:practice:rates', '@-topics-1', '@-topics-3']);
  assert.deepEqual(pageOffers(lines, ' ', ['@-topics-1'], 9).map((one) => one.id), ['learn-docs:practice:rates', '@-topics-3', '@-topics-2']);
});

test('typed, a page whose id it is comes first, then titles that begin with it, then titles that hold it, whatever its capitals', () => {
  assert.deepEqual(pageOffers(lines, 'CACH', [], 8).map((one) => one.words), ['Cache eviction', 'Caching', 'Why caches lie']);
  assert.deepEqual(pageOffers(lines, '@-topics-3', [], 8).map((one) => one.words), ['Why caches lie']);
  assert.deepEqual(pageOffers(lines, 'cach', ['@-topics-2'], 1).map((one) => one.words), ['Caching']);
  assert.equal(pageOffers(lines, 'Caching', [], 8)[0]!.icon, '📘');
});

test('a page named is called by its title, and one whoever looks may not read is a hidden page, never by its title', () => {
  const others = { [PAGES]: pagesNamed(lines) };
  assert.equal(named(field, '@-topics-1', others)?.words, 'Caching');
  const hidden = named(field, '@-topics-99', others);
  assert.deepEqual([hidden?.words, hidden?.hidden, hidden?.gone], [HIDDEN_PAGE, true, false]);
  assert.equal(named(field, 'learn-docs', others)?.hidden, true, 'a library is no page a relation names');
});
