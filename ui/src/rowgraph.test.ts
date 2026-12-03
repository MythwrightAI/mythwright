import assert from 'node:assert/strict';
import { test } from 'node:test';
import { besideId, rowGraph } from './rowgraph.ts';
import type { Field, Named, Row } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const row = (id: string, data: Record<string, unknown>): Row => ({ id, number: 0, data, position: 0, created: 0, updated: 0 });

const cards: Field[] = [field('title', 'text'), field('status', 'choice', ['todo', 'doing', 'done']), field('waits', 'records', ['board']), field('docs', 'records', ['docs'])];
const docs: Named = { docs: { fields: [field('title', 'text')], rows: [row('d1', { title: 'Plan' })] } };

test('each row is a thing, and a row naming another row of its table links the two', () => {
  const made = rowGraph({ table: 'board', rows: [row('a', { title: 'A', waits: ['b'] }), row('b', { title: 'B' })], fields: cards, named: {} });
  assert.deepEqual(
    made.read.nodes.map((one) => [one.id, one.title]),
    [
      ['a', 'A'],
      ['b', 'B'],
    ],
  );
  assert.deepEqual(made.read.edges, [{ from: 'a', to: 'b', via: 'waits' }]);
  assert.deepEqual(made.legend, [{ kind: 'record', words: 'Rows', count: 2 }]);
});

test('a row the view does not show is drawn by none, nor is a link to it', () => {
  const made = rowGraph({ table: 'board', rows: [row('a', { title: 'A', waits: ['b', 'a'] })], fields: cards, named: {} });
  assert.equal(made.read.nodes.length, 1);
  assert.deepEqual(made.read.edges, []);
});

test('what another table holds is drawn once beside the rows that name it, in a colour of its table', () => {
  const made = rowGraph({
    table: 'board',
    rows: [row('a', { title: 'A', docs: ['d1'] }), row('b', { title: 'B', docs: ['d1', 'gone'] })],
    fields: cards,
    named: docs,
    called: (of) => (of === 'docs' ? 'Documents' : of),
  });
  const beside = besideId('docs', 'd1');
  assert.deepEqual(
    made.read.nodes.map((one) => [one.id, one.kind, one.title]),
    [
      ['a', 'record', 'A'],
      ['b', 'record', 'B'],
      [beside, 'topic', 'Plan'],
    ],
  );
  assert.deepEqual(
    made.read.edges.map((one) => [one.from, one.to]),
    [
      ['a', beside],
      ['b', beside],
    ],
  );
  assert.deepEqual(made.things.get(beside), { of: 'docs', id: 'd1' });
  assert.deepEqual(
    made.legend.map((one) => [one.words, one.count]),
    [
      ['Rows', 2],
      ['Documents', 1],
    ],
  );
});

test('rows gathered by a choice are each in the colour of its group, in the order the choice offers them', () => {
  const made = rowGraph({
    table: 'board',
    rows: [row('a', { title: 'A', status: 'done' }), row('b', { title: 'B', status: 'todo' }), row('c', { title: 'C' })],
    fields: cards,
    named: {},
    group: cards[1],
    say: (_, thing) => thing.toUpperCase(),
  });
  assert.deepEqual(
    made.read.nodes.map((one) => [one.id, one.kind]),
    [
      ['a', 'card'],
      ['b', 'record'],
      ['c', 'document'],
    ],
  );
  assert.deepEqual(
    made.legend.map((one) => [one.kind, one.words, one.count]),
    [
      ['record', 'TODO', 1],
      ['card', 'DONE', 1],
      ['document', 'No status', 1],
    ],
  );
});

test('a field and its reverse say one link between two rows, drawn once', () => {
  const fields = [...cards, field('blocking', 'records', ['board'])];
  const made = rowGraph({ table: 'board', rows: [row('a', { title: 'A', waits: ['b'] }), row('b', { title: 'B', blocking: ['a'] })], fields, named: {} });
  assert.deepEqual(made.read.edges, [{ from: 'a', to: 'b', via: 'waits' }]);
});
