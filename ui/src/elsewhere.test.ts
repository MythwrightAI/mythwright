import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LOG_TALLEST, LOG_WIDTH, elsewhereOf, elsewhereSays, placed, stepTo } from './elsewhere.ts';

test('a workspace where something waits is listed, the most first, and never the one showing', () => {
  const all = [
    { id: 'w1', name: 'Shop' },
    { id: 'w2', name: 'Annex' },
    { id: 'w3', name: 'Depot' },
    { id: 'w4', name: 'Barn' },
  ];
  const unread: Record<string, number> = { w1: 9, w2: 2, w3: 0, w4: 2 };
  assert.deepEqual(
    elsewhereOf(all, 'w1', (id) => unread[id] ?? 0).map((one) => one.id),
    ['w2', 'w4'],
  );
  assert.deepEqual(elsewhereOf(all, null, (id) => unread[id] ?? 0)[0], { id: 'w1', name: 'Shop', unread: 9 });
  assert.equal(elsewhereSays({ id: 'w2', name: 'Annex', unread: 1 }), '1 unread in a channel of Annex');
  assert.equal(elsewhereSays({ id: 'w2', name: 'Annex', unread: 3 }), '3 unread in channels of Annex');
});

test('the keyboard goes down and up the lines, to either end, and stays at an end', () => {
  assert.equal(stepTo(3, -1, 'ArrowDown'), 0);
  assert.equal(stepTo(3, -1, 'ArrowUp'), 2);
  assert.equal(stepTo(3, 0, 'ArrowDown'), 1);
  assert.equal(stepTo(3, 2, 'ArrowDown'), 2);
  assert.equal(stepTo(3, 0, 'ArrowUp'), 0);
  assert.equal(stepTo(3, 1, 'Home'), 0);
  assert.equal(stepTo(3, 1, 'End'), 2);
  assert.equal(stepTo(3, 1, 'Enter'), null);
  assert.equal(stepTo(0, -1, 'ArrowDown'), null);
});

test('a list drops under its button with its right edge at the button, and never past the window', () => {
  // A wide window: as wide as it is, under the button, right edges together.
  assert.deepEqual(placed({ left: 1200, right: 1236, bottom: 37 }, 1360, 860), { left: 1236 - LOG_WIDTH, top: 41, width: LOG_WIDTH, maxHeight: LOG_TALLEST });
  // A button nearer the left than the list is wide: the list keeps its width, its left at the gutter.
  assert.deepEqual(placed({ left: 100, right: 136, bottom: 37 }, 1360, 860).left, 8);
  // A phone: the window's width less a gutter each side.
  assert.deepEqual(placed({ left: 350, right: 390, bottom: 48 }, 390, 844), { left: 8, top: 52, width: 374, maxHeight: LOG_TALLEST });
  // A button past the window's edge is not followed there.
  assert.equal(placed({ left: 1400, right: 1440, bottom: 37 }, 1360, 860).left + LOG_WIDTH, 1352);
});

test('a list is never taller than its most, and takes what a short window has below its button', () => {
  assert.equal(placed({ left: 1200, right: 1236, bottom: 37 }, 1360, 2000).maxHeight, LOG_TALLEST);
  assert.equal(placed({ left: 1200, right: 1236, bottom: 37 }, 1360, 400).maxHeight, 400 - 41 - 8);
});
