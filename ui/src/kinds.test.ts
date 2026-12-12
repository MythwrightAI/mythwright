import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cardKind, circleOf, circleSaid, kindOf, offers, parentOf, parentsOf, partsOf, progressSaid } from './kinds.ts';
import { colour } from './pills.ts';
import type { Row } from './table.ts';

const kind = (number: number, data: Record<string, unknown>): Row => ({ id: `shop-kinds-${number}`, number, data, position: number, created: 0, updated: 0 });
const KINDS = [kind(1, { title: 'Feature', colour: 'purple', shipped: 'feature' }), kind(2, { title: 'Spike' }), kind(3, { title: 'Bug', colour: 'red', icon: 'bug' })];

test('a kind is drawn in the colour it says, or the one its name comes to, with its icon where it says one', () => {
  assert.deepEqual(kindOf(KINDS[0]!), { id: 'shop-kinds-1', title: 'Feature', tag: 6, icon: null });
  assert.deepEqual(kindOf(KINDS[1]!), { id: 'shop-kinds-2', title: 'Spike', tag: colour('Spike'), icon: null });
  assert.equal(kindOf(KINDS[2]!).icon, 'bug');
  // One called nothing is said by its id; a colour that is none of the kinds' is the one its name comes to.
  assert.equal(kindOf(kind(4, { title: ' ', colour: 'tartan' })).title, 'shop-kinds-4');
  assert.equal(kindOf(kind(5, { title: 'Chore', colour: 'tartan' })).tag, colour('Chore'));
});

test('a card is the kind it names, and of none where it names none or one no longer there', () => {
  assert.equal(cardKind({ kind: 'shop-kinds-3' }, KINDS)?.title, 'Bug');
  assert.equal(cardKind({ kind: 'shop-kinds-9' }, KINDS), null);
  assert.equal(cardKind({ kind: '' }, KINDS), null);
  assert.equal(cardKind(undefined, KINDS), null);
});

test("a card's parts are the cards that name it as what they are part of, done in the board's last column", () => {
  const cards = [
    { id: 'shop-1', status: 'backlog', more: {} },
    { id: 'shop-2', status: 'done', more: { part_of: 'shop-1' } },
    { id: 'shop-3', status: 'doing', more: { part_of: 'shop-1' } },
    { id: 'shop-4', status: 'done', more: { part_of: 'shop-3' } },
    // A card that names itself is none of its own parts.
    { id: 'shop-5', status: 'done', more: { part_of: 'shop-5' } },
  ];
  assert.deepEqual(partsOf('shop-1', cards, 'done'), { parts: ['shop-2', 'shop-3'], done: 1 });
  assert.equal(progressSaid(partsOf('shop-1', cards, 'done')), '1 of 2 done');
  assert.equal(progressSaid(partsOf('shop-3', cards, 'done')), '1 of 1 done');
  assert.equal(progressSaid(partsOf('shop-5', cards, 'done')), '', 'nothing for a card nothing else is part of');
  assert.equal(parentOf({ part_of: ' shop-1 ' }), 'shop-1');
  assert.equal(parentOf({ part_of: '' }), null);
});

test('what ships is offered in a line for what this version adds, and a line for each default taken away', () => {
  const epic = { title: 'Epic', shipped: 'epic' };
  assert.deepEqual(offers({ new: [epic], back: [] }), [{ says: 'This version adds a card type, Epic. Add it?', press: 'Add', takes: ['epic'] }]);
  const four = ['Feature', 'Task', 'Bug', 'Issue'].map((title) => ({ title, shipped: title.toLowerCase() }));
  assert.deepEqual(offers({ new: four, back: [] }), [{ says: 'This version adds card types: Feature, Task, Bug and Issue. Add them?', press: 'Add them', takes: ['feature', 'task', 'bug', 'issue'] }]);
  assert.deepEqual(offers({ new: [], back: [{ title: 'Bug', shipped: 'bug' }] }), [{ says: 'Bug was a default and you removed it. Restore?', press: 'Restore', takes: ['bug'] }]);
  assert.deepEqual(offers({ new: [], back: [] }), []);
  assert.deepEqual(offers(null), []);
});

test('a card in a circle of parts is found in it, walked once, and one under or beside a circle is in none', () => {
  const parents = parentsOf(
    [
      { id: 'shop-1', more: { part_of: 'shop-2' } },
      { id: 'shop-2', more: { part_of: 'shop-3' } },
      { id: 'shop-4', more: { part_of: 'shop-1' } },
      { id: 'shop-5', more: { part_of: 'shop-5' } },
      { id: 'shop-6', more: { part_of: 'shop-7' } },
      { id: 'shop-7', more: { part_of: 'shop-8' } },
      { id: 'shop-8', more: { part_of: 'shop-7' } },
    ],
    // Of the cards left out, what each is part of; one in hand says it as it is now.
    [
      ['shop-3', 'doing', 'shop-1'],
      ['shop-4', 'doing', 'shop-9'],
    ],
  );
  assert.deepEqual(circleOf('shop-1', parents), ['shop-1', 'shop-2', 'shop-3', 'shop-1']);
  assert.deepEqual(circleOf('shop-3', parents), ['shop-3', 'shop-1', 'shop-2', 'shop-3']);
  assert.equal(circleOf('shop-4', parents), null);
  assert.deepEqual(circleOf('shop-5', parents), ['shop-5', 'shop-5']);
  assert.equal(circleOf('shop-6', parents), null);
  assert.equal(circleOf('shop-10', parents), null);
  assert.ok(circleSaid(['shop-1', 'shop-2', 'shop-1']).startsWith('shop-1 is in a circle of parts: shop-1 → shop-2 → shop-1. '));
});
