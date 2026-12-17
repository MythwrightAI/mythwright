import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import type { Node } from 'prosemirror-model';
import { EditorState } from 'prosemirror-state';
import { keptDoc } from './kept.ts';
import { parsed, schema, written } from './markdown.ts';

const here = import.meta.dirname;
const docs = join(here, '../../../docs');

/** The bodies of the shared cases of blocks' ids (`blockidcases.json`). */
const cases = (JSON.parse(readFileSync(join(here, '../blockidcases.json'), 'utf8')) as { pages: { says: string; body: string }[] }).pages;

/** The examples of layout blocks the guides show, each fenced by five marks (`docs/pages.md`, `docs/working/design.md`). */
function examples(): string[] {
  const found: string[] = [];
  for (const page of [join(docs, 'pages.md'), join(docs, 'working', 'design.md')]) {
    const text = readFileSync(page, 'utf8');
    for (const one of text.matchAll(/^`````[a-z]*\n([\s\S]*?)\n`````$/gm)) found.push(`${one[1]}\n`);
  }
  return found;
}

/** The spec's example (1246), and a block of four marks holding no block of code (the fence the last piece rewrote). */
const SPEC = '```section\nbackground: color.surface-raised\nspacing: space.8\nalign: centre\n# Tuesday, 9 December\nThree things today.\n```\n\n````columns\ncolumns: 2\nat.phone.columns: 1\n## Doing\n- [ ] Ship the councils design\n---\n## Noted\nThe owner asked for a page builder.\n````\n';
const WIDE = '````columns\nid: plans\n## Fast\nWords.\n---\n## Cheap\nMore words.\n````\n';

/** Every text the tests go through. */
const all = (): string[] => [...cases.map((one) => one.body), ...examples(), SPEC, WIDE];

/** The text opened in the editor and written back with nothing changed. */
function opened(markdown: string): string {
  const page = keptDoc(markdown);
  return page.written(page.doc);
}

/** Where `words` first stand in the text of the document. */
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

/** The text with `words` typed in place of `was`, where it first is, written back. */
function typed(markdown: string, was: string, words: string): string {
  const page = keptDoc(markdown);
  const from = at(page.doc, was);
  const state = EditorState.create({ doc: page.doc });
  return page.written(state.apply(state.tr.insertText(words, from, from + was.length)).doc);
}

/** How many typed layout blocks a document holds, at any depth. */
function laidIn(doc: Node): number {
  let count = 0;
  doc.descendants((node) => {
    if (node.type === schema.nodes.layout_block) count++;
    return true;
  });
  return count;
}

test('every layout block of the shared cases and the guides goes in and out of the editor byte for byte', () => {
  const texts = all();
  assert.ok(texts.length >= cases.length + 3, 'the guides have their examples');
  for (const text of texts) assert.equal(opened(text), text, text);
});

test('a section, columns and cards are typed in place, and a block that cannot be read stays a block of code', () => {
  const doc = keptDoc(cases[4]!.body).doc;
  // The columns and the cards: their words are blocks of the editor, the button in a column a block of code there.
  assert.equal(laidIn(doc), 2);
  const columns = doc.child(1);
  assert.equal(columns.type, schema.nodes.layout_block);
  assert.equal(columns.attrs.keys, 'id: plans');
  assert.equal(columns.attrs.fence, '````');
  assert.equal(columns.childCount, 2);
  assert.equal(columns.child(0).child(0).type, schema.nodes.heading);
  assert.equal(columns.child(1).child(1).type, schema.nodes.code_block);
  // Its key lines are not among its words.
  assert.ok(!columns.textContent.includes('id: plans'));
  // An id written where the editor would show it as words, and an id twice: drawn as before.
  assert.equal(laidIn(keptDoc(cases[7]!.body).doc), 0);
  assert.equal(laidIn(keptDoc('```columns\nOnly one.\n```\n').doc), 0);
  // A tabs block is typed in place too (card 1486), its tabs its parts, the section in a tab typed in place in it.
  const tabs = keptDoc(cases[8]!.body).doc.child(0);
  assert.equal(tabs.type, schema.nodes.layout_block);
  assert.deepEqual([tabs.child(0).attrs.tab, tabs.child(1).attrs.tab], ['## Notes', '## News']);
  assert.equal(tabs.child(0).child(0).type, schema.nodes.layout_block);
});

