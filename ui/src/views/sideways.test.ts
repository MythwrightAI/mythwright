import assert from 'node:assert/strict';
import { test } from 'node:test';
import { shownBy } from './sideways.ts';

const row = { left: 100, right: 500 };

test('a tab whole in sight moves its row by nothing', () => {
  assert.equal(shownBy({ left: 100, right: 200 }, row), 0);
  assert.equal(shownBy({ left: 400, right: 500 }, row), 0);
});

test('a tab past the end of its row moves the row on until it ends where the row does', () => {
  assert.equal(shownBy({ left: 480, right: 580 }, row), 80);
  // Wholly out of sight, added past the end.
  assert.equal(shownBy({ left: 900, right: 1000 }, row), 500);
});

test('a tab before the start of its row moves the row back until it begins where the row does', () => {
  assert.equal(shownBy({ left: 40, right: 140 }, row), -60);
  assert.equal(shownBy({ left: -600, right: -500 }, row), -700);
});

test('a tab between two pixels is brought whole into sight, never short of the edge by part of one', () => {
  assert.equal(shownBy({ left: 480.4, right: 500.4 }, row), 1);
  assert.equal(shownBy({ left: 99.6, right: 150 }, row), -1);
});
