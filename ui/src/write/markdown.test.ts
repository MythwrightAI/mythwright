import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parsed, schema, written } from './markdown.ts';

const again = (markdown: string) => written(parsed(markdown));

test('a link to a page goes through the editor as it was written', () => {
  const text = 'Many died of [Chytrid fungus](topic:@-topics-49), and [what Ada said](topic:@-topics-49#817039).\n';
  assert.equal(again(text), text);
});

test('footnotes go through the editor as they were written, sources one under another', () => {
  const text = 'Frogs died.[^1] Fungus did it.[^ada]\n\n[^1]: Grace, *Frogs*, Press, 1952. https://example.org/frogs (checked 2026-11-25)\n[^ada]: Ada, *Notes*, 1843.\n';
  assert.equal(again(text), text);
  const doc = parsed(text);
  assert.deepEqual(doc.content.content.map((block) => block.type.name), ['paragraph', 'footnote_def', 'footnote_def']);
  assert.equal(doc.firstChild?.child(1).type.name, 'footnote_ref');
});

test('a source with nothing but an address is still a source, not a link defined for elsewhere', () => {
  const text = 'A claim.[^1]\n\n[^1]: https://example.org/only\n';
  assert.equal(again(text), text);
});

test('what was written before footnotes were known goes through as it did', () => {
  const text = '# Title\n\nWords with **bold** and [a site](https://example.org).\n\n- one\n- two\n';
  assert.equal(again(text), text);
});

test('a table goes through the editor byte for byte, as the lines it was written as', () => {
  const text = [
    '# Practices',
    '',
    'What the studies found, by practice.[^1]',
    '',
    '| Practice | Minutes a day | Studies |',
    '|:---------|:-------------:|--------:|',
    '| [Breath](topic:@-topics-4) | 10 | 12 |',
    '| **Body scan** \\| lying | 20–45 | 7 |',
    '|  Walking  |  | `3` |',
    '',
    'After the table, words.',
    '',
    '[^1]: Ada, *Notes*, 1843.',
    '',
  ].join('\n');
  assert.equal(again(text), text);
  const doc = parsed(text);
  assert.deepEqual(
    doc.content.content.map((block) => block.type.name),
    ['heading', 'paragraph', 'pipe_table', 'paragraph', 'footnote_def'],
  );
  assert.equal(doc.child(2).textContent, text.split('\n').slice(4, 9).join('\n'));
});

test('a table written straight after words is kept whole, an empty line put between them as between any two blocks', () => {
  assert.equal(again('Straight after words:\na | b\n--|--:\n1 | 2\n'), 'Straight after words:\n\na | b\n--|--:\n1 | 2\n');
});

test('what only looks like a table is written back as it was read', () => {
  for (const text of ['A line with a | in it.\n', '| one | two |\n\nno rule under it\n', '```\n| a | b |\n|---|---|\n```\n']) assert.equal(again(text), text);
});

test('words in a colour of the palette, or on one, go through the editor as they were written, as marks', () => {
  const text = 'A <span data-color="blue">blue word</span> and <mark data-bg="amber">an amber ground</mark>, <span data-color="red">**red and bold**</span>.\n';
  assert.equal(again(text), text);
  // A colour is written outermost: one written inside bold reads the same and is written so.
  assert.equal(again('**<span data-color="red">red and bold</span>**\n'), '<span data-color="red">**red and bold**</span>\n');
  const line = parsed(text).firstChild!;
  const marksAt = (words: string) => {
    let found: string[] = [];
    line.forEach((child) => {
      if (child.text === words) found = child.marks.map((mark) => `${mark.type.name}${mark.attrs.ink ? `:${mark.attrs.ink}` : ''}`);
    });
    return found;
  };
  assert.deepEqual(marksAt('blue word'), ['color:blue']);
  assert.deepEqual(marksAt('an amber ground'), ['bg:amber']);
  assert.deepEqual(marksAt('red and bold'), ['color:red', 'strong']);
});

test('a colour that is no name of the palette, or HTML of any other kind, stays the text it was', () => {
  for (const text of [
    '<span data-color="papaya">x</span>',
    '<span data-color="red" style="color:red">x</span>',
    '<span style="color:red">x</span>',
    '<span data-color="red" onclick="alert(1)">x</span>',
    '<mark data-bg="url(x)">x</mark>',
    '<span data-color="red"></span>',
    '<span data-color="red">x',
  ]) {
    const line = parsed(`${text}\n`).firstChild!;
    let marked = false;
    line.forEach((child) => {
      if (child.marks.some((mark) => mark.type.name === 'color' || mark.type.name === 'bg')) marked = true;
    });
    assert.equal(marked, false, text);
    assert.equal(line.textContent, text, `${text} read as its own words`);
  }
});

test('struck and underlined words go through the editor as the composer writes them', () => {
  for (const text of ['Gone ~~struck~~ here.\n', 'Some ++underlined words++ here.\n', 'c++ and d++ stay as they are.\n']) assert.equal(again(text), text);
  const line = parsed('~~a~~ ++b++\n').firstChild!;
  assert.deepEqual(
    [line.child(0), line.child(2)].map((child) => child.marks.map((mark) => mark.type.name)),
    [['strike'], ['underline']],
  );
});

