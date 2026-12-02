import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cellStart } from './tables.ts';

const TABLE = ['| Step | Time |', '|:-----|-----:|', '| Read [a](x) | 10 ns |', '| A \\| pipe | 2 |'].join('\n');

test("a press on a cell of a table drawn puts the caret where that cell's words begin in its text", () => {
  assert.equal(TABLE.slice(cellStart(TABLE, 0, 0)).startsWith('Step |'), true);
  assert.equal(TABLE.slice(cellStart(TABLE, 0, 1)).startsWith('Time |'), true);
  assert.equal(TABLE.slice(cellStart(TABLE, 2, 0)).startsWith('Read [a](x)'), true);
  assert.equal(TABLE.slice(cellStart(TABLE, 2, 1)).startsWith('10 ns'), true);
  assert.equal(TABLE.slice(cellStart(TABLE, 3, 1)).startsWith('2 |'), true, 'a pipe of a cell is no edge of it');
});

test('a cell or a line that is not there puts it at the end of what is', () => {
  const line = TABLE.split('\n')[2]!;
  const before = TABLE.indexOf(line);
  assert.equal(cellStart(TABLE, 2, 9), before + line.length);
  assert.equal(cellStart(TABLE, 7, 0), TABLE.length);
  assert.equal(cellStart('a | b\n|-|-|', 0, 1), 4, 'a line without its outer pipes');
});
