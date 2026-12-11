import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { blockOf, decidesIn, drawnOf, drawnText, slug } from './decide.ts';
import { parsed } from './write/markdown.ts';

interface Case {
  says: string;
  body: string;
  blocks: { id: string; question: string; choices: string[]; asks: string[]; who: string; wrong?: boolean }[];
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
