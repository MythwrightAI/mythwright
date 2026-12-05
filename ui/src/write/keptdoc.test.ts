import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { EditorState } from 'prosemirror-state';
import { escaped, parsed, written } from './markdown.ts';
import { keptDoc } from './kept.ts';

const docs = join(import.meta.dirname, '../../../docs');

/** The text opened in the block editor and written back with nothing changed. */
const opened = (markdown: string) => {
  const page = keptDoc(markdown);
  return page.written(page.doc);
};

/** The text with `words` typed in place of `was`, where it first is, and written back. */
function typed(markdown: string, was: string, words: string): string {
  const page = keptDoc(markdown);
  let at = -1;
  page.doc.descendants((node, pos) => {
    if (at >= 0 || !node.isText) return at < 0;
    const found = node.text!.indexOf(was);
    if (found >= 0) at = pos + found;
    return false;
  });
  assert.ok(at >= 0, `“${was}” is in the text`);
  const state = EditorState.create({ doc: page.doc });
  return page.written(state.apply(state.tr.insertText(words, at, at + was.length)).doc);
}

test('a character is marked only where it would otherwise be read as something else', () => {
  const cases: [string, string][] = [
    ['About ~5 crates, ~6 at most.', 'About ~5 crates, ~6 at most.'],
    ['Not ~~struck~~ here.', 'Not \\~\\~struck\\~\\~ here.'],
    ['a ~ b', 'a ~ b'],
    ['2 * 3 = 6', '2 * 3 = 6'],
    ['a*b*c', 'a\\*b\\*c'],
    ['snake_case_name', 'snake_case_name'],
    ['_said_', '\\_said\\_'],
    ['a _ b', 'a _ b'],
    ['one | two | three', 'one | two | three'],
    ['C:\\path\\to', 'C:\\path\\to'],
    ['a \\* b', 'a \\\\\\* b'],
    ['ends in \\', 'ends in \\\\'],
    ['[x] done', '\\[x\\] done'],
    ['a [ alone', 'a [ alone'],
    ['a ] alone', 'a ] alone'],
    ['`code`', '\\`code\\`'],
    ['Tom &amp; Jerry', 'Tom \\&amp; Jerry'],
    ['Tom & Jerry', 'Tom & Jerry'],
    ['see <https://example.org>', 'see \\<https://example.org>'],
    ['1 < 2 > 0', '1 < 2 > 0'],
    ['c++ and d++ too', 'c++ and d++ too'],
    ['++under++', '\\++under\\++'],
    ['100% of 3/4', '100% of 3/4'],
  ];
  for (const [text, written] of cases) assert.equal(escaped(text), written, text);
  const starts: [string, string][] = [
    ['- not a list', '\\- not a list'],
    ['-5 degrees', '-5 degrees'],
    ['+ not a list', '\\+ not a list'],
    ['# not a heading', '\\# not a heading'],
    ['#tag', '#tag'],
    ['> not a quotation', '\\> not a quotation'],
    ['1. not a list', '1\\. not a list'],
    ['1) not a list', '1\\) not a list'],
    ['2026. A year.', '2026\\. A year.'],
    ['3.5 kilos', '3.5 kilos'],
    ['---', '\\---'],
    ['* * *', '\\* * \\*'],
  ];
  for (const [text, written] of starts) assert.equal(escaped(text, true), written, text);
});

test('what is marked reads back as the text it was, and what is not marked too', () => {
  for (const words of ['About ~5 crates.', 'Not ~~struck~~.', 'a*b*c', '_said_', '[x] done', 'C:\\path', 'Tom &amp; Jerry', '- dash', '1. one', '---', 'c++ and ++this++']) {
    const doc = parsed('x\n');
    const paragraph = doc.type.schema.node('paragraph', null, [doc.type.schema.text(words)]);
    const back = parsed(written(doc.type.schema.node('doc', null, [paragraph])));
    assert.equal(back.textContent, words, words);
    assert.equal(back.firstChild!.childCount, 1, `${words}: one text, nothing marked`);
  }
});

test('every page of the documentation goes through the editor byte for byte, opened and left', () => {
  const pages = [...readdirSync(docs).filter((name) => name.endsWith('.md')).map((name) => join(docs, name)), ...readdirSync(join(docs, 'working')).filter((name) => name.endsWith('.md')).map((name) => join(docs, 'working', name))];
  assert.ok(pages.length > 20, 'the pages are there');
  for (const page of pages) {
    const text = readFileSync(page, 'utf8');
    assert.equal(opened(text), text, page);
  }
});

test('one word typed changes that word alone, and nothing of the lines nobody touched', () => {
  const page = [
    '# The ledger',
    '',
    'About ~5 crates a day,  weighed * twice, in C:\\sheds.',
    '',
    '* a list begun with stars',
    '* its second line',
    '',
    '| shed | crates |',
    '|---|---|',
    '| north | ~40 |',
    '',
    'Words to change here.',
    '',
  ].join('\n');
  const after = typed(page, 'change', 'alter');
  assert.equal(after, page.replace('Words to change here.', 'Words to alter here.'));
  // A block with a `~` written again keeps it as it was typed.
  const struck = typed('Crates ~5 a day, and more.\n', 'more', 'fewer');
  assert.equal(struck, 'Crates ~5 a day, and fewer.\n');
});

test('a page keeps the empty lines a writer left, through a save of a change elsewhere, and drops those at its end', () => {
  const text = 'Plan.\n\n&nbsp;\n\n&nbsp;\n\nAfter.\n';
  assert.equal(opened(text), text);
  assert.equal(typed(text, 'After', 'Later'), 'Plan.\n\n&nbsp;\n\n&nbsp;\n\nLater.\n');
  // Two empty lines put in between its paragraphs, and two at its end.
  const page = keptDoc('Plan.\n\nAfter.\n');
  const [plan, after] = [page.doc.child(0), page.doc.child(1)];
  const empty = () => plan.type.create();
  const doc = page.doc.type.create(null, [plan, empty(), empty(), after, empty(), empty()]);
  assert.equal(page.written(doc), 'Plan.\n\n&nbsp;\n\n&nbsp;\n\nAfter.\n');
});
