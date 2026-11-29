import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addable, adding, blank, givenAfter } from './newcard.ts';
import type { Filled } from './newcard.ts';

const written = (column: string, more: Partial<Filled> = {}): Filled => ({ ...blank(column), ...more });

test('a new card opens with nothing written, standing in the column it is opened for', () => {
  assert.deepEqual(blank('review'), { title: '', body: '', labels: [], status: 'review', assignee: '', due: '', more: {} });
  assert.equal(blank('backlog').status, 'backlog');
  // Each form is its own: what is written in one is not in the next.
  const one = blank('ready');
  one.labels.push('urgent');
  one.more['size'] = 'large';
  assert.deepEqual(blank('ready').labels, []);
  assert.deepEqual(blank('ready').more, {});
});

test('a card with no title, or one of spaces, is not added', () => {
  assert.equal(addable(blank('backlog')), false);
  assert.equal(addable(written('backlog', { title: '   ' })), false);
  assert.equal(addable(written('backlog', { title: ' Sweep up ', body: 'The yard.' })), true);
  // Whatever else was written, it still wants a title.
  assert.equal(addable(written('backlog', { body: 'The yard.', labels: ['urgent'] })), false);
});

test('a card is added to the column its form says, with what was written', () => {
  assert.deepEqual(adding(written('ready', { title: ' Sweep up ', body: 'The yard.', labels: ['urgent', 'a, b'], more: { size: 'large', flagged: false, points: 0 } })), {
    title: 'Sweep up',
    body: 'The yard.',
    status: 'ready',
    labels: ['urgent', 'a, b'],
    fields: { size: 'large', flagged: false, points: 0 },
  });
  // Put in another column before it was added, it goes there.
  assert.equal(adding(written('ready', { title: 'Sweep up', status: 'doing' })).status, 'doing');
});

test('what was left empty, or filled in and cleared again, is not said as a card is added', () => {
  assert.deepEqual(adding(written('backlog', { title: 'Sweep up' })), { title: 'Sweep up', status: 'backlog' });
  assert.deepEqual(adding(written('backlog', { title: 'Sweep up', body: '  \n', more: { size: '', sprint: null, watchers: [], estimate: undefined } })), { title: 'Sweep up', status: 'backlog' });
  // A board with no column says of none, and the board puts the card where it puts one that says nothing.
  assert.deepEqual(adding(written('', { title: 'Sweep up' })), { title: 'Sweep up' });
});

test('adding says nothing of whom a card is assigned to or its day, which it is given right after', () => {
  const filled = written('backlog', { title: 'Sweep up', assignee: 'agent:otter', due: '2026-11-30' });
  assert.deepEqual(Object.keys(adding(filled)).sort(), ['status', 'title']);
  assert.deepEqual(givenAfter(filled, true), { assignee: 'agent:otter', due: '2026-11-30' });
  // A board that keeps no day for a card is given none.
  assert.deepEqual(givenAfter(filled, false), { assignee: 'agent:otter' });
  assert.deepEqual(givenAfter(written('backlog', { title: 'Sweep up', due: '2026-11-30' }), true), { due: '2026-11-30' });
});

test('a card given to nobody and no day is changed by nothing after it is added', () => {
  assert.equal(givenAfter(written('backlog', { title: 'Sweep up' }), true), null);
  assert.equal(givenAfter(written('backlog', { title: 'Sweep up', due: '2026-11-30' }), false), null);
});
