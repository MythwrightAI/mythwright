// A page's tabs block typed in place in the editor (card 1486): read as its
// tabs, written back byte for byte where nothing changed, and only the tab
// written in changed where one is, the page's text kept a tabs fence with
// `##` headings.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Node } from 'prosemirror-model';
import { EditorState } from 'prosemirror-state';
import { decidesIn, readPlaced } from '../decideplaced.ts';
import { keptDoc } from './kept.ts';
import { parsed, schema, written } from './markdown.ts';

const DAY = ['The day, at a glance.', '', '# Thursday', '', '````tabs', '## Notes', 'A quiet day of notes.', '', '### Later', 'Notes written in the evening.', '## News', 'The news of the day.', '', '```text', '## not a tab', '```', '## Markets', 'Shares rose a little.', '````', '', '# After', 'Under the tabs.', ''].join('\n');
const STARTED = '```tabs\n## Notes\n\n## News\n\n## Markets\n```\n';
const VOTE = ['Ship it?', '', '```decide', 'Yes | No', '```', '', '`````tabs', '## Plan', 'The first plan.', '## Vote', 'Ship it?', '', '```decide', 'Yes | No', '```', '## Inside', '````tabs', '## Deeper', 'Hidden deeper.', '````', '`````', ''].join('\n');

/** The text opened in the editor and written back with nothing changed. */
const opened = (markdown: string): string => {
  const page = keptDoc(markdown);
  return page.written(page.doc);
};

/** Where `words` first stand in the document's text. */
function at(doc: Node, words: string): number {
  let pos = -1;
  doc.descendants((node, offset) => {
    if (pos >= 0 || !node.isText) return pos < 0;
    const found = node.text!.indexOf(words);
    if (found >= 0) pos = offset + found;
    return false;
  });
  assert.ok(pos >= 0, `“${words}” is in the document`);
  return pos;
}

/** The tabs block at the top of a document, its first typed block. */
const tabsOf = (doc: Node): Node => {
  let found: Node | null = null;
  doc.forEach((child) => (found ??= child.type === schema.nodes.layout_block ? child : null));
  assert.ok(found, 'a tabs block typed in place');
  return found;
};

test('a tabs block at the top of a page is read as its tabs, each with its heading kept and its words as blocks', () => {
  const tabs = tabsOf(parsed(DAY));
  assert.equal(tabs.attrs.params, 'tabs');
  assert.equal(tabs.attrs.fence, '````');
  assert.deepEqual(
    tabs.content.content.map((part) => part.attrs.tab),
    ['## Notes', '## News', '## Markets'],
  );
  assert.deepEqual(
    tabs.child(0).content.content.map((block) => block.type.name),
    ['paragraph', 'heading', 'paragraph'],
  );
  // The block of code in News is a block of code there, its heading no tab.
  assert.equal(tabs.child(1).child(1).type, schema.nodes.code_block);
});

test('tabs inside a tab, tabs in a column, and words before the first tab stay blocks of code', () => {
  const vote = tabsOf(parsed(VOTE));
  assert.equal(vote.child(2).child(0).type, schema.nodes.code_block);
  const column = parsed('````columns\n```tabs\n## One\n```\n---\nTwo.\n````\n').child(0);
  assert.equal(column.child(0).child(0).type, schema.nodes.code_block);
  assert.equal(parsed('```tabs\nWords first.\n## One\n```\n').child(0).type, schema.nodes.code_block);
  assert.equal(parsed('```tabs\nNo tabs at all.\n```\n').child(0).type, schema.nodes.code_block);
});

test('a page of tabs opened and left is written back byte for byte', () => {
  for (const text of [DAY, STARTED, VOTE]) assert.equal(opened(text), text, text);
});

test('words typed in one tab change only that tab, the others and the lines between them as written', () => {
  const page = keptDoc(DAY);
  const state = EditorState.create({ doc: page.doc });
  const from = at(page.doc, 'quiet');
  const after = page.written(state.apply(state.tr.insertText('calm', from, from + 'quiet'.length)).doc);
  assert.equal(after, DAY.replace('A quiet day', 'A calm day'));
  // An empty tab written in: its words under its heading, the empty lines before the next tab kept.
  const begun = keptDoc(STARTED);
  const empty = EditorState.create({ doc: begun.doc });
  const inNotes = tabsOf(begun.doc).child(0);
  assert.equal(inNotes.childCount, 1);
  const into = 3;
  assert.equal(empty.doc.resolve(into).parent.type, schema.nodes.paragraph);
  assert.equal(begun.written(empty.apply(empty.tr.insertText('Bought milk.', into)).doc), '```tabs\n## Notes\nBought milk.\n\n## News\n\n## Markets\n```\n');
});

test('tabs written whole are a fence of headings, an empty tab its heading alone, and read back as the same blocks', () => {
  assert.equal(written(parsed(STARTED)), STARTED);
  for (const text of [DAY, STARTED, VOTE]) assert.ok(parsed(written(parsed(text))).eq(parsed(text)), text);
});

test('a question in a typed tab keeps the id and the words it has on the page read', () => {
  const doc = parsed(VOTE);
  const found = decidesIn(doc);
  assert.deepEqual(
    found.map((one) => [one.block.id, one.within ?? null]),
    [['ship-it', null], ['ship-it-2', 0]],
  );
  // Each where it stands, for the editor to draw it from.
  assert.ok(found.every((one) => one.at !== undefined && doc.nodeAt(one.at!)?.type === schema.nodes.code_block));
  // Read, the question in the tab is read in its page: its block is drawn from what it is.
  const read = readPlaced(VOTE);
  assert.ok(read.includes('"id":"ship-it-2"'), read);
});