test('a to-do list goes through the editor as a task list of Markdown is written, each item ticked or not', () => {
  const text = '- [ ] Buy milk\n- [x] Call Ada\n  - [ ] Ask about frogs\n- plain item\n';
  assert.equal(again(text), text);
  const items = parsed(text).firstChild!;
  assert.deepEqual([0, 1, 2].map((at) => items.child(at).attrs.checked), [false, true, null]);
  assert.equal(items.child(0).textContent, 'Buy milk', 'the box is no part of the words');
  assert.equal(items.child(1).child(1).firstChild!.attrs.checked, false, 'a nested item is one too');
});

test('a ticked item is written ticked, an untouched one as it was, and [X] is read as ticked', () => {
  const doc = parsed('- [X] Done\n- [ ] Not yet\n');
  assert.equal(doc.firstChild!.child(0).attrs.checked, true);
  const ticked = doc.firstChild!.child(1).type.create({ checked: true }, doc.firstChild!.child(1).content);
  const list = doc.firstChild!.copy(doc.firstChild!.content.replaceChild(1, ticked));
  assert.equal(written(doc.copy(doc.content.replaceChild(0, list))), '- [x] Done\n- [x] Not yet\n');
});

test('an empty thing to do is its box alone, and words that only look like a box in a plain item stay words', () => {
  assert.equal(again('- [ ] One\n- [ ]\n'), '- [ ] One\n- [ ]\n');
  assert.equal(parsed('- [ ]\n').firstChild!.child(0).attrs.checked, false);
  // Not a box: no space after it, or not at the start of the item.
  assert.equal(parsed('- [ ]x\n').firstChild!.child(0).attrs.checked, null);
  assert.equal(parsed('- see [ ] here\n').firstChild!.child(0).attrs.checked, null);
  const plain = parsed('- \\[ \\] not a box\n');
  assert.equal(plain.firstChild!.child(0).attrs.checked, null);
  assert.equal(again('- \\[ \\] not a box\n'), '- \\[ \\] not a box\n');
});

test('a numbered list may hold things to do too', () => {
  const text = '1. [ ] First\n2. [x] Second\n';
  assert.equal(again(text), text);
});

// Empty lines a writer leaves between the blocks of a page (card 927).
const p = (words?: string) => schema.node('paragraph', null, words ? [schema.text(words)] : []);
const docOf = (...blocks: ReturnType<typeof p>[]) => schema.node('doc', null, blocks);
const words = (doc: ReturnType<typeof parsed>) => doc.content.content.map((block) => (block.type.name === 'paragraph' ? block.textContent : block.type.name));

test('an empty line between two paragraphs is kept as a line of &nbsp; and read back as an empty paragraph', () => {
  const one = written(docOf(p('Before.'), p(), p('After.')));
  assert.equal(one, 'Before.\n\n&nbsp;\n\nAfter.\n');
  assert.deepEqual(words(parsed(one)), ['Before.', '', 'After.']);
  assert.equal(parsed(one).child(1).content.size, 0, 'an empty paragraph, not one holding a space');
  assert.equal(again(one), one);
});

test('three empty lines are three, and one at the start is kept too', () => {
  const three = written(docOf(p('Before.'), p(), p(), p(), p('After.')));
  assert.equal(three, 'Before.\n\n&nbsp;\n\n&nbsp;\n\n&nbsp;\n\nAfter.\n');
  assert.deepEqual(words(parsed(three)), ['Before.', '', '', '', 'After.']);
  const first = written(docOf(p(), p('After.')));
  assert.equal(first, '&nbsp;\n\nAfter.\n');
  assert.deepEqual(words(parsed(first)), ['', 'After.']);
});

test('empty lines at the very end are not kept, and a page with none is written as it always was', () => {
  assert.equal(written(docOf(p('Last.'), p(), p())), 'Last.\n');
  const plain = '# Title\n\nWords.\n\n- one\n- two\n\n> said\n';
  assert.equal(again(plain), plain);
});

test('in a list item and a quote an empty paragraph is nothing, as Markdown has it, and &nbsp; there stays what it was', () => {
  const item = schema.node('list_item', null, [p('one'), p()]);
  const list = schema.node('bullet_list', { tight: true }, [item]);
  const quote = schema.node('blockquote', null, [p('said'), p()]);
  assert.equal(written(schema.node('doc', null, [list, quote])), '- one\n\n> said\n');
  assert.equal(parsed('- &nbsp;\n').firstChild!.firstChild!.firstChild!.textContent, '\u00a0');
  assert.equal(parsed('> &nbsp;\n').firstChild!.firstChild!.textContent, '\u00a0');
});

test('the words &nbsp; typed in a paragraph stay words', () => {
  const text = written(docOf(p('&nbsp;')));
  assert.equal(text, '\\&nbsp;\n');
  assert.equal(parsed(text).firstChild!.textContent, '&nbsp;');
});

test('a mention of a page outside is a node among the words, read as the daemon reads one and written back as it was', async () => {
  const { readFileSync } = await import('node:fs');
  const cases = JSON.parse(readFileSync(new URL('../bookmarkcases.json', import.meta.url), 'utf8')) as { mentions: { says: string; body: string; marks: [string, string][] }[] };
  for (const one of cases.mentions) {
    const found: [string, string][] = [];
    parsed(one.body).descendants((node) => {
      if (node.type === schema.nodes.link_mention) found.push([String(node.attrs.href), String(node.attrs.words)]);
    });
    assert.deepEqual(found, one.marks, one.says);
  }
  const text = 'Read @[Queues](https://example.com/q?w=1) and more.\n\n```embed\nhttps://example.com/f\n```\n';
  assert.equal(again(text), text);
});
