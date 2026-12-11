import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { EditorState, TextSelection } from 'prosemirror-state';
import { BLOCK_ID, namedOf, newBlockId, withBlockId } from './blockids.ts';
import { blockOf, idsOf, laidBlocks } from './laidblocks.ts';
import type { LaidBlock } from './laidblocks.ts';
import { layoutOf, layoutText } from './layouts.ts';
import { confirmed, live, received, sendable } from './write/collab.ts';
import { editorBlockAt, editorBlocks, namedAt } from './write/blockmarked.ts';
import { kept } from './write/kept.ts';
import { schema } from './write/markdown.ts';

const CASES = JSON.parse(readFileSync(new URL('./blockidcases.json', import.meta.url), 'utf8')) as { pages: { says: string; body: string; blocks: LaidBlock[] }[] };

const PAGE = '# A shop\n\n```section\nid: hero\nbackground: color.surface-raised\n# Who we are\nA few words.\n```\n\n````columns\n## Fast\n---\n## Cheap\n```button\nid: start\ntext: Start\nto: /pricing\n```\n````\n\n```section\nid: foot\nThe end.\n```\n';

test('every layout block of a page is listed with its id, kind and first words, as the daemon lists them', () => {
  for (const one of CASES.pages) assert.deepEqual(laidBlocks(one.body), one.blocks, one.says);
});

test('a block keeps its id as words inside it change, as it is moved, and as another is put before it', () => {
  const hero = (page: string) => blockOf(page, 'hero');
  assert.equal(hero(PAGE)?.words, 'Who we are');
  const reworded = PAGE.replace('# Who we are\nA few words.', '# What we sell\nFrogs, mostly.');
  assert.deepEqual([hero(reworded)?.kind, hero(reworded)?.words], ['section', 'What we sell']);
  const [, heroText] = /(```section\nid: hero[\s\S]*?```\n)/.exec(PAGE)!;
  const moved = PAGE.replace(heroText!, '') + '\n' + heroText;
  assert.deepEqual(idsOf(moved), ['start', 'foot', 'hero']);
  assert.equal(hero(moved)?.words, 'Who we are');
  const before = PAGE.replace('# A shop\n', '# A shop\n\n```section\nA new band.\n```\n\n```button\ntext: Buy\nto: /buy\n```\n');
  assert.deepEqual(
    laidBlocks(before).map((block) => block.id),
    [null, null, 'hero', null, 'start', 'foot'],
  );
  assert.equal(hero(before)?.words, 'Who we are');
});

test('two blocks of one kind are told apart by their ids, the first to say one keeping it', () => {
  const page = '```section\nid: a\nOne.\n```\n\n```section\nid: b\nTwo.\n```\n\n```section\nid: a\nA copy.\n```\n';
  assert.deepEqual([blockOf(page, 'a')?.words, blockOf(page, 'b')?.words], ['One.', 'Two.']);
  assert.equal(laidBlocks(page)[2]!.again, true);
});

test('an id is no prop of a component, no words of a column and no key a button refuses, and is written back first', () => {
  const component = layoutOf('component', 'id: price\nname: card\ntitle: Pro');
  assert.ok('layout' in component && component.layout.is === 'component');
  assert.deepEqual([component.layout.id, component.layout.props], ['price', [['title', 'Pro']]]);
  assert.equal(layoutText(component.layout), 'id: price\nname: card\ntitle: Pro');
  const columns = layoutOf('columns', 'id: plans\n## Fast\n---\n## Cheap');
  assert.ok('layout' in columns && columns.layout.is === 'columns');
  assert.deepEqual(columns.layout.columns, ['## Fast', '## Cheap']);
  const button = layoutOf('button', 'text: Go\nid: go\nto: /');
  assert.ok('layout' in button && button.layout.id === 'go');
  assert.deepEqual(layoutOf('section', 'id: two words\nWords.'), { wrong: 'two words is no id: an id is letters, digits, - and _, 40 at most, as id: hero.' });
  assert.equal('id' in (layoutOf('section', 'Words.') as { layout: object }).layout, false, 'a block that says none has none');
});

test('a block is given an id as its first line, or its id line changed, and a new id is one no block has', () => {
  assert.equal(withBlockId('## Fast\n---\n## Cheap', 'k2f9qa'), 'id: k2f9qa\n## Fast\n---\n## Cheap');
  assert.equal(withBlockId('background: color.accent\nid: old\nWords.', 'new'), 'background: color.accent\nid: new\nWords.');
  assert.deepEqual(namedOf(withBlockId('text: Go\nto: /', 'go')), { id: 'go', rest: 'text: Go\nto: /' });
  let n = 0;
  const steps = [0, 0, 0, 0, 0, 0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5];
  const id = newBlockId(['aaaaaa'], () => steps[n++ % steps.length]!);
  assert.notEqual(id, 'aaaaaa');
  assert.match(id, BLOCK_ID);
  assert.match(newBlockId([]), /^[a-z][a-z2-9]{5}$/);
});

