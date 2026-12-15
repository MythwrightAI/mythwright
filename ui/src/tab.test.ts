import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { RESERVED, addressOf, asOpened, fromKept, isPage, isReserved, isServedApart, keptAs, tabAt, tabKey, thingOfLink } from './tab.ts';
import type { Known, Shown, Tab } from './tab.ts';
import { pageNumberIn, pageSlug, pageWords } from './pageaddress.ts';

const PAGE_CASES = JSON.parse(readFileSync(new URL('./pageaddresscases.json', import.meta.url), 'utf8')) as [string, string, string | null][];

// What the page has read of the projects' tables: shop's, with a library kept in a folder of its own name, one
// kept somewhere else, mockups, a table and the board; and nothing of yard's.
const SHOP = [
  { name: 'board', store: 'local' },
  { name: 'docs', store: 'documents' },
  { name: 'handbook', store: 'documents', at: 'guides/handbook' },
  { name: 'mockups', store: 'mockups' },
  { name: 'test-runs', store: 'local' },
  { name: 'git', store: 'local' },
];
const known: Known = (project) => (project === 'shop' ? SHOP : undefined);

// A thing, how it is shown, and the address that opens it so.
const THINGS: [Tab, Shown, string][] = [
  [{ kind: 'project', id: 'shop' }, {}, '/shop'],
  [{ kind: 'board', project: 'shop' }, {}, '/shop/board'],
  [{ kind: 'board', project: 'shop' }, { view: 'by label' }, '/shop/board#by%20label'],
  [{ kind: 'board', project: 'shop' }, { card: 'shop-17' }, '/shop/board#shop-17'],
  [{ kind: 'board', project: 'shop' }, { card: 'shop-17', at: 482 }, '/shop/board#shop-17/c-482'],
  [{ kind: 'table', project: 'shop', name: 'test-runs' }, {}, '/shop/test-runs'],
  // A form to fill in is under no table, since whoever sends it may read none (card 926, F7).
  [{ kind: 'form', project: 'shop', table: 'leads', form: 'form_01jz8k3m9qx4t7wb' }, {}, '/form/shop/leads/form_01jz8k3m9qx4t7wb'],
  [{ kind: 'table', project: 'shop', name: 'test-runs' }, { view: 'newest' }, '/shop/test-runs#newest'],
  [{ kind: 'table', project: 'shop', name: 'test-runs' }, { row: 'shop-test-runs-4' }, '/shop/test-runs#shop-test-runs-4'],
  [{ kind: 'table', project: 'shop', name: 'git' }, {}, '/shop/tables/git'],
  [{ kind: 'table', project: 'shop', name: 'git' }, { row: 'shop-git-2' }, '/shop/tables/git#shop-git-2'],
  [{ kind: 'library', project: 'shop', name: 'docs' }, {}, '/shop/docs'],
  [{ kind: 'mockups', project: 'shop', name: 'mockups' }, { view: 'gallery' }, '/shop/mockups#gallery'],
  [{ kind: 'file', project: 'shop', path: 'docs/guides/install.md' }, {}, '/shop/docs/guides/install.md'],
  [{ kind: 'file', project: 'shop', path: 'docs/guides/install.md' }, { comments: true }, '/shop/docs/guides/install.md#comments'],
  [{ kind: 'file', project: 'shop', path: 'guides/handbook/first.md' }, {}, '/shop/handbook/first.md'],
  [{ kind: 'file', project: 'shop', path: 'src/main.rs' }, { line: 12 }, '/shop/repo/src/main.rs#L12'],
  [{ kind: 'file', project: 'shop', path: 'docs/notes.txt' }, {}, '/shop/repo/docs/notes.txt'],
  [{ kind: 'file', project: 'shop', path: 'a#b?.md' }, {}, '/shop/repo/a%23b%3F.md'],
  [{ kind: 'file', project: 'shop', path: '@blueprints/notes.bp' }, {}, '/shop/repo/%40blueprints/notes.bp'],
  [{ kind: 'repo', project: 'shop' }, {}, '/shop/repo'],
  [{ kind: 'git', project: 'shop' }, {}, '/shop/git'],
  [{ kind: 'environments', project: 'shop' }, {}, '/shop/environments'],
  [{ kind: 'pipelines', project: 'shop' }, {}, '/shop/pipelines'],
  [{ kind: 'design', project: 'shop' }, {}, '/shop/design'],
  [{ kind: 'blueprints', project: 'shop' }, {}, '/shop/blueprints'],
  [{ kind: 'instance', id: 'in_4f2a' }, {}, '/instance/in_4f2a'],
  [{ kind: 'run', id: 'run_1m85442mg8j93j1c' }, {}, '/run/run_1m85442mg8j93j1c'],
  [{ kind: 'inbox', id: 'inb_01h2x' }, {}, '/inbox/inb_01h2x'],
];

