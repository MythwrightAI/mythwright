import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EditorState } from 'prosemirror-state';
import { confirmed, confirmedDoc, live, received, sendable } from './collab.ts';
import { kept } from './kept.ts';
import { schema } from './markdown.ts';

const TEXT = 'One.\n\nTwo.\n';
const box = kept(TEXT);

/** The page written with others at version `at`, from `TEXT`. */
const opened = (at = 0) => EditorState.create({ doc: box.doc, plugins: [live(at)] });
const written = (state: EditorState) => box.written(state.doc);
const writtenDoc = (doc: NonNullable<ReturnType<typeof confirmedDoc>>) => box.written(doc);

test('the document at the version a page has is what it shows with its own steps not yet taken undone', () => {
  let state = opened(3);
  assert.equal(writtenDoc(confirmedDoc(state)!), TEXT, 'nothing unsent: what it shows');
  state = state.apply(state.tr.insertText(' More', 5));
  state = state.apply(state.tr.insertText('Zero. ', 1));
  assert.equal(written(state), 'Zero. One. More\n\nTwo.\n');
  assert.equal(sendable(state)?.version, 3);
  assert.equal(writtenDoc(confirmedDoc(state)!), TEXT, 'both its own steps undone, the last first');
  // The first taken: the version moves on, and the document there holds it.
  state = state.apply(confirmed(state, 1));
  assert.equal(writtenDoc(confirmedDoc(state)!), 'One. More\n\nTwo.\n');
});

test('with others steps put under its own the document at its version is the rooms there', () => {
  let state = opened();
  state = state.apply(state.tr.insertText(' Mine', 5));
  // Somebody else's step, taken by the room first: words at the start of the second paragraph.
  const theirs = EditorState.create({ doc: box.doc });
  const step = theirs.tr.insertText('Theirs ', 7).steps[0]!.toJSON();
  state = state.apply(received(state, schema, [step]));
  assert.equal(written(state), 'One. Mine\n\nTheirs Two.\n');
  assert.equal(writtenDoc(confirmedDoc(state)!), 'One.\n\nTheirs Two.\n', "the room's at version one: theirs, not hers");
});
