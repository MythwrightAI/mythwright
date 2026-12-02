import assert from 'node:assert/strict';
import { test } from 'node:test';
import { closedWhy, isEmpty, keptWhere, offeredFor, propsOf } from './docprops.ts';
import type { Field, Row } from './table.ts';

const field = (name: string, kind: string, of: string[] = [], hidden = false): Field => ({ name, kind, of, required: false, hidden }) as unknown as Field;
const row = (id: string, data: Record<string, unknown>): Row => ({ id, data }) as unknown as Row;

test("a document's properties are the fields of its library beyond its title, text and place, and none hidden", () => {
  const fields = [field('title', 'text'), field('body', 'text'), field('path', 'text'), field('tags', 'list'), field('public', 'flag'), field('secret', 'text', [], true)];
  assert.deepEqual(propsOf(fields).map((one) => one.name), ['tags', 'public']);
});

test('a property that says nothing is empty, and false or zero is not', () => {
  for (const value of [null, undefined, '', []]) assert.equal(isEmpty(value), true, JSON.stringify(value));
  for (const value of [false, 0, 'a', ['a']]) assert.equal(isEmpty(value), false, JSON.stringify(value));
});

test("tags offer what the library's documents hold already, each once, after what is declared", () => {
  const tags = field('tags', 'list', ['guide']);
  const rows = [row('a', { tags: ['working', 'guide'] }), row('b', { tags: ['board', 'working'] }), row('c', { tags: null })];
  assert.deepEqual(offeredFor(tags, rows), ['guide', 'board', 'working']);
  // A choice offers only what it declares.
  assert.deepEqual(offeredFor(field('stage', 'choice', ['draft', 'final']), [row('a', { stage: 'other' })]), ['draft', 'final']);
});

test('a property is read-only only where the reader may not change the document, and says why', () => {
  assert.equal(closedWhy(['*'], {}, false), null);
  assert.equal(closedWhy(['records:write'], {}, false), null);
  assert.match(closedWhy(['records:read'], {}, false) ?? '', /records:write/);
  assert.match(closedWhy(['records:write'], { takes: 'private:notes' }, false) ?? '', /private:notes/);
  assert.match(closedWhy(['*'], {}, true) ?? '', /^Save the document first/);
});

test('a property says where it is kept: the mark in the file, beside the file, or in its settings', () => {
  assert.match(keptWhere(field('public', 'flag'), { fields_kept: 'beside' }), /<!-- public -->/);
  assert.match(keptWhere(field('tags', 'list'), { fields_kept: 'beside' }), /beside the file/);
  assert.match(keptWhere(field('tags', 'list'), {}), /settings at the head/);
});