test('a thing has an address that names it by its path and how it is shown after the #, and the address opens it so', () => {
  for (const [tab, shown, address] of THINGS) {
    assert.equal(addressOf(tab, known, shown), address);
    const opened = tabAt(address, known);
    assert.ok(opened && 'tab' in opened, address);
    assert.equal(tabKey(opened.tab), tabKey(tab));
    assert.deepEqual(opened.tab, tab, address);
    assert.deepEqual(opened.shown, Object.fromEntries(Object.entries(shown).filter(([, value]) => value !== undefined)), address);
  }
});

test('a file of the factory’s place for a project is a file of the project', () => {
  assert.deepEqual(tabAt('/shop/repo/%40blueprints/nudge.bp', known), { tab: { kind: 'file', project: 'shop', path: '@blueprints/nudge.bp' }, shown: {} });
});

test('a slash at the end of a path, as an address is often written, names the same thing', () => {
  assert.deepEqual(tabAt('/shop/test-runs/#newest', known), { tab: { kind: 'table', project: 'shop', name: 'test-runs' }, shown: { view: 'newest' } });
  assert.deepEqual(tabAt('/shop/', known), { tab: { kind: 'project', id: 'shop' }, shown: {} });
});

test('which a table is, and where a library keeps its documents, wait for the project’s tables to be read', () => {
  assert.deepEqual(tabAt('/yard/test-runs', known), { reads: 'yard' });
  assert.deepEqual(tabAt('/yard/docs/guides/install.md', known), { reads: 'yard' });
  // Read and none there: a table of that name (whose page says it is not there), and a library's folder is its name.
  const none: Known = (project) => (project === 'yard' ? [] : undefined);
  assert.deepEqual(tabAt('/yard/test-runs', none), { tab: { kind: 'table', project: 'yard', name: 'test-runs' }, shown: {} });
  assert.deepEqual(tabAt('/yard/docs/guides/install.md', none), { tab: { kind: 'file', project: 'yard', path: 'docs/guides/install.md' }, shown: {} });
  // What needs none of them is named at once.
  assert.deepEqual(tabAt('/yard/board#by%20label', known), { tab: { kind: 'board', project: 'yard' }, shown: { view: 'by label' } });
  assert.deepEqual(tabAt('/yard/repo/README.md#L4', known), { tab: { kind: 'file', project: 'yard', path: 'README.md' }, shown: { line: 4 } });
  // A file's address with nothing read of its project is written as a file of the project.
  assert.equal(addressOf({ kind: 'file', project: 'yard', path: 'docs/a.md' }), '/yard/repo/docs/a.md');
});

test('what is after the # says only what that kind of thing can be shown as', () => {
  assert.deepEqual(tabAt('/shop/repo/src/main.rs#nothing', known), { tab: { kind: 'file', project: 'shop', path: 'src/main.rs' }, shown: {} });
  assert.deepEqual(tabAt('/run/run_1#L3', known), { tab: { kind: 'run', id: 'run_1' }, shown: {} });
  assert.deepEqual(tabAt('/shop/board#yard-2', known), { tab: { kind: 'board', project: 'shop' }, shown: { view: 'yard-2' } }, 'another project’s card is no card of this board');
  assert.equal(addressOf({ kind: 'run', id: 'run_1' }, known, { view: 'x', line: 3 }), '/run/run_1');
  // A row is of its table and its project: one of another is no row of it, and is read as a view's name, as a card is.
  const runs = { kind: 'table', project: 'shop', name: 'test-runs' } as const;
  assert.deepEqual(tabAt('/shop/test-runs#yard-test-runs-2', known), { tab: runs, shown: { view: 'yard-test-runs-2' } });
  assert.deepEqual(tabAt('/shop/test-runs#shop-notes-2', known), { tab: runs, shown: { view: 'shop-notes-2' } });
  assert.deepEqual(tabAt('/shop/board#shop-board-2', known), { tab: { kind: 'board', project: 'shop' }, shown: { view: 'shop-board-2' } });
  assert.equal(addressOf({ kind: 'library', project: 'shop', name: 'docs' }, known, { row: 'shop-docs-1' }), '/shop/docs', 'a document has an address of its own');
});

