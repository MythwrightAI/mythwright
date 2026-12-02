import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { LAYOUT_LANGUAGES, isLayoutLanguage, layoutOf } from './layouts.ts';
import { offeredOf, SHIPPED_OFFERED } from './layoutoffered.ts';
import { read } from './prose.ts';

const CASES = JSON.parse(readFileSync(new URL('./layoutofferedcases.json', import.meta.url), 'utf8')) as { text: string; wrong: string | null }[];

test('a file of what the menu offers reads, or says what is wrong with it as the daemon does', () => {
  for (const { text, wrong } of CASES) {
    const found = offeredOf(text);
    assert.equal('wrong' in found ? found.wrong : null, wrong, text);
  }
});

test('what ships offers every kind of layout block, each a block that reads', () => {
  const kinds = new Set<string>();
  for (const offered of SHIPPED_OFFERED) {
    for (const block of read(offered.text)) {
      if (block.is !== 'code' || !isLayoutLanguage(block.lang)) continue;
      kinds.add(block.lang);
      const found = layoutOf(block.lang, block.text);
      assert.ok('layout' in found, `${offered.title}: ${'wrong' in found ? found.wrong : ''}`);
    }
  }
  assert.deepEqual([...kinds].sort(), [...LAYOUT_LANGUAGES].sort());
});
