import assert from 'node:assert/strict';
import { test } from 'node:test';
import { COMPOSER_DROPS, COMPOSER_ORDER, DISCUSS, DROPS, droppable, droppedOf, moreOf } from './toolsfold.ts';

const ROW = ['bold', 'italic', 'underline', 'strike', 'lines', 'numbers', 'bullets', 'quote', 'code', 'block', 'comment'];

test('the tools drop from the row end first, the kind of line after the lists, and Comment last of all', () => {
  assert.deepEqual(droppedOf(0, ROW), []);
  assert.deepEqual(droppedOf(3, ROW), ['block', 'code', 'quote']);
  assert.deepEqual(droppedOf(6, ROW), ['block', 'code', 'quote', 'bullets', 'numbers', 'lines']);
  assert.equal(DROPS.at(-1), 'comment');
  assert.deepEqual(droppedOf(99, ROW).length, ROW.length, 'no more than there are');
  assert.deepEqual(droppedOf(2, ['bold', 'comment']), ['bold', 'comment'], 'only what the row has');
});

test('"…" offers what dropped in the row\'s order, the kind of line as each kind', () => {
  assert.deepEqual(moreOf(['block', 'code', 'quote'], ROW, ['text', 'h1']), ['quote', 'code', 'block']);
  assert.deepEqual(moreOf(['lines', 'strike', 'comment'], ROW, ['text', 'h1', 'h2', 'h3']), ['strike', 'text', 'h1', 'h2', 'h3', 'comment']);
});

test('the composer keeps bold, the link and the bulleted list on its bar at any width, and drops the rest from its end', () => {
  const bar = COMPOSER_ORDER.filter((one) => one !== 'widen');
  assert.deepEqual(droppedOf(3, bar, COMPOSER_DROPS), ['block', 'code', 'quote']);
  assert.deepEqual(droppedOf(99, bar, COMPOSER_DROPS).sort(), bar.filter((one) => !['bold', 'link', 'bullets'].includes(one)).sort());
  assert.equal(droppable(bar, COMPOSER_DROPS), bar.length - 3);
  for (const kept of ['bold', 'link', 'bullets']) assert.ok(!COMPOSER_DROPS.includes(kept), `${kept} never drops`);
  assert.ok(COMPOSER_ORDER.every((one) => one === 'bold' || one === 'link' || one === 'bullets' || COMPOSER_DROPS.includes(one)), 'all else can');
  assert.equal(droppable(['bold', 'link'], COMPOSER_DROPS), 0);
});

test('the composer\'s "…" offers what dropped in the bar\'s own order, moving the box last', () => {
  assert.deepEqual(moreOf(droppedOf(9, COMPOSER_ORDER, COMPOSER_DROPS), COMPOSER_ORDER, ['text', 'h1', 'h2', 'h3']), ['italic', 'underline', 'strike', 'text', 'h1', 'h2', 'h3', 'numbers', 'quote', 'code', 'block', 'widen']);
});

test('the composer\'s emoji button drops after the marks and before Ask them to discuss is said short, and is offered first under "…"', () => {
  const bar = [...COMPOSER_ORDER, DISCUSS];
  const emoji = droppedOf(droppable(bar, COMPOSER_DROPS), bar, COMPOSER_DROPS).indexOf('emoji');
  assert.deepEqual(droppedOf(emoji + 1, bar, COMPOSER_DROPS).slice(-2), ['italic', 'emoji']);
  assert.ok(!droppedOf(emoji + 1, bar, COMPOSER_DROPS).includes(DISCUSS), 'with the button off the bar, Ask them to discuss may still be said whole');
  assert.deepEqual(moreOf(droppedOf(emoji + 1, bar, COMPOSER_DROPS), COMPOSER_ORDER, ['text']).slice(0, 2), ['emoji', 'italic']);
});

test('Ask them to discuss is the last of the composer\'s bar to go, where the bar has it, and is offered under "…" never', () => {
  const bar = [...COMPOSER_ORDER, DISCUSS];
  const all = droppable(bar, COMPOSER_DROPS);
  assert.equal(all, droppable(COMPOSER_ORDER, COMPOSER_DROPS) + 1);
  assert.ok(!droppedOf(all - 1, bar, COMPOSER_DROPS).includes(DISCUSS), 'everything else goes first');
  assert.ok(droppedOf(all, bar, COMPOSER_DROPS).includes(DISCUSS));
  assert.ok(!moreOf(droppedOf(all, bar, COMPOSER_DROPS), COMPOSER_ORDER, ['text']).includes(DISCUSS));
});
