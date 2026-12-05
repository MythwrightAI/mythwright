import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { FIXED, isPartRow, partsOf, partWord } from './projectparts.ts';
import type { Part, PartTable } from './projectparts.ts';

const table = JSON.parse(readFileSync(new URL('./partcases.json', import.meta.url), 'utf8')) as {
  parts: [PartTable[], Part[]][];
  fixed: string[];
  words: [string, string | null][];
};

test("a project's parts are its listed tables and every fixed kind, as the daemon has them", () => {
  assert.deepEqual([...FIXED], table.fixed);
  for (const [tables, meant] of table.parts) {
    const all = [...meant, ...FIXED.map((kind): Part => [kind, kind])].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0));
    assert.deepEqual(partsOf(tables), all, JSON.stringify(tables));
  }
});

test("a part's row is called by its kind's word, and is told from a page by its home", () => {
  for (const [kind, word] of table.words) assert.equal(partWord(kind), word, kind);
  assert.equal(isPartRow({ home: 'board' }), true);
  assert.equal(isPartRow({ home: '' }), false);
  assert.equal(isPartRow({}), false);
});
