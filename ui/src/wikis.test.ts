import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { besideOf, between, everyPage, holding, landing, listedWikis, movesFor, ownerOf, ownersFor, pagesUnder, pathOf, readTree, subtreeOf, UNTITLED, wikiQuestion, withPages } from './wikis.ts';
import type { Drawn } from './wikis.ts';
import type { Line } from './wikis.ts';

const table = JSON.parse(readFileSync(new URL('./wikicases.json', import.meta.url), 'utf8')) as {
  pages: Line[];
  read: [Line[] | null, Record<string, string[]>][];
  held: [string | null, string[]][];
  moved: [Line[] | null, { page: string; under: string | null; before: string | null }, unknown][];
  between: [number | null, number | null, number | null][];
};

const pages = (said: Line[] | null): Line[] => said ?? table.pages;

test('a page is read under what its row says, and one under nothing there or in a ring is a wiki, as the daemon has it', () => {
  assert.ok(table.read.length >= 5);
  for (const [lines, meant] of table.read) {
    const tree = readTree(pages(lines));
    for (const [id, path] of Object.entries(meant)) assert.deepEqual(pathOf(tree, id), path, `${id} of ${JSON.stringify(lines)}`);
  }
});

test('what a page holds is every page under it, each before its own, in the order they stand', () => {
  const tree = readTree(table.pages);
  for (const [page, meant] of table.held) {
    const came = page === null ? besideOf(tree, null).map((line) => line.id) : subtreeOf(tree, page);
    assert.deepEqual(came, meant, String(page));
  }
});

test('a page moved lands where its case says, or is refused by its word, as the daemon has it', () => {
  assert.ok(table.moved.length > 20);
  for (const [lines, asked, meant] of table.moved) {
    const came = landing(readTree(pages(lines)), asked.page, asked.under, asked.before);
    assert.deepEqual(came, meant, JSON.stringify(asked));
  }
});

test('a page lands between two, and where there is no room the level is numbered again', () => {
  for (const [before, after, meant] of table.between) assert.equal(between(before, after), meant, JSON.stringify([before, after]));
});

// ---- What the Topics panel draws ----

type Page = Line & { status: string };
const statused = (closed: string[] = []): Page[] => table.pages.map((line) => ({ ...line, status: closed.includes(line.id) ? 'closed' : 'open' }));
const shape = (wikis: Drawn<Page>[]): unknown => wikis.map((one) => (one.pages.length ? { [one.line.id]: shape(one.pages) } : one.line.id));

test("the panel draws each wiki of its owner in the order it stands, with every page under it to any depth", () => {
  const { listed, closed } = listedWikis(statused(), (line) => line.owner, (line) => line.owner === 'project:shop');
  assert.deepEqual(shape(listed), [{ h: ['g', { d: ['s', 'r'] }] }, 'p']);
  assert.deepEqual(closed, []);
  // Another project's wikis, and the pages under them, are not drawn there.
  assert.deepEqual(shape(listedWikis(statused(), (line) => line.owner, (line) => line.owner === 'project:other').listed), [{ o: ['x'] }]);
});

test('a closed wiki stands apart with its pages under it, and a closed page stays where it is', () => {
  const { listed, closed } = listedWikis(statused(['h', 'r']), (line) => line.owner, (line) => line.owner === 'project:shop');
  assert.deepEqual(shape(listed), ['p']);
  assert.deepEqual(shape(closed), [{ h: ['g', { d: ['s', 'r'] }] }]);
  const keptIn = listedWikis(statused(['r']), (line) => line.owner, (line) => line.owner === 'project:shop');
  assert.deepEqual(shape(keptIn.listed), [{ h: ['g', { d: ['s', 'r'] }] }, 'p'], 'a closed page under an open one is not taken out of its wiki');
});

test('Expand all unfolds every page that holds pages, and nothing that holds none', () => {
  const { listed } = listedWikis(statused(), (line) => line.owner, () => true);
  assert.deepEqual(holding(listed), ['h', 'd', 'o']);
  assert.deepEqual(everyPage(listed), ['h', 'g', 'd', 's', 'r', 'p', 'o', 'x']);
});

