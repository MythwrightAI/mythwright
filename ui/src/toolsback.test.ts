import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MEMBERS } from './context.ts';
import { atAgain, backFrom as backFromOf, cameBack, goesBack, holdAt, isThing, KEPT, keyOf, lineOf as lineOfOf, lineWords, PANEL_PLACES, pushed as pushedOf } from './toolsback.ts';
import type { Place, Places, Step } from './toolsback.ts';

type Left = Step<Place>;
const pushed = (trail: Left[], step: Left) => pushedOf(trail, step, PANEL_PLACES);
const lineOf = (trail: Left[], now: Place) => lineOfOf(trail, now, PANEL_PLACES);
const backFrom = (trail: Left[], now: Place) => backFromOf(trail, now, PANEL_PLACES);

const NOWHERE: Place = { tab: 'board', front: null, card: null, at: null, member: null };
const card = (id: string, at: number | null = null): Place => ({ ...NOWHERE, tab: 'board', card: id, at });
const member = (actor: string, was: Place = NOWHERE): Place => ({ ...was, tab: MEMBERS, member: actor });
const step = (from: Place, to: Place, name = 'here', on: string | null = null): Left => ({ from, to, name, on, scrolls: [{ sign: 'div.context-body', nth: 0, top: 320, left: 0 }] });

test('a member opened from a card leaves the card on the trail, and the back line offers it while the member shows', () => {
  const ada = member('user:ada', card('shop-1'));
  const trail = pushed([], step(card('shop-1'), ada, 'shop-1', 'Comments'));
  assert.equal(trail.length, 1);
  assert.equal(lineOf(trail, ada)?.name, 'shop-1');
  assert.equal(lineOf(trail, card('shop-1')), null, 'back on the card itself there is nothing to go back to');
});

test('going back returns to the place left, with where it was scrolled, and the trail without that step', () => {
  const ada = member('user:ada', card('shop-1'));
  const trail = pushed([], step(card('shop-1'), ada, 'shop-1', 'Comments'));
  const back = backFrom(trail, ada)!;
  assert.equal(keyOf(back.to.from), keyOf(card('shop-1')));
  assert.equal(back.to.scrolls[0]!.top, 320);
  assert.deepEqual(back.trail, []);
});

test('steps one after another go back the way they came, one at a time', () => {
  const ada = member('user:ada', card('shop-1'));
  const second = card('shop-2');
  let trail = pushed([], step(card('shop-1'), ada, 'shop-1'));
  trail = pushed(trail, step(ada, second, 'Ada'));
  const once = backFrom(trail, second)!;
  assert.equal(keyOf(once.to.from), keyOf(ada));
  const twice = backFrom(once.trail, once.to.from)!;
  assert.equal(keyOf(twice.to.from), keyOf(card('shop-1')));
  assert.equal(backFrom(twice.trail, twice.to.from), null);
});

test('the back line is offered only on what the last step opened: another tab of the panel shown has none', () => {
  const ada = member('user:ada', card('shop-1'));
  const trail = pushed([], step(card('shop-1'), ada));
  assert.equal(lineOf(trail, { ...ada, tab: 'media' }), null);
  assert.equal(backFrom(trail, { ...ada, tab: 'media' }), null);
  assert.ok(lineOf(trail, ada), 'and it is there again with that tab');
});

test('a list is no step to go back to, and nor is opening what already shows', () => {
  // The board's cards and the channel's members have their own way back.
  assert.equal(isThing(NOWHERE), false);
  assert.equal(isThing(member('user:ada', card('shop-1'))), true);
  assert.equal(isThing({ ...NOWHERE, tab: MEMBERS }), false);
  assert.equal(isThing({ ...NOWHERE, tab: 'media' }), false);
  assert.equal(isThing({ ...NOWHERE, front: 'thread' }), true);
  assert.deepEqual(pushed([], step(NOWHERE, card('shop-1'))), []);
  assert.deepEqual(pushed([], step({ ...NOWHERE, tab: MEMBERS }, member('user:ada'))), []);
  assert.deepEqual(pushed([], step(card('shop-1'), card('shop-1', 4))), []);
});

test('what shows is known by the one part of it that is seen', () => {
  // The card left open on the Board tab is not what shows under Channel.
  assert.equal(keyOf(member('user:ada', card('shop-1'))), keyOf(member('user:ada')));
  assert.equal(keyOf({ ...card('shop-1'), front: 'thread' }), keyOf({ ...member('user:ada'), front: 'thread' }));
  assert.notEqual(keyOf(card('shop-1')), keyOf(card('shop-2')));
});

