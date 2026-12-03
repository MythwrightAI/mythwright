import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Entry, Hit } from './api.ts';
import { foundOffers, placesFor, RECENT, recentOffers } from './docadding.ts';
import type { Tab } from './tab.ts';

const libraries = { shop: [{ name: 'docs', store: 'documents', at: 'docs' }, { name: 'runs', store: 'rows' }], lamp: [] };
const file = (project: string, path: string): Tab => ({ kind: 'file', project, path });
const entry = (path: string) => ({ path, name: path.split('/').at(-1)!, dir: false, size: 1, modified: 0 }) as unknown as Entry;
const trees = { shop: ['docs/install.md', 'docs/guides/returns.md'].map(entry), lamp: ['notes.md', ...Array.from({ length: 9 }, (_, n) => `note-${n}.md`)].map(entry) };

test('what was lately opened is offered, the latest first, as a library document by its record or a file, less what is kept', () => {
  const recent: Tab[] = [file('shop', 'docs/install.md'), { kind: 'board', project: 'shop' } as Tab, file('lamp', 'notes.md'), file('shop', 'docs/guides/returns.md'), file('shop', 'docs/install.md')];
  assert.deepEqual(recentOffers(recent, libraries, ['lamp/notes.md'], ['shop', 'lamp'], trees), [
    { doc: 'shop-docs:install', title: 'install', where: 'shop/docs/install.md' },
    { doc: 'shop-docs:guides:returns', title: 'returns', where: 'shop/docs/guides/returns.md' },
  ]);
});

test('six of what was lately opened at most', () => {
  const recent = Array.from({ length: 9 }, (_, n) => file('lamp', `note-${n}.md`));
  assert.equal(recentOffers(recent, libraries, [], ['lamp'], trees).length, RECENT);
  assert.equal(RECENT, 6);
});

test('of what was lately opened, what is gone and what is of another workspace are not offered', () => {
  const recent: Tab[] = [file('shop', 'docs/gone.md'), file('lamp', 'notes.md'), file('shop', 'docs/install.md')];
  assert.deepEqual(recentOffers(recent, libraries, [], ['shop'], trees).map((one) => one.doc), ['shop-docs:install'], 'gone, and of a project outside the workspace');
  assert.deepEqual(recentOffers(recent, libraries, [], ['shop', 'lamp'], { shop: undefined, lamp: trees.lamp }).map((one) => one.doc), ['lamp/notes.md'], 'a project not read offers nothing');
});

test('what the search found is offered by its title and where it is, each once, less what is kept', () => {
  const hit = (project: string | null, path: string | undefined, title: string, place: string | null = null, kind: Hit['kind'] = 'document'): Hit => ({ reference: path ?? title, kind, project, title, snippet: '', place, link: { path } });
  assert.deepEqual(
    foundOffers(
      [hit('shop', 'docs/install.md', 'Installing it', 'Shop docs'), hit('shop', 'docs/install.md', 'Installing it'), hit(null, 'x.md', 'Nowhere'), hit('shop', undefined, 'No file'), hit('lamp', 'kept.md', 'Kept'), hit('lamp', 'notes.md', 'notes.md', null, 'file'), hit('shop', 'c.md', 'A card', null, 'card')],
      libraries,
      ['lamp/kept.md'],
      ['shop', 'lamp'],
    ),
    [
      { doc: 'shop-docs:install', title: 'Installing it', where: 'Shop docs · shop/docs/install.md' },
      { doc: 'lamp/notes.md', title: 'notes.md', where: 'lamp/notes.md' },
    ],
    'a document or a file of a project, and nothing else the search finds',
  );
  assert.deepEqual(foundOffers([hit('shop', 'docs/install.md', 'Installing it'), hit('lamp', 'notes.md', 'notes.md', null, 'file')], libraries, [], ['lamp']).map((one) => one.doc), ['lamp/notes.md'], 'only what is of the workspace');
});

test("a new document is made in the channel's project's libraries, or where it has none in those of the projects offered", () => {
  assert.deepEqual(placesFor('shop', ['shop', 'lamp'], libraries), [{ project: 'shop', library: 'docs' }]);
  assert.deepEqual(placesFor('lamp', ['lamp', 'shop'], libraries), [{ project: 'shop', library: 'docs' }]);
  assert.deepEqual(placesFor(null, ['lamp'], libraries), []);
});
