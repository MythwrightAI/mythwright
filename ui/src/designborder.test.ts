import assert from 'node:assert/strict';
import { test } from 'node:test';
import { drawnOrder, partsOf, shorthandParts, sideSays, sideSaysAny, sideWrites } from './designborder.ts';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';

const tokens = checkedTokens({ color: { $type: 'color', border: { $value: '#e5e7eb' } }, space: { $type: 'dimension', 1: { $value: '1px' } } }) as Tokens;

test('a shorthand is split where there is a space, but not inside brackets', () => {
  assert.deepEqual(partsOf('1px  solid rgb(0 0 0 / 50%)'), ['1px', 'solid', 'rgb(0 0 0 / 50%)']);
  assert.deepEqual(partsOf(' \t'), []);
});

test("a side's border is drawn after the whole box's, whatever its name, and what is short for another before it", () => {
  assert.deepEqual(drawnOrder(['padding', 'border-bottom-color', 'border-width', 'border-bottom', 'border-color', 'border', 'border-top-left-radius', 'border-radius']), [
    'border',
    'border-color',
    'border-radius',
    'border-width',
    'border-bottom',
    'border-bottom-color',
    'border-top-left-radius',
    'padding',
  ]);
});

test("a shorthand's parts are its width, style and colour, a token standing for what its type is", () => {
  assert.deepEqual(shorthandParts('{color.border} solid {space.1}', tokens), { color: '{color.border}', style: 'solid', width: '{space.1}' });
  assert.deepEqual(shorthandParts('2px dashed', tokens), { width: '2px', style: 'dashed' });
  assert.equal(shorthandParts('1px 2px solid', tokens), null, 'a width said twice reads as no shorthand');
  assert.equal(shorthandParts(1, tokens), null);
});

test("what a side says is its longhand, else its shorthand's part; every side is the whole box's", () => {
  const style = { 'border-bottom': '1px solid {color.border}', 'border-bottom-width': '3px', 'border-style': 'dotted' };
  assert.equal(sideSays(style, 'bottom', 'width', tokens), '3px');
  assert.equal(sideSays(style, 'bottom', 'color', tokens), '{color.border}');
  assert.equal(sideSays(style, 'top', 'style', tokens), undefined);
  assert.equal(sideSays(style, null, 'style', tokens), 'dotted');
  assert.equal(sideSaysAny(style, 'bottom'), true);
  assert.equal(sideSaysAny(style, 'top'), false);
  assert.equal(sideSaysAny(style, null), true);
});

test("a side's field is written as its longhand, and a side said in its shorthand is said as its longhands from the first edit", () => {
  assert.deepEqual(sideWrites({}, 'bottom', 'width', '2px', tokens), [['border-bottom-width', '2px']]);
  assert.deepEqual(sideWrites({}, null, 'color', null, tokens), [['border-color', null]]);
  assert.deepEqual(sideWrites({ 'border-bottom': '1px solid {color.border}' }, 'bottom', 'style', 'dashed', tokens), [
    ['border-bottom', null],
    ['border-bottom-width', '1px'],
    ['border-bottom-style', 'dashed'],
    ['border-bottom-color', '{color.border}'],
  ]);
  assert.deepEqual(sideWrites({ border: '1px solid', 'border-width': '4px' }, null, 'color', '#000', tokens), [
    ['border', null],
    ['border-style', 'solid'],
    ['border-color', '#000'],
  ]);
});
