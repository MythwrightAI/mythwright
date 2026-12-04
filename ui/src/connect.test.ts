import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cameFrom, connectOf, connectable, kindWords, offeredFiles, madeWords, proposedBy, readWords, stageWords } from './connect.ts';

test('a file is offered to connect by the end of its name', () => {
  for (const path of ['data/customers.csv', 'a.TSV', 'export.json', 'log.jsonl', 'x.ndjson']) assert.equal(connectable(path), true, path);
  for (const path of ['notes.md', 'picture.png', 'csv', '.csv', 'archive.csv.zip']) assert.equal(connectable(path), false, path);
});

test('each stage is said in words, a failure by its own sentence without the step it failed in', () => {
  const at = (stage: string, more = {}) => stageWords({ stage, error: null, table: 'clients', came: null, ...more });
  assert.equal(at('reading'), 'Reading the file');
  assert.equal(at('proposing'), 'Asking an agent for a contract');
  assert.equal(at('waiting'), 'Waits for you to approve it');
  assert.equal(at('loaded', { came: { added: 1204, refused_count: 3 } }), 'Made clients: 1,204 rows added, 3 values left out');
  assert.equal(at('loaded', { came: { added: 1 } }), 'Made clients: 1 row added');
  assert.equal(at('failed', { error: 'step rows failed: `data/c.csv` changed after it was read' }), 'It did not go on: data/c.csv changed after it was read');
  assert.equal(at('declined'), 'Declined: nothing was made');
});

test('what loading came to counts what it said it left out, else what it lists', () => {
  assert.equal(madeWords({ added: 3, refused: [{ row: 2 }] }), '3 rows added, 1 value left out');
  assert.equal(madeWords(null), '0 rows added');
});

test('a file read is said in a line, its separator where it is not a comma', () => {
  const columns = [{ name: 'a', filled: 1, distinct: 1, longest: 1, guess: { kind: 'text' } }];
  assert.equal(readWords({ path: 'p', format: 'csv', encoding: 'utf-8', separator: ';', rows: 4, columns }), 'CSV parted by ;, UTF-8 · 4 rows · 1 column');
  assert.equal(readWords({ path: 'p', format: 'jsonl', encoding: 'utf-16', rows: 1, columns: [] }), 'JSON Lines, UTF-16 · 1 row · 0 columns');
  assert.equal(readWords(null), '');
});

test('who proposed it, and a column’s kind, are said as a person reads them', () => {
  assert.equal(proposedBy({ floor: false, agent: 'scout' }), 'Proposed by scout.');
  assert.equal(proposedBy({ floor: true, agent: null }), "No agent proposed a contract: this is the factory's own guess.");
  assert.equal(kindWords({ name: 'j', filled: 1, distinct: 1, longest: 1, guess: { kind: 'date', change: 'date:%d/%m/%Y' } }), 'date (read as date:%d/%m/%Y)');
  assert.equal(kindWords({ name: 'p', filled: 1, distinct: 1, longest: 1, guess: { kind: 'choice', of: ['free', 'pro'] } }), 'choice of free, pro');
});

test('a told line opens the connect its place names, and a pipeline says the file it came from', () => {
  assert.equal(connectOf('connect:in_abc123'), 'in_abc123');
  assert.equal(connectOf('connect:'), null);
  assert.equal(connectOf('shop-4'), null);
  assert.equal(cameFrom({ origin: 'connect', contract: { source: { kind: 'file', path: 'data/c.csv' } } }), 'data/c.csv');
  assert.equal(cameFrom({ origin: 'event', contract: { source: { kind: 'event' } } }), null);
});

test('the files offered are the folder’s that can be connected, and one brought while the folder was read is offered still', () => {
  const read = [{ path: 'data/c.csv', dir: false }, { path: 'data', dir: true }, { path: 'notes.md', dir: false }];
  assert.deepEqual(offeredFiles(read, null), ['data/c.csv']);
  // Read before the file was brought, answered after: the file brought stays among them, and so stays chosen.
  assert.deepEqual(offeredFiles(read, ['imports/customers.csv']), ['data/c.csv', 'imports/customers.csv']);
  assert.deepEqual(offeredFiles([...read, { path: 'imports/customers.csv', dir: false }], ['imports/customers.csv']), ['data/c.csv', 'imports/customers.csv']);
});