const box = kept(PAGE);
/** Where the block of code holding `words` begins in `doc`. */
const codeAt = (doc: typeof box.doc, words: string) => {
  let at = -1;
  doc.descendants((node, pos) => {
    if (at < 0 && node.type.name === 'code_block' && node.textContent.includes(words)) at = pos;
    return at < 0;
  });
  return at;
};

test("the editor's blocks are the page's, each with where its block of code begins, and an id finds its block", () => {
  const blocks = editorBlocks(box.doc);
  assert.deepEqual(
    blocks.map(({ pos: _pos, ...block }) => block),
    laidBlocks(PAGE),
  );
  assert.equal(editorBlockAt(box.doc, 'start'), codeAt(box.doc, '## Fast'), 'a block inside another is found in the block it is in');
  assert.equal(editorBlockAt(box.doc, 'hero'), codeAt(box.doc, 'Who we are'));
});

test('Edit as text and back, and a block put in above, leave an id finding the same block', () => {
  let state = EditorState.create({ doc: box.doc });
  const hero = editorBlockAt(state.doc, 'hero')!;
  // Edit as text puts the caret in the block's text, and Done chooses it whole again: neither changes the document.
  state = state.apply(state.tr.setSelection(TextSelection.create(state.doc, hero + 1)));
  assert.equal(editorBlockAt(state.doc, 'hero'), hero);
  // A paragraph put in at the very top moves every block down; the id goes with it.
  const para = schema.nodes.paragraph.create(null, schema.text('Put in above.'));
  state = state.apply(state.tr.insert(0, para));
  assert.equal(editorBlockAt(state.doc, 'hero'), hero + para.nodeSize);
  assert.match(state.doc.nodeAt(editorBlockAt(state.doc, 'hero')!)!.textContent, /Who we are/);
  // And its words changed inside, the block is the same.
  const at = editorBlockAt(state.doc, 'hero')!;
  state = state.apply(state.tr.insertText('Still ', at + 1 + state.doc.nodeAt(at)!.textContent.indexOf('A few')));
  assert.equal(editorBlocks(state.doc).find((block) => block.id === 'hero')?.words, 'Who we are');
});

test('a block is named by one line put first, written back byte for byte, its text otherwise as it was', () => {
  const state = EditorState.create({ doc: box.doc });
  const foot = codeAt(state.doc, '## Fast');
  const named = namedAt(state, foot, () => 0.3)!;
  assert.ok(named.tr);
  const after = state.apply(named.tr);
  assert.equal(box.written(after.doc), PAGE.replace('````columns\n', `\`\`\`\`columns\nid: ${named.id}\n`));
  assert.equal(editorBlockAt(after.doc, named.id), foot);
  assert.deepEqual(namedAt(after, foot), { id: named.id, tr: null }, 'one that has an id keeps it');
  assert.equal(namedAt(state, codeAt(state.doc, 'Who we are'))?.id, 'hero');
});

test('an id written by one person while another types in the block lands in the same block for both', () => {
  // Ada names the columns (the panel's id line); Grace, at the same version, types in its second column.
  const opened = () => EditorState.create({ doc: box.doc, plugins: [live(0)] });
  let ada = opened();
  let grace = opened();
  const columns = codeAt(ada.doc, '## Fast');
  const named = namedAt(ada, columns, () => 0.6)!;
  ada = ada.apply(named.tr!);
  const cheap = columns + 1 + grace.doc.nodeAt(columns)!.textContent.indexOf('## Cheap') + '## Cheap'.length;
  grace = grace.apply(grace.tr.insertText(' and good', cheap));
  // The room takes Ada's first: Grace's step is put after it, and Ada, hers taken, receives Grace's as the room has it.
  grace = grace.apply(received(grace, schema, named.tr!.steps.map((step) => step.toJSON())));
  ada = ada.apply(confirmed(ada, 1));
  ada = ada.apply(received(ada, schema, sendable(grace)!.steps));
  for (const [who, state] of [['Ada', ada], ['Grace', grace]] as const) {
    const text = box.written(state.doc);
    assert.match(text, new RegExp(`\`\`\`\`columns\\nid: ${named.id}\\n## Fast\\n---\\n## Cheap and good\\n`), who);
    assert.equal(editorBlockAt(state.doc, named.id), columns, who);
  }
});
