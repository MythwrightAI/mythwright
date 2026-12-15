import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { completePage, libraryAddress, libraryChosen, libraryLineOf, libraryLinkOf, linkAddressOf, linkWords, pageAddress, pageLinkOf, pagesOffered, pageTyping, writtenLink } from './pagelinks.ts';
import { isBoxLanguage } from './boxes.ts';
import { read, spans } from './prose.ts';
import { opened } from './tabsblock.ts';
import type { Span } from './prose.ts';
import type { TopicLine } from './topicpage.ts';
import { treeOfLines } from './wikipage.ts';

const table = JSON.parse(readFileSync(new URL('./linkcases.json', import.meta.url), 'utf8')) as { cases: [string, [string, number | null][]][]; addresses: [string, string][] };

/** The links of some spans, in the order written. */
function pagesIn(spans: Span[], found: [string, number | null][]): void {
  for (const span of spans) {
    if (span.is === 'page') found.push([span.topic, span.reply]);
    if ('inside' in span) pagesIn(span.inside, found);
  }
}

test('the pages a text links to are read case for case as the daemon reads them', () => {
  for (const [text, wanted] of table.cases) {
    const found: [string, number | null][] = [];
    // A tabs block's blocks are the page's (`tabsblock.ts`).
    for (const block of opened(read(text))) {
      if (block.is === 'list') block.items.forEach((item) => pagesIn(item.spans, found));
      else if (block.is === 'table') [...block.head, ...block.rows.flat()].forEach((cell) => pagesIn(cell, found));
      else if ('spans' in block) pagesIn(block.spans, found);
      // A box's lines are drawn as lines of words are (`views/boxes.tsx`).
      else if (block.is === 'code' && isBoxLanguage(block.lang)) block.text.split('\n').forEach((line) => pagesIn(spans(line), found));
    }
    const once = found.filter((link, at) => found.findIndex((other) => other[0] === link[0] && other[1] === link[1]) === at);
    assert.deepEqual(once, wanted, text);
  }
});

test('a link is to a page by its id, and to a reply by its number', () => {
  assert.deepEqual(pageLinkOf('topic:@-topics-49'), { topic: '@-topics-49', reply: null });
  assert.deepEqual(pageLinkOf('topic:@-topics-49#817039'), { topic: '@-topics-49', reply: 817039 });
  assert.equal(pageLinkOf('topic:a/b'), null);
  assert.equal(pageLinkOf('https://example.org'), null);
  assert.equal(writtenLink('Chytrid fungus', '@-topics-49'), '[Chytrid fungus](topic:@-topics-49)');
  assert.equal(writtenLink('Ada', '@-topics-1', 12), '[Ada](topic:@-topics-1#12)');
});

test('a link to any id is written so that it reads back as that id, as the daemon writes it', () => {
  for (const [id, address] of table.addresses) {
    assert.equal(pageAddress(id), address, id);
    assert.deepEqual(pageLinkOf(address), { topic: id, reply: null }, address);
    assert.deepEqual(pageLinkOf(`${address}#7`), { topic: id, reply: 7 }, address);
  }
});

test('a link names a librarys document by its id, the parts of its place parted by colons', () => {
  assert.deepEqual(pageLinkOf('topic:shop-docs:guides:install'), { topic: 'shop-docs:guides:install', reply: null });
  assert.equal(writtenLink('Installing it', 'shop-docs:guides:install'), '[Installing it](topic:shop-docs:guides:install)');
  const [block] = read('see [how](topic:shop-docs:howto#3) now');
  assert.deepEqual(block, { is: 'text', spans: [{ is: 'text', text: 'see ' }, { is: 'page', topic: 'shop-docs:howto', reply: 3, inside: [{ is: 'text', text: 'how' }] }, { is: 'text', text: ' now' }] });
});

test('a title is written as a link with no brackets to end its words early', () => {
  assert.equal(linkWords('Arrays [and] slices'), 'Arrays (and) slices');
  assert.equal(linkWords('  two\nlines '), 'two lines');
});

test('an address that begins as a page and names none is left as it was written', () => {
  const [block] = read('see [this](topic:a/b) now');
  assert.deepEqual(block, { is: 'text', spans: [{ is: 'text', text: 'see [this](topic:a/b) now' }] });
});

