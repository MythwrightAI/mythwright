import assert from 'node:assert/strict';
import { test } from 'node:test';
import { apply, checked, keysOf, laidOut, linksAlone, seenOf, sentAs, whatIs } from './outline.ts';
import type { Outline } from './outline.ts';
import { channelOffers, drawnLinks, linkedBy, linkKey, offered, OFFERED, pageOffers, whereIs } from './outlinelinks.ts';
import { narrowed, ofProject, projectItem } from './panelsought.ts';

const kept = (said: unknown): Outline => {
  const read = checked(said);
  if ('wrong' in read) throw new Error(read.wrong);
  return read.outline;
};

const channels = [
  { id: 'ch-design', name: 'design' },
  { id: 'ch-secret', name: 'ch-secret', title: 'Pricing', kept: true },
  { id: 'ch-old', name: 'old', archived: { at: 1 } },
  { id: 'ch-talk', name: 'ch-talk', title: 'Ada, Grace', kept: true, conversation: true },
];
const pages = [
  { id: 'factory-topics-1', title: 'Style guide', icon: '🎨' },
  { id: 'factory-topics-2', title: '' },
  { id: 'shop-docs-1', title: 'Readme', kind: 'document' },
];

test('a link names what it links to by its key, and nothing else is one', () => {
  assert.deepEqual(linkedBy('link:channel:ch-design'), { kind: 'channel', id: 'ch-design' });
  assert.deepEqual(linkedBy('link:page:factory-topics-1'), { kind: 'page', id: 'factory-topics-1' });
  for (const key of ['board', 'table:runs', 'link:channel:', 'link:card:shop-1']) assert.equal(linkedBy(key), null, key);
  assert.equal(linkKey({ kind: 'page', id: 'factory-topics-1' }), 'link:page:factory-topics-1');
  assert.equal(whatIs('link:channel:ch-design'), 'Link · channel');
});

test('a link is drawn by what it links to as the page has it, and one archived, gone or a conversation is passed over and kept', () => {
  const keys = ['board', 'link:channel:ch-secret', 'link:page:factory-topics-2', 'link:channel:ch-old', 'link:channel:ch-gone', 'link:channel:ch-talk', 'link:page:shop-docs-1', 'link:channel:ch-design', 'link:page:factory-topics-1'];
  assert.deepEqual(drawnLinks(keys, channels, pages), [
    { key: 'link:channel:ch-secret', linked: { kind: 'channel', id: 'ch-secret' }, label: 'Pricing', kept: true },
    { key: 'link:page:factory-topics-2', linked: { kind: 'page', id: 'factory-topics-2' }, label: 'Untitled', icon: null },
    { key: 'link:channel:ch-design', linked: { kind: 'channel', id: 'ch-design' }, label: '#design', kept: false },
    { key: 'link:page:factory-topics-1', linked: { kind: 'page', id: 'factory-topics-1' }, label: 'Style guide', icon: '🎨' },
  ]);
});

test('a link is laid out where its outline put it, in a folder like anything else, and is never seen at the top unnamed', () => {
  const outline = kept({ items: [{ thing: 'board' }, { folder: 'f1', name: 'Elsewhere', items: [{ thing: 'link:channel:ch-design' }, { thing: 'link:channel:ch-old' }] }] });
  const links = drawnLinks(['board', 'link:channel:ch-design', 'link:channel:ch-old'], channels, pages).map((one) => one.key);
  const listed = keysOf({ board: true, tables: [], libraries: [], mockups: [], environments: false, pipelines: false, blueprints: false, git: false, repo: true, links });
  assert.deepEqual(listed, ['board', 'repo', 'link:channel:ch-design']);
  assert.deepEqual(laidOut(listed, outline), [{ thing: 'board' }, { folder: 'f1', name: 'Elsewhere', items: [{ thing: 'link:channel:ch-design' }] }, { thing: 'repo' }]);
  assert.deepEqual(seenOf(listed, outline), ['repo'], 'a link is in the outline, so it is never sent as seen');
});

test('the panel box finds a link by what it links to is called, and holds its folder open for it', () => {
  const outline = kept({ items: [{ folder: 'f1', name: 'Elsewhere', items: [{ thing: 'link:channel:ch-design' }] }] });
  const item = projectItem({ id: 'shop', name: 'Shop', board: false, tables: [], libraries: [], mockups: [], files: null, outline, links: [{ key: 'link:channel:ch-design', label: '#design' }] });
  const found = narrowed([item], 'design');
  assert.ok(found?.shown.has(ofProject.thing('shop', 'link:channel:ch-design')));
  assert.ok(found?.held.has(ofProject.folder('shop', 'f1')));
});

