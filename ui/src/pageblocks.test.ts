import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { blockOf, held, tookOut, withBlock, without } from './pageblocks.ts';

interface Case {
  says?: string;
  body: string;
  sub: string[];
  [key: string]: unknown;
}

const CASES = JSON.parse(readFileSync(new URL('./heldcases.json', import.meta.url), 'utf8')) as Record<string, Case[]>;
const subOf = (pages: string[]) => (page: string) => pages.includes(page);

test('which paragraph is a sub-page block is read as the daemon reads it', () => {
  for (const one of CASES.held!) {
    assert.deepEqual(
      held(one.body, subOf(one.sub)).map((block) => block.page),
      one.blocks,
      one.says,
    );
  }
  for (const one of CASES.block as unknown as { page: string; title: string; gives: string }[]) {
    assert.equal(blockOf(one.page, one.title), one.gives);
  }
});

test('a block is put in and taken out as a paragraph of its own, as the daemon does', () => {
  for (const one of CASES.without!) assert.equal(without(one.body, one.page as string, subOf(one.sub)), one.gives, one.says);
  for (const one of CASES.with!) assert.equal(withBlock(one.body, one.paragraph as string, (one.before as string | null) ?? null, subOf(one.sub)), one.gives, one.says);
});

test('what an edit took out is the blocks it had and has no longer, and a block moved is not taken out', () => {
  const sub = subOf(['a', 'b']);
  assert.deepEqual(tookOut('[A](topic:a)\n\n[B](topic:b)\n', '[B](topic:b)\n', sub), ['a']);
  assert.deepEqual(tookOut('[A](topic:a)\n\n[B](topic:b)\n', '[B](topic:b)\n\n[A](topic:a)\n', sub), []);
  assert.deepEqual(tookOut('[A](topic:a)\n', 'Words [A](topic:a) here.\n', sub), ['a']);
});
