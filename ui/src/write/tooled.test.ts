import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EditorState, TextSelection } from 'prosemirror-state';
import type { Tool } from '../format.ts';
import { kept } from './kept.ts';
import { commandOf, linkAt, linkTo } from './tooled.ts';

/** `markdown` with the cursor in the words `at` (or on them all, with `chosen`), each tool used in turn, written back. */
function used(markdown: string, at: string, tools: Tool[], chosen = false): string {
  const box = kept(markdown);
  let state = EditorState.create({ doc: box.doc });
  let from = -1;
  state.doc.descendants((node, pos) => {
    if (from < 0 && node.isText && node.text!.includes(at)) from = pos + node.text!.indexOf(at);
  });
  assert.ok(from >= 0, `"${at}" is in ${JSON.stringify(markdown)}`);
  state = state.apply(state.tr.setSelection(TextSelection.create(state.doc, from, chosen ? from + at.length : from)));
  for (const tool of tools) {
    const command = commandOf(tool);
    assert.ok(command, tool);
    command(state, (tr) => (state = state.apply(tr)));
  }
  return box.written(state.doc);
}

test('the list tools make a line an item, take it out again, and turn one kind of list into the other', () => {
  assert.equal(used('One\n\nTwo\n', 'Two', ['bullets']), 'One\n\n- Two\n');
  assert.equal(used('One\n\nTwo\n', 'Two', ['bullets', 'bullets']), 'One\n\nTwo\n');
  assert.equal(used('- one\n- two\n', 'two', ['numbers']), '1. one\n2. two\n');
  assert.equal(used('1. one\n2. two\n', 'one', ['bullets']), '- one\n- two\n');
});

test('the kind of line makes it a heading, plain again when it is chosen twice, and takes an item out of its list to be one', () => {
  assert.equal(used('Goal\n', 'Goal', ['h1']), '# Goal\n');
  assert.equal(used('Goal\n', 'Goal', ['h2', 'h2']), 'Goal\n');
  assert.equal(used('# Goal\n', 'Goal', ['h3']), '### Goal\n');
  assert.equal(used('# Goal\n', 'Goal', ['text']), 'Goal\n');
  assert.equal(used('- one\n- two\n', 'one', ['h1']), '# one\n\n- two\n');
  assert.equal(used('> said\n', 'said', ['text']), 'said\n');
});

test('bold, italic and code mark the words chosen, and take the mark away again', () => {
  assert.equal(used('Ship it now.\n', 'it', ['bold'], true), 'Ship **it** now.\n');
  assert.equal(used('Ship it now.\n', 'it', ['bold', 'bold'], true), 'Ship it now.\n');
  assert.equal(used('Ship it now.\n', 'it', ['italic'], true), 'Ship *it* now.\n');
  assert.equal(used('Run the tests.\n', 'tests', ['code'], true), 'Run the `tests`.\n');
});

test('a quote and a block of code are made and taken away', () => {
  assert.equal(used('Said\n', 'Said', ['quote']), '> Said\n');
  assert.equal(used('> Said\n', 'Said', ['quote']), 'Said\n');
  assert.equal(used('let x\n', 'let', ['block']), '```\nlet x\n```\n');
  assert.equal(used('```\nlet x\n```\n', 'let', ['block']), 'let x\n');
});

test('a link is put on the words chosen, found again with the cursor in it, changed, and taken away', () => {
  const box = kept('See the docs.\n');
  let state = EditorState.create({ doc: box.doc });
  state = state.apply(state.tr.setSelection(TextSelection.create(state.doc, 5, 13)));
  linkTo('https://example.org')(state, (tr) => (state = state.apply(tr)));
  assert.equal(box.written(state.doc), 'See [the docs](https://example.org).\n');
  state = state.apply(state.tr.setSelection(TextSelection.create(state.doc, 8)));
  assert.deepEqual(linkAt(state), { href: 'https://example.org', from: 5, to: 13 });
  linkTo('https://example.org/2')(state, (tr) => (state = state.apply(tr)));
  assert.equal(box.written(state.doc), 'See [the docs](https://example.org/2).\n');
  linkTo('')(state, (tr) => (state = state.apply(tr)));
  assert.equal(box.written(state.doc), 'See the docs.\n');
});
