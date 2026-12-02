import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Node } from 'prosemirror-model';
import { EditorState, TextSelection } from 'prosemirror-state';
import { kept } from './kept.ts';
import { schema } from './markdown.ts';

/** The text, opened in the box and written back with nothing changed. */
const opened = (markdown: string) => {
  const box = kept(markdown);
  return box.written(box.doc);
};

/** The text with `change` made to what it is read as, written back. */
function changed(markdown: string, change: (doc: Node) => Node): string {
  const box = kept(markdown);
  return box.written(change(box.doc));
}

/** The words of the nth block replaced by `words`, as a person typing there would. */
const retyped = (nth: number, words: string) => (doc: Node) => {
  let at = 0;
  for (let i = 0; i < nth; i++) at += doc.child(i).nodeSize;
  const state = EditorState.create({ doc });
  return state.apply(state.tr.insertText(words, at + 1, at + doc.child(nth).nodeSize - 1)).doc;
};

/** The nth block taken away. */
const without = (nth: number) => (doc: Node) => {
  let at = 0;
  for (let i = 0; i < nth; i++) at += doc.child(i).nodeSize;
  const state = EditorState.create({ doc });
  return state.apply(state.tr.delete(at, at + doc.child(nth).nodeSize)).doc;
};

/** A paragraph added after the nth block. */
const added = (nth: number, words: string) => (doc: Node) => {
  let at = 0;
  for (let i = 0; i <= nth; i++) at += doc.child(i).nodeSize;
  const state = EditorState.create({ doc });
  return state.apply(state.tr.insert(at, schema.node('paragraph', null, schema.text(words)))).doc;
};

const CARDS = [
  // As `mw board add` leaves one: a line, no end of line after it.
  'Write a README for the shop',
  // As an agent writes one: a paragraph, then a list straight under it, bold in it, and a path with marks in it.
  "A card's Details is a plain text box.\n\nWanted:\n- **The same editor** (ui/src/write/writer.tsx, ProseMirror): headings, lists.\n- **Still plain Markdown underneath:** what is kept stays Markdown.\n",
  // Headings of each level, a nested list begun with stars and indented by four, numbered steps.
  '# Goal\n\nShip it.\n\n## Steps\n\n1. Build\n2. Test\n   1. unit\n   2. walks\n\n### Notes\n\n* one\n    * nested\n* two\n',
  // A fence with a language, an indented block of code, a quote, a rule.
  '```rust\nfn main() {\n    println!("hi");\n}\n```\n\n    indented code\n\n> Somebody said\n> this.\n\n---\n\nAfter.\n',
  // Links of every kind, a picture, marks a page reads as meant, escapes.
  'See [the docs](https://example.org/docs "Docs"), <https://example.org>, and ![a chart](attachment:ratt_1a2b "side").\n\nA *star* and __bold__, `code_with_marks*`, snake_case, 2 \\* 3 and a [ ] box.\n',
  // A table, kept as its lines.
  '| What | When |\n|------|-----:|\n| ship | soon |\n\nUnder it.\n',
  // Lines wrapped by hand inside a paragraph, CRLF, empty lines at both ends, a link's definition.
  '\n\nFirst line\nsecond line\r\nthird line\n\n[ref]: https://example.org\n\nUses [ref].\n\n\n',
  // Raw HTML, which the box reads as text.
  '<details>\n<summary>More</summary>\nHidden\n</details>\n',
  '',
];

test('a card opened in the box and left is written back byte for byte', () => {
  for (const text of CARDS) assert.equal(opened(text), text, JSON.stringify(text));
});

test('a block changed is written again, and every other block stays as it was written', () => {
  const text = '# Goal\n\nShip it.\n\n* one\n    * nested\n* two\n\nA *star* and __bold__.\n';
  assert.equal(changed(text, retyped(1, 'Ship it now.')), '# Goal\n\nShip it now.\n\n* one\n    * nested\n* two\n\nA *star* and __bold__.\n');
  assert.equal(changed(text, without(1)), '# Goal\n\n* one\n    * nested\n* two\n\nA *star* and __bold__.\n');
  assert.equal(changed(text, added(0, 'New')), '# Goal\n\nNew\n\nShip it.\n\n* one\n    * nested\n* two\n\nA *star* and __bold__.\n');
});

test('a paragraph with a list straight under it, the paragraph changed, keeps the list apart from it', () => {
  const text = 'Wanted:\n- one\n- two';
  assert.equal(changed(text, retyped(0, 'Wanted now:')), 'Wanted now:\n- one\n- two');
  assert.equal(changed(text, without(0)), '- one\n- two');
});

