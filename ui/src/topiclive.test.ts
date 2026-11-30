import assert from 'node:assert/strict';
import { test } from 'node:test';
import { INKS } from './inks.ts';
import { facesOf, initialsOf, inkFor, inksOf, leads, presentOf, withHere } from './topiclive.ts';

const called = (by: string) => { const name = by.split(':')[1]!; return name[0]!.toUpperCase() + name.slice(1); };
const here = (client: string, by: string, more: Record<string, unknown> = {}) => presentOf({ client, by, name: called(by), version: 0, writes: true, ...more })!;

test('a page here is read from what the daemon said, and nothing of what it did not', () => {
  assert.deepEqual(presentOf({ client: 'c-1', by: 'user:ada', name: 'Ada', field: 'body', anchor: 2, head: 5, version: 7, writes: true }), {
    client: 'c-1', by: 'user:ada', name: 'Ada', field: 'body', anchor: 2, head: 5, version: 7, agent: false, writes: true,
  });
  assert.equal(presentOf({ by: 'user:ada' }), null, 'no page');
  assert.equal(presentOf(null), null);
  assert.equal(presentOf({ client: 'c', by: 'user:x' })!.name, 'user:x', 'called by who they are where they have no name');
});

test('a page heard again is in its own place, and one gone is gone', () => {
  const one = [here('c-2', 'user:nell'), here('c-1', 'user:ada')].reduce((all, said) => withHere(all, said, false), [] as ReturnType<typeof here>[]);
  assert.deepEqual(one.map((page) => page.client), ['c-1', 'c-2']);
  const moved = withHere(one, here('c-2', 'user:nell', { field: 'body', head: 3 }), false);
  assert.equal(moved.length, 2);
  assert.equal(moved.find((page) => page.client === 'c-2')!.head, 3);
  assert.deepEqual(withHere(moved, here('c-1', 'user:ada'), true).map((page) => page.client), ['c-2']);
});

test('somebody is drawn in one colour of the palette, the same on every page', () => {
  assert.ok(INKS.includes(inkFor('user:ada')));
  assert.equal(inkFor('user:ada'), inkFor('user:ada'));
  assert.ok(new Set(['user:ada', 'user:nell', 'user:grace', 'user:mira', 'user:tom'].map(inkFor)).size > 1, 'not everybody in one');
});

test('one page of those that may write saves: the first by name, the same on every page', () => {
  const all = [here('c-b', 'user:nell'), here('c-a', 'user:ada'), here('c-0', 'user:reader', { writes: false }), here('c-00', 'agent:bot', { agent: true })];
  assert.equal(leads(all, 'c-a', true), true);
  assert.equal(leads(all, 'c-b', true), false);
  assert.equal(leads(all, 'c-0', false), false, 'whoever only reads never saves');
  assert.equal(leads([], 'c-z', true), true, 'alone, it saves, though it was not heard yet');
  assert.equal(leads([here('c-a', 'user:ada')], 'c-0', true), true, 'not heard yet, it still counts');
});

test('the faces are everybody else, once each, saying whether they are editing and where', () => {
  const all = [here('c-1', 'user:ada'), here('c-2', 'user:nell'), here('c-3', 'user:nell', { field: 'summary' }), here('c-4', 'agent:scribe', { agent: true, field: 'body' })];
  const faces = facesOf(all, 'c-1', 'user:ada');
  assert.deepEqual(faces.map((face) => face.said), ['Nell, editing the summary', 'Scribe (an agent), editing the article']);
  assert.equal(faces[0]!.ink, inksOf(['user:ada', 'user:nell', 'agent:scribe']).get('user:nell'));
  assert.deepEqual(facesOf([here('c-2', 'user:nell')], 'c-1', 'user:ada').map((face) => face.said), ['Nell, viewing']);
});

test('a face says the first letters of the first two names', () => {
  assert.equal(initialsOf('Ada Lovelace'), 'AL');
  assert.equal(initialsOf('Nell'), 'NE');
  assert.equal(initialsOf(''), '?');
});

test('the people on a page are drawn in colours told apart, alike on every page', () => {
  const some = ['user:ada', 'user:nell', 'user:grace', 'user:mira'];
  const inks = inksOf(some);
  assert.equal(new Set(inks.values()).size, 4, 'four people, four colours');
  assert.deepEqual([...inksOf([...some].reverse()).entries()].sort(), [...inks.entries()].sort(), 'in whatever order they are told');
  assert.equal(inksOf(['user:ada']).get('user:ada'), inkFor('user:ada'), 'alone, its own');
  const many = inksOf(Array.from({ length: 12 }, (_, at) => `user:${at}`));
  assert.equal(new Set(many.values()).size, INKS.length, 'more people than colours: every colour is used');
});
