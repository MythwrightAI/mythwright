import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { anchorOf, blocksOfMarkdown, found, passageOf, rangeOf, spanOf, within } from './anchors.ts';
import type { Anchor } from './anchors.ts';

interface Cases {
  documents: Record<string, string>;
  blocks: [string, [string, string[]][]][];
  found: { said: string; document: string; anchor: Anchor; found: { how: string; block: number; before: string } | null; source?: string }[];
  anchored: { said: string; document: string; block: number; from: number; to: number; anchor: Anchor | null }[];
}
const cases = JSON.parse(readFileSync(new URL('./anchorcases.json', import.meta.url), 'utf8')) as Cases;

test('a Markdown file is read as the blocks it shows, each with the headings over it', () => {
  for (const [name, blocks] of cases.blocks) {
    const read = blocksOfMarkdown(cases.documents[name]!);
    assert.deepEqual(
      read.map((block) => [block.text, block.under]),
      blocks,
      name,
    );
    // Each character is where the file has it.
    for (const block of read) {
      assert.equal(block.at.length, block.text.length, `${name}: ${block.text}`);
      [...block.text].forEach((char, at) => char !== ' ' && assert.equal(cases.documents[name]![block.at[at]!], char, `${name}: ${block.text}[${at}]`));
    }
  }
});

for (const one of cases.found) {
  test(`an anchor is found again: ${one.said}`, () => {
    const source = cases.documents[one.document]!;
    const blocks = blocksOfMarkdown(source);
    const at = found(one.anchor, blocks);
    if (!one.found) {
      assert.equal(at, null);
      return;
    }
    assert.ok(at, 'found');
    const block = blocks[at.block]!;
    assert.deepEqual({ how: at.how, block: at.block, before: block.text.slice(0, at.from) }, one.found);
    const span = spanOf(block, at.from, at.to);
    assert.equal(source.slice(span.from, span.to), one.source);
    // And the characters between those places are the words found.
    assert.deepEqual(within(block, span.from, span.to), { from: at.from, to: at.to });
  });
}

for (const one of cases.anchored) {
  test(`what a comment on a selection is about: ${one.said}`, () => {
    const block = blocksOfMarkdown(cases.documents[one.document]!)[one.block]!;
    const anchor = anchorOf(block, one.from, one.to);
    assert.deepEqual(anchor, one.anchor);
    // What is made is found where it was made.
    if (anchor) {
      const at = found(anchor, blocksOfMarkdown(cases.documents[one.document]!));
      assert.equal(at?.block, one.block);
      assert.equal(at?.how, 'exact');
    }
  });
}

test('every way an anchor is found is a case', () => {
  const hows = new Set(cases.found.map((one) => one.found?.how ?? null));
  assert.deepEqual([...hows].sort(), ['anywhere', 'exact', 'heading', null].sort());
});

test('a passage over several blocks is quoted a line for each, and found again after a change above it or inside it', () => {
  const page = [
    '# Worked',
    '',
    '## An example',
    '',
    'First we weigh the crates, every one of them.',
    '',
    'Then we count them twice.',
    '',
    '- the north shed',
    '- the south shed',
    '',
    'And that is all of it.',
    '',
  ].join('\n');
  const blocks = blocksOfMarkdown(page);
  const first = blocks.findIndex((one) => one.text.startsWith('First we weigh'));
  const last = blocks.findIndex((one) => one.text === 'the south shed');
  const anchor = passageOf(blocks, first, blocks[first]!.text.indexOf('every'), last, 'the south'.length)!;
  assert.deepEqual(anchor, {
    quote: 'every one of them.\nThen we count them twice.\nthe north shed\nthe south',
    before: 'First we weigh the crates, ',
    after: ' shed',
    under: ['Worked', 'An example'],
  });
  const at = found(anchor, blocks)!;
  assert.deepEqual([at.block, at.toBlock, at.how], [first, last, 'exact']);
  const { from, to } = rangeOf(at, blocks);
  assert.equal(page.slice(from, to), 'every one of them.\n\nThen we count them twice.\n\n- the north shed\n- the south');
  // A paragraph written above it moves it, and it is found where it went.
  const above = page.replace('## An example', '## An example\n\nA word first.');
  const moved = found(anchor, blocksOfMarkdown(above))!;
  assert.equal(above.slice(rangeOf(moved, blocksOfMarkdown(above)).from, rangeOf(moved, blocksOfMarkdown(above)).to).startsWith('every one of them.'), true);
  assert.equal(moved.how, 'exact');
  // A line between changed: found by its first and last lines.
  const inside = page.replace('Then we count them twice.', 'Then we count them three times.');
  assert.equal(found(anchor, blocksOfMarkdown(inside))?.how, 'anywhere');
  // Its last line taken out: no longer there.
  assert.equal(found(anchor, blocksOfMarkdown(page.replace('- the south shed\n', ''))), null);
  // Chosen from the very end of a block, it begins at the next; one block is a few words of it.
  assert.equal(passageOf(blocks, first, blocks[first]!.text.length, last, 3)!.quote.split('\n')[0], 'Then we count them twice.');
  assert.deepEqual(passageOf(blocks, first, 0, first, 5), anchorOf(blocks[first]!, 0, 5));
});
