import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lookMarks } from './pagelook.ts';
import { drawTopic } from './topicsite.ts';

const factory = (path: string) => `--page-${path.replace(/\./g, '-')}`;
const site = (path: string) => `--${path.replace(/\./g, '-')}`;

test('a page that says no look wears nothing of one', () => {
  assert.deepEqual(lookMarks({}, factory), { style: {} });
  assert.deepEqual(lookMarks({ scheme: null, typeface: null, text: null }, factory), { style: {} });
});

test("a page's scheme, typeface and text are worn as its tokens' variables, the same in the factory and on its site", () => {
  const look = { scheme: 'scheme.dark', typeface: 'font.family.serif', text: 'text.large' };
  const here = lookMarks(look, factory);
  assert.equal(here['data-look'], 'scheme typeface text');
  assert.equal(here.style['--look-scheme-bg'], 'var(--page-scheme-dark-background)');
  assert.equal(here.style['--look-scheme-on-accent'], 'var(--page-scheme-dark-on-accent)');
  assert.equal(here.style['--look-font'], 'var(--page-font-family-serif)');
  assert.equal(here.style['--look-text-size'], 'var(--page-text-large-font-size, var(--page-text-large))');
  const there = lookMarks(look, site);
  assert.deepEqual(Object.keys(there.style), Object.keys(here.style), 'the same properties in both places');
  assert.equal(there.style['--look-scheme-text'], 'var(--scheme-dark-text)');
});

test("a site's page wears its look on its article, as the factory's page does", () => {
  const drawn = drawTopic({ id: 't1', title: 'Shop', body: 'Words.', look: { scheme: 'scheme.dark', text: 'text.large' } });
  assert.match(drawn.html, /<article class="topic-article" data-topic="t1" data-look="scheme text" style="--look-scheme-bg: var\(--scheme-dark-background\);/);
  assert.match(drawTopic({ id: 't2', title: 'Plain', body: 'Words.' }).html, /<article class="topic-article" data-topic="t2">/);
});
