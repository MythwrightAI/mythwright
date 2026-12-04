import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { addressOfTab, drawn, topOf } from './tree.ts';
import type { TreeNode } from './tree.ts';

const cases = JSON.parse(readFileSync(new URL('./treecases.json', import.meta.url), 'utf8')) as {
  drawn: { said: string; tree: { items: TreeNode[] }; implied: string[]; drawn: TreeNode[] }[];
};

test('a tree is drawn as the cases the daemon holds say', () => {
  for (const one of cases.drawn) assert.deepEqual(drawn(one.tree.items, one.implied), one.drawn, one.said);
});

test('what an operation is made against is what was drawn at the top, links left out', () => {
  const items: TreeNode[] = [{ thing: 'project:shop' }, { folder: 'w1', name: 'Making', items: [{ thing: 'project:mill' }] }, { thing: 'link:table:mill/notes' }];
  assert.deepEqual(topOf({ workspace: 'ada', nth: 1, items, gone: [] }), ['project:shop']);
});

test('a tab of a resource is said as its address, and one of nothing a tree links is none', () => {
  assert.equal(addressOfTab({ kind: 'table', project: 'shop', name: 'notes' }), 'table:shop/notes');
  assert.equal(addressOfTab({ kind: 'board', project: 'shop' }), 'table:shop/board');
  assert.equal(addressOfTab({ kind: 'channel', id: 'c-1' }), 'channel:c-1');
  assert.equal(addressOfTab({ kind: 'home' }), null);
});
