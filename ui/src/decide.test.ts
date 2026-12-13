import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { blockOf, drawnOf, slug } from './decide.ts';
import { decidesIn, drawnText, readPlaced, tabsDrawnText } from './decideplaced.ts';
import { parsed } from './write/markdown.ts';

interface Case {
  says: string;
  body: string;
  blocks: { id: string; question: string; choices: string[]; asks: string[]; who: string; many?: boolean; wrong?: boolean }[];
}

const CASES = JSON.parse(readFileSync(new URL('./decidecases.json', import.meta.url), 'utf8')) as { decides: Case[] };

test('every decide block is read from the page as the daemon reads it from its words', () => {
  for (const one of CASES.decides) {
    const read = decidesIn(parsed(one.body)).map(({ block }) => {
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
  const doc = parsed('Ship it?\n\n```decide\nYes | No\n```\n\n````tabs\n## Vote\nShip it?\n\n```decide\nYes | No\n```\n## Other\n```text\n```decide\n```\n````\n');
  let pos = -1;
  doc.forEach((child, at) => {
    if (child.attrs.params === 'tabs') pos = at;
  });
  const text = tabsDrawnText(doc, pos, doc.nodeAt(pos)!.textContent);
  const lines = text.split('\n');
  const drawn = drawnOf(lines.find((line) => line.startsWith('{"decide":')) ?? '');
  assert.deepEqual([drawn.placed, drawn.block.id, drawn.block.question], [true, 'ship-it-2', 'Ship it?']);
  assert.deepEqual(lines.slice(0, 4), ['## Vote', 'Ship it?', '', '```decide'], 'the rest of the tabs as written');
  assert.ok(text.endsWith('## Other\n```text\n```decide\n```'), 'a block of code that only says decide is left as it is');
  assert.equal(decidesIn(doc).length, 2);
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