test('a word typed in a column changes only that column’s line', () => {
  const after = typed(WIDE, 'More', 'Fewer');
  assert.equal(after, WIDE.replace('More words.', 'Fewer words.'));
  // The other column, the line between them, the id and the four marks are as they were.
  assert.equal(typed(cases[4]!.body, 'Fast', 'Quick'), cases[4]!.body.replace('## Fast', '## Quick'));
  assert.equal(typed(SPEC, 'Noted', 'Heard'), SPEC.replace('## Noted', '## Heard'));
  assert.equal(typed(SPEC, 'Three things', 'Four things'), SPEC.replace('Three things', 'Four things'));
});

test('a word typed in a section keeps its keys, its fence and the blocks round it as written', () => {
  const page = 'Before   it.\n\n```section\nbackground: color.accent\nid: band-2\n\n# Who   we are\n\nA few *words*  here.\n```\n\n* after\n';
  assert.equal(opened(page), page);
  assert.equal(typed(page, 'few', 'handful of'), page.replace('A few *words*  here.', 'A handful of *words*  here.'));
});

test('a block nested in a column is kept as written while a word of the column changes', () => {
  const page = '````columns\n## Fast\nOne.\n---\n```button\ntext: Start\nto: /pricing\n```\nThen words.\n````\n';
  assert.equal(typed(page, 'Then', 'After'), page.replace('Then words.', 'After words.'));
});

test('the editor keeps a fence of four marks as it writes a block of code again', () => {
  // The panel writes an id into a block that says none: only that line is new.
  const page = '````component\nname: card\ntitle: Pro\n````\n';
  const doc = keptDoc(page).doc;
  const block = doc.child(0);
  const state = EditorState.create({ doc });
  const changed = state.apply(state.tr.insertText('id: k3f9qa\n', 1)).doc;
  assert.equal(block.attrs.fence, '````');
  assert.equal(keptDoc(page).written(changed), '````component\nid: k3f9qa\nname: card\ntitle: Pro\n````\n');
});

test('the keys changed by the panel change only their own lines of a typed block', () => {
  const page = keptDoc(WIDE);
  const state = EditorState.create({ doc: page.doc });
  const tr = state.tr.setNodeMarkup(0, null, { ...page.doc.child(0).attrs, keys: 'id: plans\ncolumns: 2' });
  assert.equal(page.written(state.apply(tr).doc), WIDE.replace('id: plans\n', 'id: plans\ncolumns: 2\n'));
});

test('a block of code typed into a column of three marks fences the columns longer, and a rule there is no line between columns', () => {
  const page = '```columns\nOne.\n---\nTwo.\n```\n';
  const doc = keptDoc(page).doc;
  const state = EditorState.create({ doc });
  const end = at(doc, 'Two.') + 4;
  const code = schema.nodes.code_block.create({ params: 'text' }, schema.text('kept'));
  const rule = schema.nodes.horizontal_rule.create();
  const after = keptDoc(page).written(state.apply(state.tr.insert(end + 1, [rule, code])).doc);
  assert.equal(after, '````columns\nOne.\n---\nTwo.\n\n***\n```text\nkept\n```\n````\n');
  // And what was written reads back to the same blocks: one column's words, the other's, a rule and the block of code.
  const back = parsed(after).child(0);
  assert.equal(back.type, schema.nodes.layout_block);
  assert.deepEqual(back.child(1).content.content.map((one) => one.type.name), ['paragraph', 'horizontal_rule', 'code_block']);
});

test('a typed block written whole reads back to the same blocks', () => {
  // The guides' examples end in a block left open, which a whole write closes: those are kept only as they were written.
  for (const text of [...cases.map((one) => one.body), SPEC, WIDE].filter((one) => laidIn(parsed(one)) > 0)) {
    const doc = parsed(text);
    assert.ok(parsed(written(doc)).eq(doc), text);
  }
});

test('two blocks of a column changed at once keep the line between them as it was written', () => {
  const page = keptDoc(WIDE);
  let state = EditorState.create({ doc: page.doc });
  for (const [was, words] of [['Fast', 'Quick'], ['Words.', 'Few words.']] as const) {
    const from = at(state.doc, was);
    state = state.apply(state.tr.insertText(words, from, from + was.length));
  }
  assert.equal(page.written(state.doc), WIDE.replace('## Fast\nWords.', '## Quick\nFew words.'));
});

test('a block the `/` menu offers from the library that ships is written as it is offered', async () => {
  const { SHIPPED_OFFERED } = await import('../layoutoffered.ts');
  const typed = SHIPPED_OFFERED.filter((one) => laidIn(parsed(one.text)) > 0);
  assert.ok(typed.length >= 3, 'two and three columns, a section and cards are offered');
  for (const one of typed) assert.equal(written(parsed(one.text)), one.text.endsWith('\n') ? one.text : `${one.text}\n`, one.title);
});