test('a project’s Git page says the tab it shows after the #, and an address opens it at that tab', () => {
  assert.equal(addressOf({ kind: 'git', project: 'shop' }, known, { part: 'pulls' }), '/shop/git#pulls');
  assert.equal(addressOf({ kind: 'git', project: 'shop' }, known, {}), '/shop/git');
  assert.deepEqual(tabAt('/shop/git#pulls', known), { tab: { kind: 'git', project: 'shop' }, shown: { part: 'pulls' } });
  assert.deepEqual(tabAt('/shop/git#sample.pulls', known), { tab: { kind: 'git', project: 'shop' }, shown: { part: 'sample.pulls' } });
  assert.deepEqual(tabAt('/shop/git', known), { tab: { kind: 'git', project: 'shop' }, shown: {} });
  // A commit's view is said with its colon as it is written, and read either way.
  assert.equal(addressOf({ kind: 'git', project: 'shop' }, known, { part: 'commit:8f340d97' }), '/shop/git#commit:8f340d97');
  assert.deepEqual(tabAt('/shop/git#commit:8f340d97', known), { tab: { kind: 'git', project: 'shop' }, shown: { part: 'commit:8f340d97' } });
  assert.deepEqual(tabAt('/shop/git#commit%3A8f340d97', known), { tab: { kind: 'git', project: 'shop' }, shown: { part: 'commit:8f340d97' } });
});

test('an address written before addresses were paths opens what it always did', () => {
  for (const [old, tab] of [
    ['/#/table/shop/tickets', { kind: 'table', project: 'shop', name: 'tickets' }],
    ['/#/board/shop', { kind: 'board', project: 'shop' }],
    ['/#/file/shop/docs/guides/how%20to.md', { kind: 'file', project: 'shop', path: 'docs/guides/how to.md' }],
    ['/#/run/run_1', { kind: 'run', id: 'run_1' }],
    ['/#/files/shop', { kind: 'repo', project: 'shop' }],
    // Written into the bar under an open page: what is after the # is what it names.
    ['/shop/test-runs#/project/shop', { kind: 'project', id: 'shop' }],
  ] as [string, Tab][]) {
    assert.deepEqual(tabAt(old, known), { tab, shown: {} }, old);
  }
});

test('an address that names nothing, or makes no sense, opens nothing', () => {
  for (const address of ['', '/', '#', '/#', '/#/', 'shop/board', '/shop//board', '/shop/board/more', '/shop/git/more', '/shop/tables', '/shop/tables/a/b', '/run', '/run/a/b', '/inbox/', '/settings/shop', '/api/meta', '/assets/app.js', '/shop/repo/%E0%A4%A', '/#/table/shop', '/#/settings']) {
    assert.equal(tabAt(address, known), null, address);
  }
});

test('the page about the program is one tab, and its address says the tab it shows and the guide read under Docs', () => {
  assert.equal(tabKey({ kind: 'about', at: 'technical' }), 'about');
  assert.equal(addressOf({ kind: 'about' }, known, { part: 'technical' }), '/about#technical');
  assert.equal(addressOf({ kind: 'about' }, known, { part: 'docs/blueprints' }), '/about#docs/blueprints');
  assert.equal(addressOf({ kind: 'about' }, known), '/about');
  // System at a section, as a path (card 984), at `/system` (card 1116); `/settings` from before still opens it.
  assert.equal(addressOf({ kind: 'settings' }, known, { part: 'secrets' }), '/system/secrets');
  assert.equal(addressOf({ kind: 'settings' }, known), '/system');
  assert.deepEqual(tabAt('/system/secrets', known), { tab: { kind: 'settings' }, shown: { part: 'secrets' } });
  assert.deepEqual(tabAt('/settings/secrets', known), { tab: { kind: 'settings' }, shown: { part: 'secrets' } });
  assert.deepEqual(tabAt('/system/version', known), { tab: { kind: 'settings' }, shown: { part: 'version' } });
  assert.deepEqual(tabAt('/settings', known), { tab: { kind: 'settings' }, shown: {} });
  assert.equal(tabKey({ kind: 'settings', at: 'secrets' }), 'settings');
  assert.deepEqual(tabAt('/about#docs/blueprints', known), { tab: { kind: 'about' }, shown: { part: 'docs/blueprints' } });
  assert.deepEqual(tabAt('/about#technical', known), { tab: { kind: 'about' }, shown: { part: 'technical' } });
  assert.equal(tabAt('/about/more', known), null);
});

test('the start page has no address: it is the top of the page', () => {
  assert.equal(addressOf({ kind: 'home' }, known), null);
});

