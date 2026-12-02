import assert from 'node:assert/strict';
import { test } from 'node:test';
import { heard, joined, keyOf, offered, pagedOf, queryOf, tableSaid, tableTabOf, whereOf } from './histories.ts';
import type { HistoryLine } from './histories.ts';

const line = (over: Partial<HistoryLine>): HistoryLine => ({
  seq: 1,
  ts: 1000,
  record: 'shop-1',
  title: null,
  project: 'shop',
  table: 'board',
  table_title: null,
  thing: 'cards',
  change: 'made',
  path: null,
  topic: 'board.item.created',
  actor: 'user:ann',
  who: 'Ann',
  said: 'Ann added it',
  ...over,
});

test('the page s choice asks for everything, the one project, or the workspace, and nothing while it is not known', () => {
  assert.equal(whereOf({ kind: 'waiting' }), null);
  assert.deepEqual(whereOf({ kind: 'everything' }), {});
  assert.deepEqual(whereOf({ kind: 'projects', projects: ['shop', 'mill'], space: 'front', project: null }), { workspace: 'front' });
  assert.deepEqual(whereOf({ kind: 'projects', projects: ['shop', 'mill'], space: 'front', project: 'shop' }), { project: 'shop' });
});

test('what is asked says only what holds anything, in a fixed order, words trimmed', () => {
  assert.equal(queryOf({}, {}), '');
  assert.equal(queryOf({ workspace: 'front' }, { by: 'agent:builder', kind: 'cards', words: '  tea pot ' }, '5.2.shop-1', 50), '?workspace=front&by=agent%3Abuilder&kind=cards&q=tea%20pot&before=5.2.shop-1&limit=50');
  assert.equal(queryOf({ project: 'shop' }, { words: '   ' }, null), '?project=shop');
});

test('a window read anew goes over what was kept, each line once, newest first', () => {
  const kept = [line({ seq: 5, ts: 50 }), line({ seq: 3, ts: 30, record: 'mill-1' }), line({ seq: 1, ts: 10 })];
  const fresh = [line({ seq: 7, ts: 70 }), line({ seq: 5, ts: 50 })];
  assert.deepEqual(joined(fresh, kept).map(keyOf), ['shop-1#7', 'shop-1#5', 'mill-1#3', 'shop-1#1']);
  const together = [line({ seq: 4, ts: 40, record: 'mill-2' }), line({ seq: 4, ts: 40, record: 'shop-2' })];
  assert.deepEqual(joined(together, []).map(keyOf), ['shop-2#4', 'mill-2#4'], 'one event, two records: by record, as the daemon orders them');
});

test('a line of a record s history of a project shown, or of a page, is heard, and nothing else', () => {
  const said = (project: string, topic = 'collection.history') => ({ topic, data: { project } });
  assert.ok(heard(said('shop'), ['shop']));
  assert.ok(heard(said('@'), ['shop']), 'a page may be in the workspace');
  assert.ok(!heard(said('mill'), ['shop']));
  assert.ok(heard(said('mill'), null), 'everything');
  assert.ok(!heard(said('shop', 'board.item.moved'), null), 'the line, not what it is of');
});

test('a line opens its card on its board, its page, its document and its row over its table', () => {
  assert.deepEqual(pagedOf(line({})), { tab: { kind: 'board', project: 'shop' }, card: 'shop-1' });
  assert.deepEqual(pagedOf(line({ project: '@', table: 'topics', thing: 'pages', record: '@-topics-3' })), { tab: { kind: 'topic', id: '@-topics-3' } });
  assert.equal(pagedOf(line({ project: '@', table: 'categories', thing: 'pages' })), null);
  assert.deepEqual(pagedOf(line({ table: 'docs', thing: 'documents', record: 'shop-docs:guide', path: 'docs/guide.md' })), { tab: { kind: 'file', project: 'shop', path: 'docs/guide.md' } });
  assert.equal(pagedOf(line({ table: 'docs', thing: 'documents', path: null })), null);
  assert.deepEqual(pagedOf(line({ table: 'stages', thing: 'settings', record: 'shop-stages-2' })), { tab: { kind: 'table', project: 'shop', name: 'stages' }, row: 'shop-stages-2' });
});

test('a line s table opens as a board, a library or a table, and is called as people know it', () => {
  assert.deepEqual(tableTabOf(line({})), { kind: 'board', project: 'shop' });
  assert.deepEqual(tableTabOf(line({ table: 'docs', thing: 'documents' })), { kind: 'library', project: 'shop', name: 'docs' });
  assert.deepEqual(tableTabOf(line({ table: 'notes', thing: 'rows' })), { kind: 'table', project: 'shop', name: 'notes' });
  assert.equal(tableTabOf(line({ project: '@', table: 'topics', thing: 'pages' })), null);
  assert.equal(tableSaid(line({})), 'Board');
  assert.equal(tableSaid(line({ table: 'kinds', table_title: 'Kinds', thing: 'settings' })), 'Kinds');
  assert.equal(tableSaid(line({ table: 'notes', thing: 'rows' })), 'notes');
  assert.equal(tableSaid(line({ project: '@', table: 'topics', thing: 'pages' })), 'Pages');
});

test('who is offered is whoever asks first, then people, agents and the bot, each once by name', () => {
  const people = [
    { actor: 'user:b', name: 'Bea' },
    { actor: 'user:me', name: 'Ada' },
    { actor: 'user:a', name: 'Al' },
  ];
  assert.deepEqual(offered('user:me', people, ['worker', 'architect'], 'conductor'), [
    { actor: 'user:me', name: 'Me' },
    { actor: 'user:a', name: 'Al' },
    { actor: 'user:b', name: 'Bea' },
    { actor: 'agent:architect', name: 'architect' },
    { actor: 'agent:worker', name: 'worker' },
    { actor: 'system', name: 'conductor' },
  ]);
});
