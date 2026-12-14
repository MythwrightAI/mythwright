import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Node } from 'prosemirror-model';
import { EditorState } from 'prosemirror-state';
import { keptDoc } from './kept.ts';
import { fits, gapsOf, movableAt, movablesOf, moveTo, movesOf, stepped } from './laidmoves.ts';
import { parsed } from './markdown.ts';

const PAGE = 'Before.\n\n```section\n# In the section\nIts words.\n```\n\nAfter.\n';
const COLUMNS = 'Top.\n\n````columns\n## Left\n---\n## Right\nMore.\n````\n';

/** Where the block whose words begin with `words` begins. */
function blockOf(doc: Node, words: string): number {
  const found = movablesOf(doc).find((one) => one.node.textContent.startsWith(words) && one.node.type.name !== 'layout_block');
  assert.ok(found, `no block “${words}”`);
  return found.pos;
}

/** The text of the page once the block saying `words` is moved by `by` steps (each Move up or Move down), as the editor writes it back. */
function stepping(markdown: string, words: string, by: -1 | 1, times = 1): string {
  const page = keptDoc(markdown);
  let state = EditorState.create({ doc: page.doc });
  for (let n = 0; n < times; n++) {
    const from = blockOf(state.doc, words);
    const gap = stepped(state.doc, from, by);
    assert.ok(gap, `no step ${by} for “${words}”`);
    state = state.apply(moveTo(state.tr, from, gap));
  }
  return page.written(state.doc);
}

test('every place a block may be put is listed in the order it is read, the parts of a section among them', () => {
  const doc = parsed(PAGE);
  const gaps = gapsOf(doc);
  // Before "Before.", before the section, inside its part (before the heading, before the words, at its end), after the section, after "After.".
  assert.deepEqual(gaps.map((gap) => [gap.holder === null ? 'page' : 'part', gap.index]), [['page', 0], ['page', 1], ['part', 0], ['part', 1], ['part', 2], ['page', 2], ['page', 3]]);
  assert.equal(movablesOf(doc).length, 5, 'the three blocks of the page and the two in the section');
});

test('a block moved down past a section goes into it, and out of it again at its foot', () => {
  assert.equal(stepping(PAGE, 'Before.', 1), '```section\nBefore.\n\n# In the section\nIts words.\n```\n\nAfter.\n');
  assert.equal(stepping(PAGE, 'Before.', 1, 3), '```section\n# In the section\nIts words.\n\nBefore.\n```\n\nAfter.\n');
  assert.equal(stepping(PAGE, 'Before.', 1, 4), '```section\n# In the section\nIts words.\n```\n\nBefore.\n\nAfter.\n');
});

test('a block moved up out of a section stands before it, and the section keeps what is left in it', () => {
  assert.equal(stepping(PAGE, 'In the section', -1), 'Before.\n\n# In the section\n\n```section\nIts words.\n```\n\nAfter.\n');
  assert.equal(stepping(PAGE, 'After.', -1), 'Before.\n\n```section\n# In the section\nIts words.\n\nAfter.\n```\n');
});

test('the last block taken out of a part leaves an empty line in it to type in', () => {
  const once = stepping(COLUMNS, 'Left', -1);
  assert.equal(once, 'Top.\n\n## Left\n\n````columns\n&nbsp;\n---\n## Right\nMore.\n````\n', 'the empty line kept as a line of its own');
  const doc = parsed(once);
  const columns = doc.child(2);
  assert.equal(columns.type.name, 'layout_block');
  assert.equal(columns.child(0).childCount, 1);
  assert.equal(columns.child(0).child(0).type.name, 'paragraph');
  assert.equal(columns.child(0).child(0).content.size, 0);
  assert.equal(columns.child(1).textContent, 'RightMore.', 'the other column as it was');
});

test('a block goes from one column to the next by its steps', () => {
  // Down from the left column's only block: into the right column, before its heading.
  const moved = stepping(COLUMNS, 'Left', 1);
  const doc = parsed(moved);
  const columns = doc.child(1);
  assert.deepEqual([columns.child(0).textContent, columns.child(1).textContent], ['', 'LeftRightMore.']);
});

test('a block is never put inside itself, nor where it is', () => {
  const doc = parsed(PAGE);
  const section = movablesOf(doc).find((one) => one.node.type.name === 'layout_block')!;
  const inside = gapsOf(doc).filter((gap) => gap.holder !== null);
  assert.ok(inside.every((gap) => !fits(doc, section.pos, gap)), 'a section is not put in its own part');
  assert.ok(!fits(doc, section.pos, { at: section.pos, holder: null, index: 1 }), 'nor before itself');
  assert.ok(!fits(doc, section.pos, { at: section.pos + section.node.nodeSize, holder: null, index: 2 }), 'nor after itself');
  // The section moved down goes past "After.", not into anything of its own.
  const gap = stepped(doc, section.pos, 1)!;
  assert.deepEqual([gap.holder, gap.index], [null, 3]);
});

test('Move up is not offered at the very top, nor Move down at the very foot', () => {
  const doc = parsed(PAGE);
  assert.deepEqual(movesOf(doc, blockOf(doc, 'Before.')), { up: false, down: true });
  assert.deepEqual(movesOf(doc, blockOf(doc, 'After.')), { up: true, down: false });
  assert.deepEqual(movesOf(doc, blockOf(doc, 'Its words.')), { up: true, down: true });
});

test('the block a place is in is the innermost a part or the page holds', () => {
  const doc = parsed(PAGE);
  const words = blockOf(doc, 'Its words.');
  assert.equal(movableAt(doc, words + 2), words);
  assert.equal(movableAt(doc, 2), 0);
});
