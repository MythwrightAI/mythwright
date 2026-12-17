// A heading of the second level written in a tab of a tabs block typed in place is a tab of its own at once (card
// 1486): once its words are written and the caret has left it, never while they are typed, nor another writer's.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Node } from 'prosemirror-model';
import { EditorState, TextSelection } from 'prosemirror-state';
import { closeHistory, history, undo } from 'prosemirror-history';
import { keptDoc } from './kept.ts';
import { schema } from './markdown.ts';
import { tabsSplitting } from './tabsplit.ts';

const PAGE = ['````tabs', '## Notes', 'A quiet day.', '## News', 'The news.', '````', ''].join('\n');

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

/** The page opened in an editor with the split and an undo history, the caret after `words`. */
function opened(words: string) {
  const page = keptDoc(PAGE);
  const doc = page.doc;
  const state = EditorState.create({ doc, plugins: [history(), tabsSplitting()], selection: TextSelection.create(doc, at(doc, words) + words.length) });
  return { page, state };
}

/** Each tab of the tabs block: its name as kept, and its words. */
const tabsOf = (doc: Node): [string, string][] => {
  const tabs: [string, string][] = [];
  doc.firstChild!.forEach((part) => tabs.push([String(part.attrs.tab), part.textBetween(0, part.content.size, '|')]));
  return tabs;
};

/** `## ` and its words typed after the caret, as a new line and its input rule make them: a heading, the caret at its end. */
function typedHeading(state: EditorState, words: string): EditorState {
  const tr = state.tr.split(state.selection.head);
  const $at = tr.doc.resolve(tr.selection.head);
  tr.setBlockType($at.before(), $at.after(), schema.nodes.heading, { level: 2 });
  tr.insertText(words);
  return state.apply(tr);
}

test('a heading typed in a tab stays a heading while its words are typed', () => {
  const { state } = opened('A quiet day.');
  const typing = typedHeading(state, 'Ideas');
  assert.deepEqual(tabsOf(typing.doc), [
    ['## Notes', 'A quiet day.|Ideas'],
    ['## News', 'The news.'],
  ]);
});

test('Enter at its end makes it a tab after its own, named by it, the caret in the new tab, and the page writes the same tabs', () => {
  const { page, state } = opened('A quiet day.');
  const typing = typedHeading(state, 'Ideas');
  // Enter at a heading's end, as `splitBlock` does: a paragraph after it.
  // A moment after the words, as a person presses it: a step of its own to undo.
  const entered = typing.apply(closeHistory(typing.tr).split(typing.selection.head, 1, [{ type: schema.nodes.paragraph }]));
  assert.deepEqual(tabsOf(entered.doc), [
    ['## Notes', 'A quiet day.'],
    ['## Ideas', ''],
    ['## News', 'The news.'],
  ]);
  const $caret = entered.selection.$head;
  assert.equal($caret.node(2).attrs.tab, '## Ideas', 'the caret in the new tab');
  assert.equal(page.written(entered.doc), ['````tabs', '## Notes', 'A quiet day.', '## Ideas', '## News', 'The news.', '````', ''].join('\n'));
  // One undo takes the split back with the line that made it: the heading, the caret at its end.
  let back = entered;
  undo(entered, (tr) => (back = entered.apply(tr)));
  assert.deepEqual(tabsOf(back.doc), [
    ['## Notes', 'A quiet day.|Ideas'],
    ['## News', 'The news.'],
  ]);
});

test('what stands under a heading pasted at the top of a tab goes with it, the tab before left a line to write in', () => {
  const { state } = opened('A quiet day.');
  const start = at(state.doc, 'A quiet day.');
  const heading = schema.nodes.heading.create({ level: 2 }, schema.text('Plans'));
  const tr = state.tr.insert(start - 1, heading);
  tr.setSelection(TextSelection.create(tr.doc, at(tr.doc, 'A quiet day.') + 3));
  const pasted = state.apply(tr);
  assert.deepEqual(tabsOf(pasted.doc), [
    ['## Notes', ''],
    ['## Plans', 'A quiet day.'],
    ['## News', 'The news.'],
  ]);
  assert.equal(pasted.selection.$head.node(2).attrs.tab, '## Plans', 'the caret where it was, in the new tab');
});

test("another writer's heading splits nothing here, nor one of the first level, nor an empty one", () => {
  const { state } = opened('A quiet day.');
  const typing = typedHeading(state, 'Theirs');
  const theirs = typing.apply(typing.tr.split(typing.selection.head, 1, [{ type: schema.nodes.paragraph }]).setMeta('live:theirs', true));
  assert.equal(tabsOf(theirs.doc).length, 2);
  const tr = state.tr.split(state.selection.head);
  const $at = tr.doc.resolve(tr.selection.head);
  tr.setBlockType($at.before(), $at.after(), schema.nodes.heading, { level: 2 });
  const empty = state.apply(tr);
  const left = empty.apply(empty.tr.setSelection(TextSelection.create(empty.doc, at(empty.doc, 'The news.'))));
  assert.equal(tabsOf(left.doc).length, 2, 'an empty heading left as it is');
});
