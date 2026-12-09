import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readSize } from './appearance.ts';
import { drawerWorn } from './drawerread.ts';
import { LOOKS, USUAL } from './looks.ts';

test('what is read in the drawer wears the size its own Aa chose there (card 1218)', () => {
  const larger = LOOKS.find((one) => one.setting === 'size')!.words.find((one) => one.word !== USUAL)!.word;
  assert.deepEqual(drawerWorn(larger), { 'data-read-text': larger, style: { '--drawer-read-size': readSize(larger)! } });
  // The usual is the theme's own, said so that it holds against the size the page under it wears.
  assert.deepEqual(drawerWorn(USUAL), { 'data-read-text': USUAL });
});

test('nothing chosen in the drawer, it reads as the rest', () => {
  assert.deepEqual(drawerWorn(null), {});
});
