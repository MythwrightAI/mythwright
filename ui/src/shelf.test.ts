import assert from 'node:assert/strict';
import { test } from 'node:test';
import { byProject, calledInProject, isShelved, libraryPageOf, tabOfPage } from './shelf.ts';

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

test('a document is carried under another page of its own library, never under itself or where it is, and nothing else of a library is carried', async () => {
  const { documentLands } = await import('./shelf.ts');
  const of = (id: string, kind: 'library' | 'folder' | 'document', file: string, parent: string | null, library = 'docs') => ({ id, kind, project: 'shop', library, file, parent });
  const lines = [
    of('shop-docs', 'library', 'docs', null),
    of('shop-docs:guides', 'folder', 'docs/guides', 'shop-docs'),
    of('shop-docs:guides:install', 'document', 'docs/guides/install.md', 'shop-docs:guides'),
    of('shop-docs:guides:install:pictures', 'document', 'docs/guides/install/pictures.md', 'shop-docs:guides:install'),
    of('shop-docs:welcome', 'document', 'docs/welcome.md', 'shop-docs'),
    of('shop-notes', 'library', 'notes', null, 'notes'),
    { id: '@-topics-1', project: null, parent: null },
  ];
  assert.equal(documentLands(lines, 'shop-docs:guides:install', 'shop-docs'), true);
  assert.equal(documentLands(lines, 'shop-docs:guides:install', 'shop-docs:welcome'), true);
  assert.equal(documentLands(lines, 'shop-docs:guides:install', 'shop-docs:guides'), false, 'where it is already');
  assert.equal(documentLands(lines, 'shop-docs:guides:install', 'shop-docs:guides:install:pictures'), false, 'under a page under it');
  assert.equal(documentLands(lines, 'shop-docs:guides:install', 'shop-notes'), false, 'another library');
  assert.equal(documentLands(lines, 'shop-docs:guides:install', '@-topics-1'), false, 'a wiki of pages');
  assert.equal(documentLands(lines, 'shop-docs:guides:install', null), false, 'the top');
  assert.equal(documentLands(lines, 'shop-docs:guides', 'shop-docs:welcome'), false, 'a folder is where its files are');
  assert.equal(documentLands(lines, '@-topics-1', 'shop-docs'), false, 'a page of a wiki into a library');
  assert.equal(documentLands(lines, '@-topics-1', null), null, "a wiki's own landing");
});

test("the projects' libraries are gathered by project, each project by what it is called, its libraries in the order they stand, apart from the wikis", () => {
  const line = (id: string, project: string | null, kind?: 'library') => ({ line: { id, project, ...(kind ? { kind } : {}) }, pages: [] });
  const drawn = [line('@-topics-1', 'shop'), line('shop-docs', 'shop', 'library'), line('life-weeks', 'life', 'library'), line('life-days', 'life', 'library'), line('b-docs', 'b', 'library')];
  const { wikis, documents } = byProject(drawn, (project) => ({ shop: 'Shop', life: 'life', b: 'Axe' })[project] ?? project);
  assert.deepEqual(wikis.map((one) => one.line.id), ['@-topics-1'], "a project's own wiki stays a wiki");
  assert.deepEqual(documents.map((one) => [one.project, one.name, one.libraries.map((each) => each.line.id).join()]), [['b', 'Axe', 'b-docs'], ['life', 'life', 'life-weeks,life-days'], ['shop', 'Shop', 'shop-docs']]);
  assert.deepEqual(byProject([], String), { wikis: [], documents: [] });
});

test('a library is called by its name under its project, with a capital and spaces where it has dashes', () => {
  assert.equal(calledInProject('docs'), 'Docs');
  assert.equal(calledInProject('life-days_old'), 'Life days old');
});

test('a library is carried under a page of a wiki, before a page or a placed library there, and to the top only where it is placed', async () => {
  const { landsBefore, libraryLands } = await import('./shelf.ts');
  const page = (id: string, parent: string | null) => ({ id, project: null, parent });
  const library = (id: string, parent: string | null) => ({ id, kind: 'library' as const, project: id.split('-')[0]!, library: 'docs', parent });
  const lines = [
    page('@-topics-1', null),
    page('@-topics-2', '@-topics-1'),
    library('shop-docs', null),
    library('till-docs', '@-topics-1'),
    { id: 'shop-docs:guides', kind: 'folder' as const, project: 'shop', library: 'docs', parent: 'shop-docs' },
  ];
  assert.equal(libraryLands(lines, 'shop-docs', '@-topics-1', null), true, 'at the end of the pages under a page');
  assert.equal(libraryLands(lines, 'shop-docs', '@-topics-1', '@-topics-2'), true, 'before a page there');
  assert.equal(libraryLands(lines, 'shop-docs', '@-topics-1', 'till-docs'), true, 'before a library placed there');
  assert.equal(libraryLands(lines, 'shop-docs', '@-topics-2', '@-topics-1'), false, 'before a page that is not there');
  assert.equal(libraryLands(lines, 'shop-docs', 'till-docs', null), false, 'under a library');
  assert.equal(libraryLands(lines, 'shop-docs', 'shop-docs:guides', null), false, 'under a folder of one');
  assert.equal(libraryLands(lines, 'shop-docs', null, null), false, 'with the libraries already');
  assert.equal(libraryLands(lines, 'till-docs', null, '@-topics-1'), true, 'back with the libraries');
  assert.equal(libraryLands(lines, '@-topics-2', null, null), null, "a page's own landing");
  assert.equal(landsBefore(lines, 'till-docs'), true, 'a page before a placed library');
  assert.equal(landsBefore(lines, 'shop-docs'), false, 'never among the libraries');
  assert.equal(landsBefore(lines, 'shop-docs:guides'), false);
  assert.equal(landsBefore(lines, '@-topics-2'), true);
  assert.equal(landsBefore(lines, null), true);
});
