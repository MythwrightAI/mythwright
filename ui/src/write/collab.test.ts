import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EditorState } from 'prosemirror-state';
import { confirmed, confirmedDoc, live, received, sendable } from './collab.ts';
import { kept } from './kept.ts';
import type { Node } from 'prosemirror-model';
import { baseOf, heldApart, parsed, schema, written as writtenOf } from './markdown.ts';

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

// Card 1209: a page opened in a second window after the first saved held another document than the first, and each
// place one said was another place in the other. Markdown cannot write every document the editor holds as itself.
const n = schema.nodes;
const line = (words = '') => n.paragraph.create(null, words ? schema.text(words) : null);
const item = (words: string, checked: boolean | null = false) => n.list_item.create({ checked }, line(words));
const list = (...items: ReturnType<typeof item>[]) => n.bullet_list.create({ tight: true }, items);
/** Three lists one after another, as Enter twice in the middle of a to-do list and `[] ` typed on the line left make them. */
const threeLists = n.doc.create(null, [n.heading.create({ level: 2 }, schema.text('Today')), list(item('Dishes'), item('Clean litter box')), list(item('')), list(item('Post on LinkedIn'))]);
/** Where the words of the block saying `words` begin. */
const startOf = (doc: Node, words: string) => {
  let at = -1;
  doc.descendants((node, pos) => {
    if (at < 0 && node.isTextblock && node.textContent === words) at = pos + 1;
    return at < 0;
  });
  return at;
};
const linesOf = (doc: Node) => {
  const lines: string[] = [];
  doc.descendants((node) => (node.isTextblock ? (lines.push(node.textContent), false) : true));
  return lines;
};

test('what a document is saved as is said apart where it is read back as another document, and not where it is read as itself', () => {
  const apart = [
    threeLists,
    n.doc.create(null, [list(item('a', null), item('b', null)), list(item('c', null))]),
    // An empty line inside an item, as Backspace at the start of an empty item leaves it.
    n.doc.create(null, [n.bullet_list.create({ tight: true }, [n.list_item.create({ checked: null }, [line('a'), line()])]), line('b')]),
    // An empty line at the very end, which is not kept.
    n.doc.create(null, [line('a'), line()]),
  ];
  for (const doc of apart) {
    const text = writtenOf(doc);
    assert.equal(parsed(text).eq(doc), false, `read back as another: ${doc}`);
    const said = heldApart(doc, text);
    assert.ok(said, `said apart: ${doc}`);
    assert.ok(baseOf(text, said).eq(doc), 'a page that joins goes from the document itself');
  }
  for (const text of ['## Today\n\n- [ ] Dishes\n- [ ]\n- [ ] Post\n', 'a\n\n&nbsp;\n\nb\n', '- a\n- \n- b\n', '1. One\n2. Two\n']) {
    assert.equal(heldApart(parsed(text), text), null, `nothing said apart where the text is read as itself: ${JSON.stringify(text)}`);
  }
  assert.ok(baseOf('a\n', { type: 'no such node' }).eq(parsed('a\n')), 'a document this editor cannot read: its text');
});

test('words typed at the start of an item after an empty one land there in a page that joined after a save', () => {
  // The first window holds three lists; it saves. The second joins: from the text alone it held one list, four places
  // shorter before the item, and the words typed at the start of Post on LinkedIn went in four places earlier.
  const text = writtenOf(threeLists);
  const typed = EditorState.create({ doc: threeLists }).tr.insertText('dsfdsfd', startOf(threeLists, 'Post on LinkedIn')).steps[0]!;
  const fromText = typed.apply(parsed(text));
  assert.ok(fromText.failed !== null || !linesOf(fromText.doc!).includes('dsfdsfdPost on LinkedIn'), 'the cause: from the text alone the words land elsewhere');
  const joined = baseOf(text, heldApart(threeLists, text));
  const there = typed.apply(joined);
  assert.equal(there.failed, null);
  assert.deepEqual(linesOf(there.doc!), ['Today', 'Dishes', 'Clean litter box', '', 'dsfdsfdPost on LinkedIn']);
  assert.ok(there.doc!.eq(typed.apply(threeLists).doc!), 'both hold the same document');
  // And typed in the second window, at the start of the empty item and of the item after it, the same in the first.
  for (const words of ['', 'Dishes', 'Clean litter box']) {
    const theirs = EditorState.create({ doc: joined }).tr.insertText('x', startOf(joined, words)).steps[0]!;
    assert.ok(theirs.apply(threeLists).doc!.eq(theirs.apply(joined).doc!), `typed at the start of ${JSON.stringify(words)}`);
  }
});
