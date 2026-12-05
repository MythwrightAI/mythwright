import assert from 'node:assert/strict';
import { test } from 'node:test';
import { badName, groupsOf, lengthOf, newName, referenceName, renamed, shadowSummary, shortName, typeSummary, withoutToken, withToken } from './designedits.ts';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';

const raw: Record<string, Json> = {
  $description: 'Tokens.',
  color: { $type: 'color', accent: { $value: '#4f46e5', $extensions: { modes: { dark: '#818cf8' } } }, focus: { $value: '{color.accent}' }, text: { $value: '#111827' } },
  space: { $type: 'dimension', '2': { $value: '8px' } },
  font: {
    family: { $type: 'fontFamily', sans: { $value: ['system-ui', 'sans-serif'] } },
    size: { $type: 'dimension', md: { $value: '16px' } },
    weight: { $type: 'fontWeight', regular: { $value: 400 }, bold: { $value: 700 } },
  },
  type: {
    $type: 'typography',
    body: { $value: { fontFamily: '{font.family.sans}', fontSize: '{font.size.md}', fontWeight: '{font.weight.regular}', lineHeight: 1.5 } },
    title: { $value: { fontFamily: ['Georgia'], fontSize: '24px', fontWeight: 700, letterSpacing: '-0.01em' } },
  },
  shadow: { $type: 'shadow', sm: { $value: { color: '#0000001a', offsetX: '0px', offsetY: '1px', blur: '3px', spread: '0px' } } },
};
const tokens = checkedTokens(raw) as Tokens;

test('the tokens are shown in the groups they are written in, in that order, each headed in words', () => {
  const groups = groupsOf(raw, tokens);
  assert.deepEqual(
    groups.map((one) => [one.name, one.heading, one.tokens.map((token) => token.path)]),
    [
      ['color', 'Colours', ['color.accent', 'color.focus', 'color.text']],
      ['space', 'Spacing', ['space.2']],
      ['font', 'Fonts', ['font.family.sans', 'font.size.md', 'font.weight.bold', 'font.weight.regular']],
      ['type', 'Type styles', ['type.body', 'type.title']],
      ['shadow', 'Shadows', ['shadow.sm']],
    ],
  );
  const other = checkedTokens({ brand: { $type: 'color', ink: { $value: '#000000' } } }) as Tokens;
  assert.deepEqual(groupsOf({ brand: {} }, other).map((one) => one.heading), ['Brand'], 'a group of another name is headed by its name');
});

test('a token is called by its name within its group, and a reference by that where it is of the same group', () => {
  assert.equal(shortName('color.accent'), 'accent');
  assert.equal(shortName('font.family.sans'), 'family.sans');
  assert.equal(shortName('solo'), 'solo');
  assert.equal(referenceName('color.accent', 'color.focus'), 'accent');
  assert.equal(referenceName('font.size.md', 'type.body'), 'font.size.md');
});

test('a type style and a shadow are said in a few words, followed to their values in a mode', () => {
  assert.equal(typeSummary(tokens, (raw.type as Record<string, Record<string, Json>>).body!.$value, 'light'), 'Sans · 16 / 1.5 · Regular');
  assert.equal(typeSummary(tokens, (raw.type as Record<string, Record<string, Json>>).title!.$value, 'light'), 'Georgia · 24 · Bold · -0.01em');
  assert.equal(typeSummary(tokens, 'nope', 'light'), '');
  assert.equal(shadowSummary(tokens, (raw.shadow as Record<string, Record<string, Json>>).sm!.$value, 'light'), '0 1 3 0 · #0000001a');
});

test('a token added goes after the others of its group, and nothing else of what is written changes', () => {
  const added = withToken(raw, 'font.size', 'lg', '20px');
  assert.deepEqual(Object.keys((added.font as Record<string, Record<string, Json>>).size!), ['$type', 'md', 'lg']);
  assert.deepEqual(((added.font as Record<string, Record<string, Json>>).size!.lg as Json), { $value: '20px' });
  assert.equal(Object.keys((raw.font as Record<string, Record<string, Json>>).size!).length, 2, 'what it was made from is as it was');
  assert.equal(newName(raw, 'color'), 'new');
  assert.equal(newName(withToken(raw, 'color', 'new', '#000000'), 'color'), 'new-2');
  assert.equal(badName(raw, 'color', 'accent'), 'There is already a `color.accent`: call it something else.');
  assert.equal(badName(raw, 'color', 'a b'), "A token's name is letters, digits, `-` and `_`, and `a b` is not one.");
  assert.equal(badName(raw, 'color', 'brand'), null);
});

test('a token removed is gone and nothing else is', () => {
  const less = withoutToken(raw, 'color.text');
  assert.deepEqual(Object.keys(less.color as Record<string, Json>), ['$type', 'accent', 'focus']);
  assert.deepEqual(less.space, raw.space);
});

test('a token renamed keeps its place among its group, and what referred to it refers to it by its new name', () => {
  const was = renamed(raw, 'color.accent', 'brand');
  assert.deepEqual(Object.keys(was.color as Record<string, Json>), ['$type', 'brand', 'focus', 'text']);
  assert.deepEqual(((was.color as Record<string, Json>) as Record<string, Record<string, Json>>).focus, { $value: '{color.brand}' });
  const sizes = renamed(raw, 'font.size.md', 'base');
  assert.equal(((sizes.type as Record<string, Record<string, Record<string, Json>>>).body!.$value as Record<string, Json>).fontSize, '{font.size.base}');
  assert.equal(checkedTokens(sizes) instanceof Object && !('wrong' in checkedTokens(sizes)), true, 'and the tokens still check');
});

test('a length is read as its number and its unit', () => {
  assert.deepEqual(lengthOf('16px'), { number: '16', unit: 'px' });
  assert.deepEqual(lengthOf('-0.01em'), { number: '-0.01', unit: 'em' });
  assert.deepEqual(lengthOf('0'), { number: '0', unit: '' });
  assert.deepEqual(lengthOf('150ms'), { number: '150', unit: 'ms' });
  assert.equal(lengthOf('{space.2}'), null);
});