test('the picker offers what may be linked by what was typed, what is linked already left out, those beginning with it first', () => {
  const offers = channelOffers([...channels, { id: 'ch-designers', name: 'designers' }, { id: 'ch-web', name: 'web-design' }]);
  assert.deepEqual(
    offers.map((one) => one.label),
    ['#design', '#designers', 'Pricing', '#web-design'],
    'neither an archived channel nor a conversation is offered',
  );
  assert.deepEqual(
    offered(offers, 'DESIGN', ['link:channel:ch-designers']).map((one) => one.label),
    ['#design', '#web-design'],
  );
  assert.deepEqual(
    offered(offers, 'pric', []).map((one) => one.linked),
    [{ kind: 'channel', id: 'ch-secret' }],
  );
  assert.deepEqual(
    pageOffers(pages).map((one) => one.label),
    ['Style guide', 'Untitled'],
    "a library's page is its project's, and is not offered",
  );
  const many = channelOffers(Array.from({ length: 30 }, (_, n) => ({ id: `ch-${n}`, name: `room-${n}` })));
  assert.equal(offered(many, '', []).length, OFFERED);
});

test('where a link stood is the folder it was in and what was drawn after it, so that Undo puts it back there', () => {
  const laid = laidOut(['board', 'repo', 'link:channel:ch-design', 'link:page:factory-topics-1'], kept({ items: [{ thing: 'link:page:factory-topics-1' }, { folder: 'f1', name: 'Elsewhere', items: [{ thing: 'link:channel:ch-design' }, { folder: 'f2', name: 'More' }] }] }));
  assert.deepEqual(whereIs(laid, 'link:channel:ch-design'), { into: 'f1', before: 'f2' });
  assert.deepEqual(whereIs(laid, 'link:page:factory-topics-1'), { into: null, before: 'f1' });
  assert.deepEqual(whereIs(laid, 'repo'), { into: null, before: null });
  assert.equal(whereIs(laid, 'link:channel:ch-gone'), null);
});

const usual = { board: true, tables: ['notes'], libraries: [], mockups: [], environments: true, pipelines: false, blueprints: false, git: true, repo: true };

test('in the usual order every line that unfolds comes first and a link that unfolds into nothing last, the links each in its outline order', () => {
  const links = ['link:channel:ch-design', 'link:page:wiki', 'link:page:leaf'];
  const listed = keysOf({ ...usual, links, leaves: ['link:channel:ch-design', 'link:page:leaf'] });
  assert.deepEqual(listed, ['board', 'table:notes', 'environments', 'git', 'repo', 'link:page:wiki', 'link:channel:ch-design', 'link:page:leaf']);
  // Linked from the command line, the outline names the links alone: nobody placed anything, and it is drawn in that order.
  const linked = kept({ items: links.map((thing) => ({ thing })) });
  assert.ok(linksAlone(linked));
  assert.deepEqual(laidOut(listed, linked), listed.map((thing) => ({ thing })));
});

test('an order a person placed is drawn exactly as placed, a leaf where it was put', () => {
  const listed = keysOf({ ...usual, links: ['link:page:leaf'], leaves: ['link:page:leaf'] });
  const placed = kept({ items: [{ thing: 'link:page:leaf' }, { thing: 'board' }] });
  assert.ok(!linksAlone(placed));
  assert.deepEqual(
    laidOut(listed, placed).map((one) => ('thing' in one ? one.thing : one.folder)),
    ['link:page:leaf', 'board', 'table:notes', 'environments', 'git', 'repo'],
  );
  assert.ok(!linksAlone(kept({ items: [{ thing: 'link:page:leaf', name: 'Called' }] })), 'a link shown as something else is no link alone');
  assert.ok(!linksAlone(kept({ items: [{ folder: 'f1', name: 'Docs', items: [] }] })), 'a folder is placed');
});

test('where nothing is placed a link put at the top keeps it so, and any other change writes down what is drawn first, so nothing drawn moves', () => {
  const listed = keysOf({ ...usual, links: ['link:page:leaf', 'link:page:wiki'], leaves: ['link:page:leaf'] });
  // Linking at the top sends nothing seen: the outline still names links alone.
  const linking = sentAs(null, { op: 'put', node: 'link:page:leaf', into: null, before: null }, listed);
  assert.deepEqual(linking, [{ op: { op: 'put', node: 'link:page:leaf', into: null, before: null }, seen: [] }]);
  const now = kept({ items: [{ thing: 'link:page:leaf' }, { thing: 'link:page:wiki' }] });
  // A folder made: first the links put at the end in the order drawn, every other line seen; then the folder.
  const steps = sentAs(now, { op: 'make', name: 'Docs', into: null, before: null }, listed);
  assert.equal(steps.length, 2);
  let outline: Outline | null = now;
  for (const step of steps) {
    const came = apply(outline, step.op, step.seen);
    assert.ok(!('wrong' in came));
    outline = came.outline;
  }
  const things = (outline?.items ?? []).flatMap((node) => ('folder' in node ? [] : [node.thing]));
  assert.deepEqual(things, listed, 'what was drawn is what is kept, in its order');
  // Once placed, a change is sent as it always was.
  assert.deepEqual(sentAs(outline, { op: 'forget' }, listed), [{ op: { op: 'forget' }, seen: [] }]);
});
