import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isShelved, libraryPageOf, tabOfPage } from './shelf.ts';

test('a library page opens as what it is: a document as its file, the library and its folders as the library', () => {
  const doc = { id: 'shop-docs:guides:install', title: 'Installing it', kind: 'document' as const, project: 'shop', library: 'docs', file: 'docs/guides/install.md' };
  assert.deepEqual(tabOfPage(doc), { kind: 'file', project: 'shop', path: 'docs/guides/install.md' });
  assert.deepEqual(tabOfPage({ ...doc, id: 'shop-docs:guides', kind: 'folder', file: 'docs/guides' }), { kind: 'library', project: 'shop', name: 'docs' });
  assert.deepEqual(tabOfPage({ ...doc, id: 'shop-docs', kind: 'library', file: 'docs' }), { kind: 'library', project: 'shop', name: 'docs' });
  const page = { id: '@-topics-3', title: 'The rule', project: null };
  assert.deepEqual(tabOfPage(page), { kind: 'topic', id: '@-topics-3', title: 'The rule' });
  assert.equal(isShelved(page), false);
  assert.equal(isShelved(doc), true);
});

test('a project library is found among the pages by its project and its name', () => {
  const lines = [
    { id: '@-topics-1', project: 'shop' },
    { id: 'shop-docs', kind: 'library' as const, project: 'shop', library: 'docs' },
    { id: 'till-docs', kind: 'library' as const, project: 'till', library: 'docs' },
  ];
  assert.equal(libraryPageOf(lines, 'till', 'docs'), 'till-docs');
  assert.equal(libraryPageOf(lines, 'shop', 'notes'), null);
});

test("a library's page is never named by its title, which a page of a wiki may share", async () => {
  const { namedIn } = await import('./wikipage.ts');
  const { named } = await import('./topicpage.ts');
  const line = (id: string, title: string, kind?: 'document') => ({ id, number: 0, title, status: null, summary: null, workspace: 'w', project: null, parent: null, icon: null, position: 1, replies: 0, created: 0, updated: 0, ...(kind ? { kind } : {}) });
  const lines = [line('@-topics-1', 'Black Friday'), line('sim-docs:writeup', 'Black Friday', 'document')];
  assert.deepEqual(namedIn(lines, null, 'black friday'), { found: lines[0] });
  assert.equal(named(lines, 'Black Friday')?.id, '@-topics-1');
});
