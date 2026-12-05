import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { siteOf } from './siteof.ts';

test('the site an outside link names is its host and port, and nothing for what is no outside link', () => {
  const cases: [string, string | null][] = [
    ['https://Example.com/a?b', 'example.com'],
    ['http://127.0.0.1:8123/x', '127.0.0.1:8123'],
    ['topic:abc', null],
    ['mailto:a@example.com', null],
    ['https://user@example.com/', null],
    ['https://.example.com/', null],
  ];
  for (const [href, site] of cases) assert.equal(siteOf(href), site, href);
});
