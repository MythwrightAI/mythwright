import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { EMBED_HEIGHT, heightOf, keptAs, LEAST, linesOf, MOST, pageOfLink, redraws, RENEW_BEFORE, renewIn, servedAt } from './livepage.ts';
import { spans } from './prose.ts';

const origin = 'http://127.0.0.1:7700';
const nowhere = { project: null, document: null };

test('a link names a page of a project as its file, as the page run, or as its served address, whole or from the top', () => {
  const page = { project: 'shop', path: 'web/index.html', height: null };
  for (const href of ['/shop/repo/web/index.html', '/shop/run/web/index.html', '/pages/shop/web/index.html', `${origin}/shop/repo/web/index.html`, '<http://127.0.0.1:7700/shop/run/web/index.html>']) {
    assert.deepEqual(pageOfLink(href, nowhere, origin), page, href);
  }
  assert.deepEqual(pageOfLink('/shop/run/web/index.html?h=480', nowhere, origin), { ...page, height: 480 });
  // Anything else names none.
  for (const href of ['/shop/repo/web/main.js', '/shop/board', 'https://example.com/shop/repo/web/index.html', 'http://127.0.0.1:7760/shop/repo/web/index.html', '#top', '/pages/in/abc/web/index.html', 'web/index.html', 'topic:@-topics-3']) {
    assert.equal(pageOfLink(href, nowhere, origin), null, href);
  }
});

test('in a document a link from where it is names a page of its project, and from the top of the project in other words of it', () => {
  const doc = { project: 'bf', document: 'docs/writeup.md' };
  assert.deepEqual(pageOfLink('../web/index.html', doc, origin), { project: 'bf', path: 'web/index.html', height: null });
  assert.deepEqual(pageOfLink('./sim.html?h=300', doc, origin), { project: 'bf', path: 'docs/sim.html', height: 300 });
  assert.equal(pageOfLink('../../web/index.html', doc, origin), null, 'not past the project');
  assert.equal(pageOfLink('../notes.md', doc, origin), null, 'not a page');
  assert.deepEqual(pageOfLink('web/index.html', { project: 'bf', document: null }, origin), { project: 'bf', path: 'web/index.html', height: null });
});

test('how tall a link asks its page to be is held to what a page among words may be, and nothing where it says nothing that is a height', () => {
  assert.equal(heightOf('/a/run/b.html?h=480'), 480);
  assert.equal(heightOf('/a/run/b.html?x=1&h=20'), LEAST, 'a height is at least the least');
  assert.equal(heightOf('/a/run/b.html?h=9999'), MOST);
  assert.equal(heightOf('/a/run/b.html?h=tall'), null);
  assert.equal(heightOf('/a/run/b.html'), null);
  assert.equal(EMBED_HEIGHT, 640);
  assert.equal(keptAs('bf', 'web/index.html', 'topic:@-topics-80'), 'client.embed:topic:@-topics-80:bf:web/index.html');
  assert.equal(servedAt('my shop', 'web/a b.html'), '/pages/my%20shop/web/a%20b.html');
});

test('a page is drawn again when a file it may be made of changes in its project, and not for a document or what no page is served', () => {
  const changed = (path: string, project = 'bf') => ({ topic: 'project.file.changed', data: { project, path } });
  for (const path of ['web/index.html', 'sim/engine.js', 'sim/engine.mjs', 'web/style.css', 'sim/data/servers.json', 'art/mark.svg']) assert.equal(redraws(changed(path), 'bf'), true, path);
  for (const path of ['docs/writeup.md', 'node_modules/x/index.js', 'target/debug/a.js', '.git/HEAD', '.env', 'notes']) assert.equal(redraws(changed(path), 'bf'), false, path);
  assert.equal(redraws(changed('web/index.html', 'shop'), 'bf'), false, 'another project');
  assert.equal(redraws({ topic: 'project.rescanned', data: { project: 'bf' } }, 'bf'), true);
  assert.equal(redraws({ topic: 'record.updated', data: { project: 'bf', path: 'web/index.html' } }, 'bf'), false);
});

test('the folders no page is drawn again for are those the daemon never lists, word for word', () => {
  const rust = readFileSync(new URL('../../crates/kernel/src/walked.rs', import.meta.url), 'utf8');
  const listed = /IGNORED_DIRS: &\[&str\] = &\[([^\]]*)\]/.exec(rust)![1]!.match(/"([^"]+)"/g)!.map((word) => word.slice(1, -1));
  const mine = readFileSync(new URL('./livepage.ts', import.meta.url), 'utf8');
  const kept = /const NEVER = new Set\(\[([^\]]*)\]\)/.exec(mine)![1]!.match(/'([^']+)'/g)!.map((word) => word.slice(1, -1));
  assert.deepEqual(kept, listed);
});

test('a line of words that is nothing but a link to a page is taken out as the page, and a link in a sentence stays in its words', () => {
  const pageOf = (href: string) => pageOfLink(href, nowhere, origin);
  const pieces = linesOf(spans('It ran like this:\n\n[The simulator](/sim/run/web/index.html?h=300)  \n\nOr [open it](/sim/repo/web/index.html) in a tab.'), pageOf);
  assert.equal(pieces.length, 3);
  assert.deepEqual(pieces[1], { page: { project: 'sim', path: 'web/index.html', height: 300 } });
  assert.deepEqual(pieces[0], { words: [{ is: 'text', text: 'It ran like this:' }] }, 'less the blank line before the page');
  const after = pieces[2]!;
  assert.ok('words' in after && after.words.some((span) => span.is === 'link'), 'the link in a sentence is still a link');
  // Words with no such line are as they were.
  const plain = spans('See [the simulator](/sim/run/web/index.html) here.\nAnd [elsewhere](https://example.com).');
  assert.deepEqual(linesOf(plain, pageOf), [{ words: plain }]);
  assert.deepEqual(linesOf(spans('[the docs](https://example.com/a)'), pageOf), [{ words: spans('[the docs](https://example.com/a)') }]);
});

test('a page asks for a new way in before its own runs out, past half of it, and at once where it has run out', () => {
  assert.equal(RENEW_BEFORE, 300_000);
  const hour = 60 * 60 * 1000;
  const cases: [string, number, number | null][] = [
    ['an hour: five minutes before it runs out', hour, hour - 300_000],
    ['half an hour left (asked again a while on): five minutes before', hour / 2, hour / 2 - 300_000],
    ['eight seconds (a factory told so): two before, past half', 8000, 6000],
    ['four minutes: a minute before', 240_000, 180_000],
    ['a moment', 1, 1],
    ['run out already: at once', 0, 0],
    ['past it: at once', -500, 0],
    ['nothing said of when', Number.NaN, null],
  ];
  for (const [said, left, wanted] of cases) {
    assert.equal(renewIn(left), wanted, said);
    // What is left when it asks is less than half, so that the daemon gives a new one.
    if (wanted !== null && left > 0) assert.ok(left - wanted < left / 2 + 1, said);
  }
});