test('a fresh start is an empty trail, and the trail keeps only the last steps', () => {
  assert.equal(lineOf([], card('shop-1')), null);
  let trail: Left[] = [];
  for (let n = 0; n < KEPT + 5; n += 1) trail = pushed(trail, step(card(`shop-${n}`), card(`shop-${n + 1}`), `shop-${n}`));
  assert.equal(trail.length, KEPT);
  assert.equal(trail[0]!.name, 'shop-5');
});

test('the back line says what it goes back to and the tab it was on, and to a screen reader that it goes back', () => {
  assert.deepEqual(lineWords({ name: 'shop-571', on: 'Comments' }), { shows: 'shop-571 · Comments', says: 'Back to shop-571, Comments' });
  assert.deepEqual(lineWords({ name: 'Ada', on: null }), { shows: 'Ada', says: 'Back to Ada' });
  assert.deepEqual(lineWords({ name: 'Ada', on: '  ' }), { shows: 'Ada', says: 'Back to Ada' });
});

test('a card opened at a comment is opened there again only while its Comments was the tab showing', () => {
  assert.equal(atAgain(card('shop-1', 7), '@comments', '@comments'), 7);
  assert.equal(atAgain(card('shop-1', 7), '@history', '@comments'), null);
  assert.equal(atAgain(card('shop-1'), '@comments', '@comments'), null);
});

test('Alt and the left arrow go back, with nothing else held and nothing being typed', () => {
  const key = { key: 'ArrowLeft', altKey: true, ctrlKey: false, metaKey: false, shiftKey: false };
  assert.equal(goesBack(key, false), true);
  assert.equal(goesBack(key, true), false);
  assert.equal(goesBack({ ...key, altKey: false }, false), false);
  assert.equal(goesBack({ ...key, shiftKey: true }, false), false);
  assert.equal(goesBack({ ...key, ctrlKey: true }, false), false);
  assert.equal(goesBack({ ...key, key: 'ArrowRight' }, false), false);
});

test('a part is held where it was scrolled once it is long enough, even where the view scrolled it itself', () => {
  const kept = { sign: 'div.context-body', nth: 0, top: 320, left: 0 };
  assert.equal(holdAt(kept, null), 'wait');
  assert.equal(holdAt(kept, { top: 0, left: 0, most: 100, mostLeft: 0 }), 'wait');
  assert.deepEqual(holdAt(kept, { top: 0, left: 0, most: 900, mostLeft: 0 }), { top: 320, left: 0 });
  assert.deepEqual(holdAt(kept, { top: 600, left: 0, most: 900, mostLeft: 0 }), { top: 320, left: 0 });
  assert.equal(holdAt(kept, { top: 320.5, left: 0, most: 900, mostLeft: 0 }), 'there');
});

// ---- the drawer: a place is what it was handed, by itself ----

interface Handed {
  title: string;
}
const known = new WeakMap<Handed, number>();
let made = 0;
const DRAWERS: Places<Handed> = { key: (one) => String(known.get(one) ?? (known.set(one, (made += 1)), made)), thing: () => true };
const handed = (title: string): Handed => ({ title });

test('in the drawer, what took the place of what it was handed is a step, told apart from another handed the same title', () => {
  const card = handed('shop-1');
  const ada = handed('Ada');
  const trail = pushedOf([], { from: card, to: ada, name: card.title, on: 'Comments', scrolls: [] }, DRAWERS);
  assert.equal(lineOfOf(trail, ada, DRAWERS)?.name, 'shop-1');
  assert.equal(lineOfOf(trail, handed('Ada'), DRAWERS), null, 'another drawer of the same title is something else');
  assert.equal(backFromOf(trail, ada, DRAWERS)?.to.from, card);
});

test('what the last step left, handed back by something of its own, is that step gone back on', () => {
  const card = handed('shop-1');
  const row = handed('A test');
  const trail = pushedOf([], { from: card, to: row, name: card.title, on: 'A/B testing', scrolls: [] }, DRAWERS);
  assert.equal(cameBack(trail, card, DRAWERS), true);
  assert.equal(cameBack(trail, handed('shop-1'), DRAWERS), false);
  assert.equal(cameBack([], card, DRAWERS), false);
});
