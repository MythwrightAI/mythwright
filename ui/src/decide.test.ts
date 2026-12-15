import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { blockOf, drawnOf, found, gridOf, keyOf, movedTo, sectionsOf, slug } from './decide.ts';
import { decidesIn, drawnText, readPlaced, tabsDrawnText } from './decideplaced.ts';
import { parsed } from './write/markdown.ts';

interface Case {
  says: string;
  body: string;
  most?: number;
  blocks: { id: string; question: string; choices: string[]; asks: string[]; who: string; many?: boolean; wrong?: boolean; groups?: { name: string; choices: string[] }[] }[];
}

const CASES = JSON.parse(readFileSync(new URL('./decidecases.json', import.meta.url), 'utf8')) as { decides: Case[] };

test('every decide block is read from the page as the daemon reads it from its words', () => {
  for (const one of CASES.decides) {
    const read = decidesIn(parsed(one.body), one.most).map(({ block }) => {
      const { wrong, ...rest } = block;
      return wrong ? { ...rest, wrong: true } : rest;
    });
    assert.deepEqual(read, one.blocks, one.says);
  }
});

test('a block is known by its name, else by its question written small', () => {
  assert.equal(blockOf('name: restart\nYes | No', 'Whatever?').id, 'restart');
  assert.equal(blockOf('name: two words\nYes | No', 'Go now?').id, 'go-now');
  assert.equal(slug(''), 'decide');
  assert.equal(slug('Ünïcode words, kept: 2?'), 'ünïcode-words-kept-2');
});

test('a block drawn by the editor carries its question and id, and words alone are read with none', () => {
  const doc = parsed('Ship it?\n\n```decide\nYes | No\n```\n');
  const pos = decidesIn(doc)[0]!.pos;
  const drawn = drawnOf(drawnText(doc, pos, 'Yes | No'));
  assert.equal(drawn.placed, true);
  assert.equal(drawn.block.id, 'ship-it');
  const alone = drawnOf('Yes | No');
  assert.deepEqual([alone.placed, alone.block.id, alone.block.choices], [false, 'decide', ['Yes', 'No']]);
});

test('a question in a tab is drawn in the editor read in its page: its question in its tab and its id among the page’s', () => {
  // The tabs block is typed in place (card 1486): what it holds is drawn from its lines, as the page read draws it.
  const inner = ['## Vote', 'Ship it?', '', '```decide', 'Yes | No', '```', '## Other', '```text', '```decide', '```'].join('\n');
  const doc = parsed(`Ship it?\n\n\`\`\`decide\nYes | No\n\`\`\`\n\n\`\`\`\`tabs\n${inner}\n\`\`\`\`\n`);
  let pos = -1;
  doc.forEach((child, at) => {
    if (child.attrs.params === 'tabs') pos = at;
  });
  assert.equal(doc.nodeAt(pos)!.type.name, 'layout_block');
  const text = tabsDrawnText(doc, pos, inner);
  const lines = text.split('\n');
  const drawn = drawnOf(lines.find((line) => line.startsWith('{"decide":')) ?? '');
  assert.deepEqual([drawn.placed, drawn.block.id, drawn.block.question], [true, 'ship-it-2', 'Ship it?']);
  assert.deepEqual(lines.slice(0, 4), ['## Vote', 'Ship it?', '', '```decide'], 'the rest of the tabs as written');
  assert.ok(text.endsWith('## Other\n```text\n```decide\n```'), 'a block of code that only says decide is left as it is');
  const found = decidesIn(doc);
  assert.equal(found.length, 2);
  // Typed in its tab, the editor draws it from where it stands.
  const inTab = drawnOf(drawnText(doc, found[1]!.at!, 'Yes | No'));
  assert.deepEqual([inTab.block.id, inTab.block.question], ['ship-it-2', 'Ship it?']);
});

test('a page read has each question block read in it, its id and question as the editor reads them (card 1290)', () => {
  const body = ['1. Ship it?', '', '```decide', 'Yes | No', '```', '', 'Ship it?', '', '```decide', 'Yes | No', '```', ''].join('\n');
  const read = readPlaced(body).split('\n').filter((line) => line.startsWith('{'));
  assert.deepEqual(
    read.map((line) => [drawnOf(line).placed, drawnOf(line).block.id, drawnOf(line).block.question]),
    [
      [true, 'ship-it', 'Ship it?'],
      [true, 'ship-it-2', 'Ship it?'],
    ],
  );
  // One that cannot be matched to its block (in a quotation) leaves the words as written.
  const quoted = ['Ship it?', '', '> ```decide', '> Yes | No', '> ```', ''].join('\n');
  assert.equal(readPlaced(quoted), quoted);
  assert.equal(readPlaced('No questions here.'), 'No questions here.');
});

test('more than four choices are a grid of two columns up to eight and three past, the first ten keyed (card 1377)', () => {
  assert.deepEqual([2, 4, 5, 8, 9, 16].map(gridOf), [null, null, 2, 2, 3, 3]);
  assert.deepEqual([0, 8, 9, 10, 15].map(keyOf), ['1', '9', '0', null, null]);
  // Twelve in three columns: four rows of three.
  assert.equal(movedTo('ArrowRight', 0, 12, 3), 1);
  assert.equal(movedTo('ArrowDown', 1, 12, 3), 4);
  assert.equal(movedTo('ArrowUp', 1, 12, 3), 1, 'nothing above the first row');
  assert.equal(movedTo('ArrowDown', 10, 12, 3), 10, 'nothing below the last row');
  assert.equal(movedTo('ArrowLeft', 0, 12, 3), 0);
  assert.equal(movedTo('ArrowRight', 11, 12, 3), 11);
  assert.deepEqual([movedTo('Home', 7, 12, 3), movedTo('End', 2, 12, 3)], [0, 11]);
  assert.equal(movedTo('Enter', 2, 12, 3), null);
});

test('a block offers as many choices as the factory says, a hundred where nobody says, and sixteen past sixteen', () => {
  const many = (count: number) => Array.from({ length: count }, (_, nth) => `Choice ${nth + 1}`).join('\n');
  assert.equal(blockOf(many(100), 'Which?').wrong, null);
  assert.match(blockOf(many(101), 'Which?').wrong ?? '', /offers 2 to 100 choices.*`decide\.most`/);
  assert.equal(blockOf(many(101), 'Which?', 150).wrong, null);
  assert.match(blockOf(many(17), 'Which?', 16).wrong ?? '', /offers 2 to 16 choices/);
});

test('a block’s choices are drawn in sections, those under no heading first, and found by their words or their group’s', () => {
  const block = blockOf('Any\ngroup: Warm\nRed | Orange\ngroup: Cool\nBlue', 'Which colour?');
  assert.deepEqual(sectionsOf(block), [
    { name: null, choices: ['Any'] },
    { name: 'Warm', choices: ['Red', 'Orange'] },
    { name: 'Cool', choices: ['Blue'] },
  ]);
  assert.deepEqual(sectionsOf(blockOf('Yes | No', 'Go?')), [{ name: null, choices: ['Yes', 'No'] }]);
  assert.ok(found('Orange', 'Warm', 'warm or'));
  assert.ok(found('Orange', 'Warm', '  '));
  assert.ok(!found('Blue', 'Cool', 'warm'));
});
