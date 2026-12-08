import assert from 'node:assert/strict';
import { test } from 'node:test';
import { keysOf } from './outline.ts';
import { madeSaid, nodeOf, pageMade } from './newpage.ts';

test('a project with a library is given a document of it, docs where it has several', () => {
  assert.deepEqual(pageMade(['notes'], 3), { kind: 'document', library: 'notes' });
  assert.deepEqual(pageMade(['notes', 'docs'], 0), { kind: 'document', library: 'docs' });
});

test('a project with pages of its wiki and no library is given a page of its wiki, and one with neither the page that begins it', () => {
  assert.deepEqual(pageMade([], 2), { kind: 'wiki' });
  assert.deepEqual(pageMade([], 0), { kind: 'begun' });
});

test('what is made is said in one sentence, with why and where it is shown', () => {
  assert.equal(madeSaid({ kind: 'document', library: 'Docs' }, 'Shop', 'Docs', 'Plans'), "A document of Shop's Docs library, where its pages are kept as files, named by its title; shown in Plans.");
  assert.equal(madeSaid({ kind: 'wiki' }, 'Shop', '', 'Shop'), "A page of Shop's wiki, since it has no library; shown at the top of Shop.");
  assert.equal(madeSaid({ kind: 'begun' }, 'Shop', '', 'Plans'), 'Shop has no library and no wiki yet: this page begins its wiki, shown in Plans.');
});

test("a document is shown by its file, any other page as a link to it, and the documents an outline shows are among a project's lines", () => {
  assert.equal(nodeOf({ id: 'shop-docs-1', kind: 'document', file: 'docs/plan.md' }), 'entry:docs/plan.md');
  assert.equal(nodeOf({ id: 'factory-topics-9' }), 'link:page:factory-topics-9');
  const keys = keysOf({ board: true, tables: [], libraries: ['docs'], mockups: [], environments: false, pipelines: false, blueprints: false, git: false, repo: false, entries: ['entry:docs/plan.md'] });
  assert.deepEqual(keys, ['board', 'library:docs', 'entry:docs/plan.md']);
});