test('a channel, a package’s page and the factory’s own pages each have an address that opens them', () => {
  const pages: [Tab, string][] = [
    [{ kind: 'channel', id: 'c1' }, '/channels/c1'],
    [{ kind: 'channel', id: 'shop general' }, '/channels/shop%20general'],
    [{ kind: 'extension', name: 'weather' }, '/packages/weather'],
    [{ kind: 'settings' }, '/system'],
    [{ kind: 'activity' }, '/activity'],
    [{ kind: 'metrics' }, '/measurements'],
    [{ kind: 'trash' }, '/trash'],
    [{ kind: 'secrets' }, '/secrets'],
    [{ kind: 'releases' }, '/releases'],
    [{ kind: 'about' }, '/about'],
    [{ kind: 'profile' }, '/profile'],
    [{ kind: 'graph' }, '/graph'],
    // A type's page is at its address as a resource (card 865, G4).
    [{ kind: 'type', name: 'field-trial' }, '/resource/type:field-trial'],
  ];
  for (const [tab, address] of pages) {
    assert.equal(addressOf(tab, known), address);
    assert.deepEqual(tabAt(address, known), { tab, shown: {} }, address);
    // Each word is one kept from projects, so that no project's page is ever one of these.
    assert.ok(isReserved(address.split('/')[1]!), address);
  }
  for (const address of ['/settings/more', '/system/more', '/channels', '/channels/a/b', '/packages', '/fleet', '/activity/shop', '/resource/type:', '/resource/type:a/b', '/resource/table:shop/notes']) assert.equal(tabAt(address, known), null, address);
});

test('the Members page is at its People tab by the old way of saying a thing, and at its Agents tab where the Agents page was', () => {
  // Nothing says which tab: the people, which is where the page opens.
  assert.equal(addressOf({ kind: 'members' }, known), '/#/members');
  assert.equal(addressOf({ kind: 'members' }, known, { part: 'people' }), '/#/members');
  assert.equal(addressOf({ kind: 'members' }, known, { part: 'agents' }), '/agents');
  // A tab kept at the agents, with nothing said of what shows now, is at the agents.
  assert.equal(addressOf({ kind: 'members', at: 'agents' }, known), '/agents');
  assert.deepEqual(tabAt('/#/members', known), { tab: { kind: 'members' }, shown: {} });
  // A bookmark, a link in a guide or `mw open` from when the agents were a page of their own opens them where they are now.
  assert.deepEqual(tabAt('/agents', known), { tab: { kind: 'members', at: 'agents' }, shown: { part: 'agents' } });
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/agents', { origin: 'http://127.0.0.1:7700' }, known), { tab: { kind: 'members', at: 'agents' }, shown: { part: 'agents' } });
  // The bots have an address of their own under the page's.
  assert.equal(addressOf({ kind: 'members' }, known, { part: 'bots' }), '/#/members/bots');
  assert.deepEqual(tabAt('/#/members/bots', known), { tab: { kind: 'members', at: 'bots' }, shown: {} });
  // The agent requests' address from when they were the Members page's opens Activity at them (cards 1245 and 1461), and
  // what kept them is Activity.
  assert.equal(addressOf({ kind: 'members' }, known, { part: 'requests' }), '/#/members');
  assert.deepEqual(tabAt('/#/members/requests', known), { tab: { kind: 'activity' }, shown: { part: 'requests' } });
  assert.deepEqual(fromKept('/members/requests'), { kind: 'activity' });
  for (const address of ['/agents/more', '/#/members/more', '/#/members/bots/more', '/#/members/requests/more']) assert.equal(tabAt(address, known), null, address);
  // A project may be called `members`: its page is its own, since the Members page took no word from projects.
  assert.equal(addressOf({ kind: 'project', id: 'members' }, known), '/members');
  assert.deepEqual(tabAt('/members', known), { tab: { kind: 'project', id: 'members' }, shown: {} });
});

test('a project made before its word was kept has its addresses written as they were then, and they open', () => {
  for (const tab of [{ kind: 'project', id: 'run' }, { kind: 'board', project: 'reference' }, { kind: 'table', project: 'agents', name: 'notes' }, { kind: 'file', project: 'inbox', path: 'a.md' }] as Tab[]) {
    const address = addressOf(tab, known, { view: 'newest' })!;
    assert.ok(address.startsWith('/#/'), address);
    assert.deepEqual(tabAt(address, known), { tab, shown: {} });
  }
});

test('what is kept of a thing (what is pinned) is as it always was', () => {
  const tab: Tab = { kind: 'table', project: 'shop', name: 'open-questions' };
  assert.equal(keptAs(tab), '/table/shop/open-questions');
  assert.deepEqual(fromKept('/table/shop/open-questions'), tab);
  assert.deepEqual(fromKept('#/table/shop/open-questions'), tab);
});