test('typing two brackets offers pages, and the one chosen is written as a link', () => {
  assert.deepEqual(pageTyping('see [[chy', 9), { from: 4, typed: 'chy' });
  assert.equal(pageTyping('see [chy', 8), null);
  assert.equal(pageTyping('see [[a]] b', 11), null);
  const done = completePage('see [[chy and', 9, 4, { id: '@-topics-49', title: 'Chytrid fungus' });
  assert.deepEqual(done, { text: 'see [Chytrid fungus](topic:@-topics-49) and', caret: 39 });
  assert.equal(completePage('[[chy]] x', 5, 0, { id: '@-topics-49', title: 'Chytrid fungus' }).text, '[Chytrid fungus](topic:@-topics-49) x', 'what closed it goes');
});

const line = (id: string, title: string, parent: string | null = null): TopicLine => ({ id, number: 0, title, status: null, summary: null, workspace: 'w', project: null, parent, icon: null, position: 0, replies: 0, created: 0, updated: 0 });

test('the pages offered are those whose title starts with what was typed, then those holding it, each with its wiki', () => {
  const lines = [line('a', 'Amphibians'), line('f', 'Chytrid fungus', 'a'), line('d', 'Frog decline', 'a'), line('x', 'Fungi')];
  const offered = (typed: string, except: string | null = null) => pagesOffered(lines, treeOfLines(lines), typed, except).map((one) => [one.page.title, one.wiki]);
  assert.deepEqual(offered('fung'), [['Fungi', null], ['Chytrid fungus', 'Amphibians']]);
  assert.deepEqual(offered('FROG'), [['Frog decline', 'Amphibians']]);
  assert.deepEqual(offered('', 'a').map(([title]) => title), ['Chytrid fungus', 'Frog decline', 'Fungi'], 'not the page being written');
});

const libraries = JSON.parse(readFileSync(new URL('./librarylinkcases.json', import.meta.url), 'utf8')) as {
  links: [string, string | null, string | null][];
  chosen: [string[], string | null][];
  addresses: [string, string, string[], string][];
};

test('a link to a library names its project and its name where it says one, case for case with the daemon', () => {
  for (const [said, project, name] of libraries.links) assert.deepEqual(libraryLinkOf(said), project === null ? null : { project, name }, said);
  for (const [names, chosen] of libraries.chosen) assert.equal(libraryChosen(names), chosen, names.join(','));
  for (const [project, name, names, address] of libraries.addresses) assert.equal(libraryAddress(project, name, names), address);
});

test('a link to a library is read among the words as one, and an address that names none is left as written', () => {
  assert.deepEqual(spans('See [the handbook](library:shop) now.'), [
    { is: 'text', text: 'See ' },
    { is: 'library', project: 'shop', name: null, inside: [{ is: 'text', text: 'the handbook' }] },
    { is: 'text', text: ' now.' },
  ]);
  assert.deepEqual(spans('[guides](library:shop/guides)')[0], { is: 'library', project: 'shop', name: 'guides', inside: [{ is: 'text', text: 'guides' }] });
  assert.deepEqual(spans('[x](library:shop docs)'), [{ is: 'text', text: '[x](library:shop docs)' }]);
});

test('a link to a library leads to the line of the library read, and a library chosen as a link is written by its project', () => {
  const line = (id: string, project: string, library: string) => ({ id, kind: 'library' as const, project, library });
  const lines = [line('shop-docs', 'shop', 'docs'), line('shop-guides', 'shop', 'guides'), line('till-notes', 'till', 'notes')];
  assert.equal(libraryLineOf(lines, { project: 'shop', name: null })?.id, 'shop-docs');
  assert.equal(libraryLineOf(lines, { project: 'shop', name: 'guides' })?.id, 'shop-guides');
  assert.equal(libraryLineOf(lines, { project: 'till', name: null })?.id, 'till-notes');
  assert.equal(libraryLineOf(lines, { project: 'gone', name: null }), null);
  assert.equal(linkAddressOf(lines[0]!, lines), 'library:shop');
  assert.equal(linkAddressOf(lines[1]!, lines), 'library:shop/guides');
  assert.equal(linkAddressOf({ id: '@-topics-4', project: null }, lines), 'topic:@-topics-4');
  const typed = completePage('See [[Shop', 10, 4, { id: 'till-notes', title: 'Till Notes', kind: 'library', project: 'till', library: 'notes' }, lines);
  assert.equal(typed.text, 'See [Till Notes](library:till)');
});
