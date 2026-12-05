import { test } from 'node:test';
import assert from 'node:assert/strict';
import { asShown, inFormOrder, placeholderOf, saysOf } from './cardfields.ts';
import type { CardReview } from './cardreview.ts';
import { heading } from './table.ts';
import type { Field } from './table.ts';

const field = (name: string, more: Partial<Field> = {}): Field => ({ name, kind: 'records', of: ['board'], required: false, ...more });

const review: CardReview = {
  card: 'shop-2',
  column: 'review',
  stage: 'review',
  says: '',
  cells: [
    { name: 'seats', value: 2, from: 'default' },
    { name: 'needed', value: 1, from: 'column' },
    { name: 'picks', value: 'first', from: 'default' },
    { name: 'seating', value: 'each', from: 'card' },
    { name: 'decides', value: 'enough', from: 'default' },
  ],
};

test('the cards a card waits on and fixes are headed in words people use, each with a line saying what it does', () => {
  assert.equal(heading(asShown(field('after'))), 'Waits on');
  assert.equal(saysOf(field('after')), 'This card is blocked until these are done: the fleet begins it only then.');
  assert.equal(heading(asShown(field('fixes'))), 'Fixes');
  assert.equal(saysOf(field('fixes')), 'This card is a fix for these.');
});

test('a column somebody called something else, or added under the same name, keeps what they made of it', () => {
  assert.equal(heading(asShown(field('after', { label_chosen: 'Blocked by' }))), 'Blocked by');
  assert.equal(heading(asShown(field('after', { added: true, kind: 'text', of: [] }))), 'After');
  assert.equal(saysOf(field('after', { added: true })), '');
  assert.equal(heading(asShown(field('priority', { kind: 'choice' }))), 'Priority');
  assert.equal(saysOf(field('priority', { kind: 'choice' })), '');
});

test('an empty review field says what applies instead and where that comes from', () => {
  assert.equal(placeholderOf(field('seats', { kind: 'number', of: [] }), review), '2, by default');
  assert.equal(placeholderOf(field('needed', { kind: 'number', of: [] }), review), "1, the column's");
  assert.equal(placeholderOf(field('picks', { kind: 'text', of: [] }), review), 'first, by default');
  // The card's own is in the field already.
  assert.equal(placeholderOf(field('seating', { kind: 'text', of: [] }), review), undefined);
  // Until the review is read, nothing is said of it.
  assert.equal(placeholderOf(field('seats', { kind: 'number', of: [] }), null), undefined);
});

test('a field that names records leaves what it says to its picker, and any other field says nothing', () => {
  assert.equal(placeholderOf(field('after'), review), undefined);
  assert.equal(placeholderOf(field('sprint', { kind: 'record', of: ['sprints'] }), review), undefined);
  assert.equal(placeholderOf(field('due', { kind: 'date', of: [] }), review), undefined);
});

test("a card's form heads its kind and what it is part of as people call them, and holds them first", () => {
  const kind = field('kind', { kind: 'record', of: ['kinds'] });
  const parent = field('part_of', { kind: 'record' });
  assert.equal(heading(asShown(kind)), 'Kind');
  assert.equal(heading(asShown(parent)), 'Part of');
  assert.equal(saysOf(parent), 'This card is one of the parts of that one.');
  assert.equal(placeholderOf(parent, null), undefined);
  assert.equal(placeholderOf(kind, null), undefined);
  const order = inFormOrder([field('after'), field('seats', { kind: 'number', of: [] }), parent, kind]).map((one) => one.name);
  assert.deepEqual(order, ['kind', 'part_of', 'after', 'seats']);
  // A column somebody added under the name is theirs, and held where it stands.
  assert.deepEqual(inFormOrder([field('after'), { ...kind, added: true }]).map((one) => one.name), ['after', 'kind']);
});

test("a card's form heads its release as people call it, after its kind and what it is part of", () => {
  const release = field('release', { kind: 'record', of: ['releases'] });
  assert.equal(heading(asShown(release)), 'Release');
  assert.match(saysOf(release), /goes out in/);
  const order = inFormOrder([field('after'), release, field('part_of', { kind: 'record' }), field('kind', { kind: 'record', of: ['kinds'] })]).map((one) => one.name);
  assert.deepEqual(order, ['kind', 'part_of', 'release', 'after']);
});