test('Move to… offers the top and every page of its own project at its depth, never the page itself or what is under it, nor another project\'s, where it is marked', () => {
  const tree = readTree(table.pages);
  assert.deepEqual(movesFor(tree, 'd'), [
    { kind: 'top', here: false },
    { kind: 'page', id: 'h', depth: 0, here: true },
    { kind: 'page', id: 'g', depth: 1, here: false },
    { kind: 'page', id: 'p', depth: 0, here: false },
  ]);
  assert.deepEqual(movesFor(tree, 'p'), [
    { kind: 'top', here: true },
    { kind: 'page', id: 'h', depth: 0, here: false },
    { kind: 'page', id: 'g', depth: 1, here: false },
    { kind: 'page', id: 'd', depth: 1, here: false },
    { kind: 'page', id: 's', depth: 2, here: false },
    { kind: 'page', id: 'r', depth: 2, here: false },
  ]);
  assert.deepEqual(movesFor(tree, 'x'), [{ kind: 'top', here: false }, { kind: 'page', id: 'o', depth: 0, here: true }], 'another project offers its own wikis alone');
  // A workspace's own page is offered no project's page, and a project's page no workspace's.
  const owned = readTree([
    { id: 'ww', parent: null, position: 1, owner: 'workspace:w' },
    { id: 'pp', parent: null, position: 2, owner: 'project:shop' },
    { id: 'pc', parent: 'pp', position: 3, owner: 'project:shop' },
  ]);
  assert.deepEqual(movesFor(owned, 'pc'), [{ kind: 'top', here: false }, { kind: 'page', id: 'pp', depth: 0, here: true }]);
  assert.deepEqual(movesFor(owned, 'ww'), [{ kind: 'top', here: true }]);
  assert.deepEqual(movesFor(tree, 'gone'), []);
  // Every place offered is one the daemon would take, at the end of it.
  for (const page of ['h', 'g', 'd', 's', 'r', 'p', 'o', 'x']) {
    for (const move of movesFor(tree, page)) {
      if (move.here) continue;
      const came = landing(tree, page, move.kind === 'top' ? null : move.id, null);
      assert.ok(!('refused' in came), `${page} to ${JSON.stringify(move)}: ${JSON.stringify(came)}`);
    }
  }
});

test('a page made is Untitled, and a page given to another project or workspace is said with how many pages go with it', () => {
  assert.equal(UNTITLED, 'Untitled');
  assert.equal(withPages('Handbook', 0), 'Handbook');
  assert.equal(withPages('Handbook', 1), 'Handbook and its page');
  assert.equal(withPages('Handbook', 14), 'Handbook and its 14 pages');
  assert.deepEqual(wikiQuestion('Handbook', 14, 'Back office').title, 'Move Handbook to Back office?');
  assert.match(wikiQuestion('Handbook', 14, 'Back office').says, /^Handbook and its 14 pages are listed in Back office from now on/);
  assert.match(wikiQuestion('Notes', 0, 'Back office').says, /^Notes is listed in Back office from now on, for everybody\. Nothing else of it changes/);
  assert.match(wikiQuestion('Handbook', 2, 'Back office', 'Shop').says, /for everybody\. They are Shop's no longer\. Nothing else of them changes/);
  // A page under another comes out from under it, and the question says so.
  assert.match(wikiQuestion('Roadmap', 0, 'Back office', 'Shop', 'Plans').says, /It is Shop's no longer\. Roadmap leaves Plans and is a wiki of Back office, at the end of it\. Nothing else/);
});

test('a page is given only to another owner than its own: its workspace, another project of it, or another workspace', () => {
  const garden = { id: 'garden', name: 'Garden', projects: ['shop', 'notes'] };
  const ledger = { id: 'ledger', name: 'Ledger', projects: [] };
  const projects = [
    { id: 'shop', name: 'Shop' },
    { id: 'notes', name: 'Notes' },
    { id: 'elsewhere', name: 'Elsewhere' },
  ];
  assert.deepEqual(ownersFor({ project: 'shop' }, garden, [garden, ledger], projects), [
    { kind: 'workspace', id: 'garden', name: 'Garden' },
    { kind: 'project', id: 'notes', name: 'Notes' },
    { kind: 'workspace', id: 'ledger', name: 'Ledger' },
  ]);
  // A workspace's own page is offered its projects and the other workspaces, never its own workspace.
  assert.deepEqual(ownersFor({ project: null }, garden, [garden, ledger], projects), [
    { kind: 'project', id: 'shop', name: 'Shop' },
    { kind: 'project', id: 'notes', name: 'Notes' },
    { kind: 'workspace', id: 'ledger', name: 'Ledger' },
  ]);
  assert.equal(ownerOf({ project: 'shop', workspace: null }), 'project:shop');
  assert.equal(ownerOf({ project: null, workspace: 'garden' }), 'workspace:garden');
  assert.equal(ownerOf({ project: null, workspace: null }), null);
});

test('a page linked into a project unfolds into the pages under it in the order they stand, and one with none into nothing', () => {
  const lines = [
    { id: 'w', parent: null, position: 1, status: null },
    { id: 'b', parent: 'w', position: 2, status: null },
    { id: 'a', parent: 'w', position: 1, status: null },
    { id: 'a1', parent: 'a', position: 1, status: null },
  ];
  assert.deepEqual(
    pagesUnder(lines, 'w').map((one) => [one.line.id, one.pages.map((page) => page.line.id)]),
    [
      ['a', ['a1']],
      ['b', []],
    ],
  );
  assert.deepEqual(pagesUnder(lines, 'b'), []);
  assert.deepEqual(pagesUnder(lines, 'gone'), [], 'a page not read holds nothing');
});