test('a link to this factory’s page that names a thing opens that thing, and any other link nothing', () => {
  const here = { origin: 'http://127.0.0.1:7700' };
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/run/run_1m85442mg8j93j1c', here), { tab: { kind: 'run', id: 'run_1m85442mg8j93j1c' }, shown: {} });
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/shop/board', here), { tab: { kind: 'board', project: 'shop' }, shown: {} });
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/#/run/run_1', here), { tab: { kind: 'run', id: 'run_1' }, shown: {} }, 'a link written before');
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/shop/test-runs#newest', here, known), { tab: { kind: 'table', project: 'shop', name: 'test-runs' }, shown: { view: 'newest' } });
  assert.equal(thingOfLink('http://127.0.0.1:7760/run/run_1', here), null, 'another factory');
  assert.equal(thingOfLink('http://127.0.0.1:7700/library/shop/docs/', here), null, 'a library’s pages are the daemon’s');
  assert.equal(thingOfLink('http://127.0.0.1:7700/mockups/in/abc/', here), null, 'so are mockups');
  assert.equal(thingOfLink('http://127.0.0.1:7700/api/meta', here), null);
  assert.equal(thingOfLink('http://127.0.0.1:7700/#/nonsense', here), null);
  assert.equal(thingOfLink('https://example.com/run/run_1', here), null);
  assert.equal(thingOfLink('not an address', here), null);
});

test('no project’s path is the daemon’s or the client’s, and the words kept are the daemon’s list word for word', () => {
  for (const word of ['api', 'library', 'mockups', 'in', 'assets', 'lib', 'run', 'reference']) assert.ok(isReserved(word), word);
  assert.ok(!isReserved('shop'));
  assert.ok(isServedApart('/api/meta') && isServedApart('/library/shop/docs/') && isServedApart('/assets/app.js') && isServedApart('/in/key/topic'));
  assert.ok(!isServedApart('/shop/board') && !isServedApart('/run/run_1'));
  // The daemon refuses a project whose id is one (`kernel::paths::RESERVED`): the two lists are one.
  const rust = readFileSync(new URL('../../crates/kernel/src/paths.rs', import.meta.url), 'utf8');
  const list = rust.slice(rust.indexOf('pub const RESERVED'), rust.indexOf('];', rust.indexOf('pub const RESERVED')));
  const theirs = [...list.matchAll(/"([a-z]+)"/g)].map((found) => found[1]).sort();
  assert.deepEqual(theirs, Object.values(RESERVED).flat().slice().sort());
});