test('two blocks with nothing but a line between them, the first taken away, are not run together', () => {
  assert.equal(changed('Para\n- list\n\nPara two\n', without(1)), 'Para\n\nPara two\n');
});

test('what a person writes in an empty box is Markdown, with no end of line added after it', () => {
  const box = kept('');
  const doc = schema.node('doc', null, [
    schema.node('heading', { level: 1 }, schema.text('Goal')),
    schema.node('bullet_list', { tight: true }, [
      schema.node('list_item', null, [schema.node('paragraph', null, [schema.text('a '), schema.text('bold', [schema.marks.strong.create()]), schema.text(' word')])]),
      schema.node('list_item', null, [schema.node('paragraph', null, schema.text('two'))]),
    ]),
    schema.node('paragraph'),
  ]);
  assert.equal(box.written(doc), '# Goal\n\n- a **bold** word\n- two');
});

test('a box emptied is empty, and empty lines in it are nothing', () => {
  assert.equal(kept('Some words.\n').written(schema.node('doc', null, [schema.node('paragraph')])), '');
  assert.equal(changed('One\n\nTwo\n', (doc) => doc.copy(doc.content.append(schema.node('doc', null, [schema.node('paragraph')]).content))), 'One\n\nTwo\n');
});

test('a line ended inside a paragraph stays a line of its own, and a line that would begin a list is marked as meant', () => {
  const box = kept('First line\nsecond line\n');
  assert.equal(box.doc.firstChild?.textContent, 'First line\nsecond line');
  const state = EditorState.create({ doc: box.doc });
  const end = box.doc.firstChild!.nodeSize - 1;
  const typed = state.apply(state.tr.setSelection(TextSelection.create(box.doc, end)).insertText('\n- not a list'));
  assert.equal(box.written(typed.doc), 'First line\nsecond line\n\\- not a list\n');
});

test('a block of code left open to the end is written again rather than having anything run into it', () => {
  const text = 'Words.\n\n```\nopen to the end\n';
  assert.equal(opened(text), text);
  assert.equal(changed(text, added(1, 'After')), 'Words.\n\n```\nopen to the end\n```\n\nAfter\n');
});

test('a card is read as the blocks it says: headings, lists in lists, code, links, a table', () => {
  const kinds = (doc: Node) => doc.content.content.map((block) => (block.type.name === 'heading' ? `h${block.attrs.level}` : block.type.name));
  assert.deepEqual(kinds(kept(CARDS[2]!).doc), ['h1', 'paragraph', 'h2', 'ordered_list', 'h3', 'bullet_list']);
  assert.equal(kept(CARDS[2]!).doc.lastChild!.firstChild!.childCount, 2, 'the item with an item under it');
  assert.deepEqual(kinds(kept(CARDS[3]!).doc), ['code_block', 'code_block', 'blockquote', 'horizontal_rule', 'paragraph']);
  assert.equal(kept(CARDS[3]!).doc.firstChild!.attrs.params, 'rust');
  const links: string[] = [];
  kept(CARDS[4]!).doc.descendants((node) => {
    for (const mark of node.marks) if (mark.type.name === 'link') links.push(mark.attrs.href);
    if (node.type.name === 'image') links.push(node.attrs.src);
  });
  assert.deepEqual([...new Set(links)], ['https://example.org/docs', 'https://example.org', 'attachment:ratt_1a2b']);
  assert.deepEqual(kinds(kept(CARDS[5]!).doc), ['pipe_table', 'paragraph']);
});

test('whatever block of a card is changed, what is written is read back as what was changed', () => {
  for (const text of CARDS.filter((one) => one !== '')) {
    const box = kept(text);
    // The last words of every block changed in turn, each written back and read again.
    box.doc.forEach((_block, offset, nth) => {
      let end = -1;
      box.doc.nodesBetween(offset, offset + box.doc.child(nth).nodeSize, (node, pos) => {
        if (node.isTextblock) end = pos + node.nodeSize - 1;
      });
      if (end < 0) return;
      const state = EditorState.create({ doc: box.doc });
      const now = state.apply(state.tr.insertText(' more', end)).doc;
      const again = kept(box.written(now)).doc;
      assert.ok(again.eq(now), `${JSON.stringify(text)}, block ${nth}: ${JSON.stringify(box.written(now))}`);
    });
  }
});
