import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { LAYOUTS } from './table.ts';
import { bareOf, formBlock, fullOf, tabledBlock, tabledOf, TABLED_LAYOUTS } from './tabled.ts';

const CASES = JSON.parse(readFileSync(new URL('./tabledcases.json', import.meta.url), 'utf8'));

test('a table block is read as the daemon reads it', () => {
  assert.deepEqual([...TABLED_LAYOUTS], CASES.layouts);
  for (const one of CASES.read) {
    const read = tabledOf(one.inside);
    if (one.error) assert.equal('wrong' in read ? read.wrong : null, one.error, one.says);
    else assert.deepEqual(read, one.block, one.says);
  }
  for (const one of CASES.full) assert.equal(fullOf(one.body, (page) => one.sub.includes(page)) !== null, one.full, one.says);
  for (const one of CASES.bare) {
    const fields = one.fields.map(([name, kind, own]: [string, string, boolean]) => ({ name, kind, own }));
    const drawn = bareOf(one.layout, fields);
    assert.deepEqual([drawn.kind, drawn.by, drawn.note], one.drawn, one.says);
  }
});

test('the kinds a block names are the kinds of view a table has, and what the insert writes reads', () => {
  assert.deepEqual([...TABLED_LAYOUTS].sort(), LAYOUTS.map((one) => one.kind).sort());
  const written = tabledBlock('@-topics-7');
  const read = tabledOf(written.split('\n').slice(1, -1).join('\n'));
  assert.deepEqual(read, { page: '@-topics-7', layout: 'table', view: null, full: false, form: null, project: null });
  for (const project of [undefined, 'yard']) {
    const form = formBlock('form_01jz8k3m9qx4t7wb', project);
    assert.deepEqual(tabledOf(form.split('\n').slice(1, -1).join('\n')), { page: null, layout: 'form', view: null, full: false, form: 'form_01jz8k3m9qx4t7wb', project: project ?? null });
  }
});