test('the client’s own files are served from no folder a project could be called', () => {
  // What the client's build writes at the top of what is served: each folder of it is a word kept.
  const build = readFileSync(new URL('../build.mjs', import.meta.url), 'utf8');
  const folders = new Set([...build.matchAll(/dist\/([a-z]+)(?=[/'])/g)].map((found) => found[1]!));
  for (const folder of folders) assert.ok((RESERVED.client as readonly string[]).includes(folder), folder);
});

test("a page is a tab by its id, and its address is its title's words and its number, which alone says which it is", () => {
  const tab: Tab = { kind: 'topic', id: '@-topics-1248', title: 'Card 1225: a film studio package (spec)' };
  assert.equal(tabKey(tab), 'topic:@-topics-1248');
  assert.equal(tabKey({ kind: 'topic', id: '@-topics-1248' }), tabKey(tab), 'the title is no part of what the tab is known by');
  const address = addressOf(tab);
  assert.equal(address, '/page/card-1225-a-film-studio-package-spec-1248');
  // Opened, the words are the page's to find among those it read: by the number they end in (`namedIn`).
  assert.deepEqual(tabAt(address!), { tab: { kind: 'topic', id: 'card-1225-a-film-studio-package-spec-1248', title: 'card-1225-a-film-studio-package-spec-1248' }, shown: {} });
  // A `/` and the rest of what is no letter are no part of the words.
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-3', title: 'Builds / Windows: why slow?' }), '/page/builds-windows-why-slow-3');
  // A title of no letters, and none, is its number alone.
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-3' }), '/page/3');
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-3', title: '?!' }), '/page/3');
  // Letters of any script are kept, written with `%` in the address and read as letters in the bar.
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-5', title: 'Über Straßen' }), '/page/%C3%BCber-stra%C3%9Fen-5');
  assert.equal(tabAt('/topic'), null);
  assert.equal(tabAt('/page/a/b/c'), null, 'never the pages between a page and its wiki');
  // An address of before topics were called pages still opens the page.
  assert.deepEqual(tabAt('/topic/Handbook/Rolling%20back'), tabAt('/page/Handbook/Rolling%20back'));
  assert.deepEqual(tabAt('/topic/rolling-back-9'), tabAt('/page/rolling-back-9'));
  // `topic` is no project's: a project of that name would have its addresses written as before.
  assert.ok(isReserved('topic'));
  assert.equal(keptAs({ kind: 'topic', id: '@-topics-3' }), '/topic/%40-topics-3');
  assert.deepEqual(fromKept('#/topic/%40-topics-3'), { kind: 'topic', id: '@-topics-3' });
});

test("a library's document opened as a page is addressed by its id, never by its title, which no address reads back (card 1383)", () => {
  const note: Tab = { kind: 'topic', id: 'lifeos-docs:2026:Q4:December:Week 50:12-13-2026', title: '12-13-2026' };
  const address = addressOf(note);
  assert.equal(address, '/page/lifeos-docs%3A2026%3AQ4%3ADecember%3AWeek%2050%3A12-13-2026');
  // Read back, it is that document, by its id, whatever its title says.
  assert.deepEqual(tabAt(address!), { tab: { kind: 'topic', id: note.id, title: note.id }, shown: {} });
  // Its title, of digits and dashes, is no page's words and number.
  assert.notEqual(address, '/page/12-13-2026');
});

test("a page of a wiki has the same address as any page, its wiki no part of it, and every address before still opens", () => {
  const page: Tab = { kind: 'topic', id: '@-topics-9', title: 'Rolling back', wiki: 'Handbook' };
  assert.equal(tabKey(page), 'topic:@-topics-9', 'what it is called is no part of what the tab is known by');
  assert.equal(addressOf(page), '/page/rolling-back-9');
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-9', wiki: 'Handbook' }), '/page/9');
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-1', title: 'Handbook' }), '/page/handbook-1');
  // Every address there was opens, as the words it said, until the page finds which page they are: by its wiki's title
  // and its own, a `/` in either one part of the path still; by a title alone; and by an id.
  assert.deepEqual(tabAt('/page/Handbook/Rolling%20back'), { tab: { kind: 'topic', id: 'Rolling back', title: 'Rolling back', wiki: 'Handbook' }, shown: {} });
  assert.deepEqual(tabAt('/page/Ops%20%2F%20Infra/A%2FB'), { tab: { kind: 'topic', id: 'A/B', title: 'A/B', wiki: 'Ops / Infra' }, shown: {} });
  assert.deepEqual(tabAt('/page/Rolling%20back'), { tab: { kind: 'topic', id: 'Rolling back', title: 'Rolling back' }, shown: {} });
  assert.deepEqual(tabAt('/page/%40-topics-9'), { tab: { kind: 'topic', id: '@-topics-9' }, shown: {} });
  assert.deepEqual(tabAt('/#/topic/%40-topics-9'), { tab: { kind: 'topic', id: '@-topics-9' }, shown: {} });
  // One not yet found keeps the address it was opened by, so that the bar says what was asked until it is.
  for (const old of ['/page/Handbook/Rolling%20back', '/page/Rolling%20back', '/page/%40-topics-9', '/page/rolling-back-9']) {
    const asked = tabAt(old);
    assert.equal(asked && 'tab' in asked ? addressOf(asked.tab) : null, old.replace('%40-topics-9', '9'), old);
  }
  // What is kept of it (a pin) is by its id, wherever it is moved.
  assert.equal(keptAs(page), '/topic/%40-topics-9');
});

test("a page's address after the `/page/` tells its words and number from a title of before that ends in digits", () => {
  // Words written as a page's are: small letters and digits between single `-`, then its number.
  assert.equal(pageNumberIn('card-1225-a-film-studio-package-spec-1248'), 1248);
  assert.equal(pageNumberIn('12'), 12);
  assert.equal(pageNumberIn('über-straßen-5'), 5);
  assert.equal(pageNumberIn('release-2026-12'), 12, 'a page of number 12 is asked first, then a title so (`namedIn`)');
  // A title said whole, as an address of before said it, is no page's number, whatever it ends in.
  for (const title of ['Release 2026-12', 'Release-2026-12', 'release 2026-12', 'release--12', '-12', 'release-', '0', 'release-012', 'Rolling back', '@-topics-12'])
    assert.equal(pageNumberIn(title), null, title);
  // An address by the title `Release 2026-12` opens as that title, and one by the words of page 12 as those words.
  assert.deepEqual(tabAt('/page/Release%202026-12'), { tab: { kind: 'topic', id: 'Release 2026-12', title: 'Release 2026-12' }, shown: {} });
  assert.equal(addressOf({ kind: 'topic', id: '@-topics-12', title: 'Release 2026-12' }), '/page/release-2026-12-12');
});

test("a page's words are cut at about 60 letters where a word ends, and are the daemon's, case for case", () => {
  const long = 'Why the build of the shop takes eleven minutes on a cold cache and two on a warm one';
  assert.equal(pageSlug(long), 'why-the-build-of-the-shop-takes-eleven-minutes-on-a-cold');
  assert.ok([...pageSlug(long)].length <= 60);
  assert.equal(pageSlug('x'.repeat(80)), 'x'.repeat(60), 'one word longer than all of it is cut where it has to be');
  assert.equal(pageWords('@-topics-7', long), 'why-the-build-of-the-shop-takes-eleven-minutes-on-a-cold-7');
  assert.equal(pageWords('shop-docs', 'Docs'), null, "what is no page's id has no page's address");
  for (const [title, id, words] of PAGE_CASES) assert.equal(pageWords(id, title), words, title);
});

test("a topic's address names its drawer's comments after the `#`, and a reply in them, read from its talk as it was called; the topic alone is its page", () => {
  const tab: Tab = { kind: 'topic', id: '@-topics-3', title: 'Which linker' };
  assert.equal(addressOf(tab), '/page/which-linker-3');
  assert.equal(addressOf(tab, undefined, { part: 'comments' }), '/page/which-linker-3#comments');
  assert.equal(addressOf(tab, undefined, { part: 'comments', at: 42 }), '/page/which-linker-3#comments/r-42');
  assert.equal(addressOf(tab, undefined, { part: 'details' }), '/page/which-linker-3#details');
  // What no tab of its drawer is called says nothing after the `#`.
  assert.equal(addressOf(tab, undefined, { part: 'talk' }), '/page/which-linker-3');
  const opened = { kind: 'topic', id: 'Which linker', title: 'Which linker' };
  assert.deepEqual(tabAt('/page/Which%20linker'), { tab: opened, shown: {} });
  assert.deepEqual(tabAt('/page/Which%20linker#comments'), { tab: opened, shown: { part: 'comments' } });
  assert.deepEqual(tabAt('/page/Which%20linker#comments/r-42'), { tab: opened, shown: { part: 'comments', at: 42 } });
  assert.deepEqual(tabAt('/page/Which%20linker#details'), { tab: opened, shown: { part: 'details' } });
  // An address written while its replies were its talk opens its comments.
  assert.deepEqual(tabAt('/page/Which%20linker#talk'), { tab: opened, shown: { part: 'comments' } });
  assert.deepEqual(tabAt('/page/Which%20linker#talk/r-42'), { tab: opened, shown: { part: 'comments', at: 42 } });
  const shownBy = (address: string) => {
    const asked = tabAt(address);
    return asked && 'shown' in asked ? asked.shown : null;
  };
  assert.deepEqual(shownBy('/page/Handbook/Rolling%20back#comments/r-7'), { part: 'comments', at: 7 });
  // What it does not know after the `#` shows the page alone.
  for (const after of ['article', 'talk/42', 'talk/r-', 'comments/r-', 'comments/7', 'details/3', 'replies']) assert.deepEqual(shownBy(`/page/Which%20linker#${after}`), {}, after);
});

test("a topic's address names its history after the `#`, and a revision in it by its number", () => {
  const tab: Tab = { kind: 'topic', id: '@-topics-3', title: 'Which linker' };
  assert.equal(addressOf(tab, undefined, { part: 'history' }), '/page/which-linker-3#history');
  assert.equal(addressOf(tab, undefined, { part: 'history', at: 3 }), '/page/which-linker-3#history/3');
  const opened = { kind: 'topic', id: 'Which linker', title: 'Which linker' };
  assert.deepEqual(tabAt('/page/Which%20linker#history'), { tab: opened, shown: { part: 'history' } });
  assert.deepEqual(tabAt('/page/Which%20linker#history/3'), { tab: opened, shown: { part: 'history', at: 3 } });
  const shownBy = (address: string) => {
    const asked = tabAt(address);
    return asked && 'shown' in asked ? asked.shown : null;
  };
  assert.deepEqual(shownBy('/page/Handbook/Rolling%20back#history/12'), { part: 'history', at: 12 });
  // A number that names no revision, or what is not a number, shows the article.
  for (const after of ['history/0', 'history/', 'history/r-3', 'history/3/4', 'histories']) assert.deepEqual(shownBy(`/page/Which%20linker#${after}`), {}, after);
});

test("a topic's address names a heading of its article after `#s/`, by its slug, which no tab is taken for", () => {
  const tab: Tab = { kind: 'topic', id: '@-topics-3', title: 'Which linker' };
  assert.equal(addressOf(tab, undefined, { section: 'how-it-began' }), '/page/which-linker-3#s/how-it-began');
  assert.equal(addressOf(tab, undefined, { section: 'über-straße' }), '/page/which-linker-3#s/%C3%BCber-stra%C3%9Fe');
  // A heading called History is a heading, and the tab History is the tab.
  assert.equal(addressOf(tab, undefined, { section: 'history' }), '/page/which-linker-3#s/history');
  const opened = { kind: 'topic', id: 'Which linker', title: 'Which linker' };
  assert.deepEqual(tabAt('/page/Which%20linker#s/history'), { tab: opened, shown: { section: 'history' } });
  assert.deepEqual(tabAt('/page/Which%20linker#history'), { tab: opened, shown: { part: 'history' } });
  const shownBy = (address: string) => {
    const asked = tabAt(address);
    return asked && 'shown' in asked ? asked.shown : null;
  };
  assert.deepEqual(shownBy('/page/Handbook/Rolling%20back#s/%C3%BCber-stra%C3%9Fe'), { section: 'über-straße' });
  assert.deepEqual(shownBy('/page/Handbook/Rolling%20back#s/notes-2'), { section: 'notes-2' });
  // What could be no heading's slug shows the article at its top.
  for (const after of ['s/', 's', 's/a/b', 's/-a', 's/A', 's/a%20b', 'section/a']) assert.deepEqual(shownBy(`/page/Which%20linker#${after}`), {}, after);
  // Said of anything but a topic, it is no heading.
  assert.equal(addressOf({ kind: 'channel', id: 'general' }, undefined, { section: 'a' }), '/channels/general');
});

test('a page of a project is a tab of its own, run, at `/<project>/run/<path>`, and its file is the file of the same path', () => {
  const page: Tab = { kind: 'livepage', project: 'shop', path: 'web/index.html' };
  assert.equal(tabKey(page), 'livepage:shop:web/index.html');
  assert.equal(addressOf(page), '/shop/run/web/index.html');
  assert.deepEqual(tabAt('/shop/run/web/index.html'), { tab: page, shown: {} });
  assert.equal(tabAt('/shop/run'), null, 'a page is a file of the project');
  assert.equal(keptAs(page), '/livepage/shop/web/index.html');
  assert.deepEqual(fromKept('#/livepage/shop/web/index.html'), page);
  // As it was kept before the word was a page's alone (card 734): read as the page run live, and kept again as one.
  assert.deepEqual(fromKept('/page/shop/web/index.html'), page);
  assert.equal(keptAs(fromKept('/page/shop/web/index.html')!), '/livepage/shop/web/index.html');
  // A table called as the word is said under `tables/`.
  assert.equal(addressOf({ kind: 'table', project: 'shop', name: 'run' }), '/shop/tables/run');
  // Pressed, a file that is a page opens as the page; anything else as what it is.
  assert.deepEqual(asOpened({ kind: 'file', project: 'shop', path: 'web/index.html' }), page);
  assert.deepEqual(asOpened({ kind: 'file', project: 'shop', path: 'web/Old.HTM' }), { kind: 'livepage', project: 'shop', path: 'web/Old.HTM' });
  assert.deepEqual(asOpened({ kind: 'file', project: 'shop', path: 'web/main.js' }), { kind: 'file', project: 'shop', path: 'web/main.js' });
  assert.equal(isPage('a/b.html'), true);
  assert.equal(isPage('a/b.html.md'), false);
});

test('a link to a project’s page, as its file, as the page run or as its served address, opens the page run', () => {
  const here = { origin: 'http://127.0.0.1:7700' };
  const page = { tab: { kind: 'livepage', project: 'shop', path: 'web/index.html' }, shown: {} };
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/shop/repo/web/index.html', here), page);
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/shop/run/web/index.html', here), page);
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/pages/shop/web/index.html', here), page);
  assert.equal(thingOfLink('http://127.0.0.1:7700/pages/in/abc/web/index.html', here), null, 'a way in is the daemon’s');
  assert.deepEqual(thingOfLink('http://127.0.0.1:7700/shop/repo/web/main.js', here), { tab: { kind: 'file', project: 'shop', path: 'web/main.js' }, shown: {} });
});
