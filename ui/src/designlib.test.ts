import assert from 'node:assert/strict';
import { test } from 'node:test';
import { componentsIn, fieldOf, resolved, sectionOf, valueOf, withValue } from './designlib.ts';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';

const raw: Record<string, Json> = {
  color: { $type: 'color', accent: { $value: '#4f46e5', $extensions: { modes: { dark: '#818cf8' } } }, focus: { $value: '{color.accent}' } },
  space: { $type: 'dimension', '2': { $value: '8px' } },
  breakpoint: { $type: 'dimension', md: { $value: '768px' } },
  radius: { $type: 'dimension', md: { $value: '8px' } },
  font: { weight: { $type: 'fontWeight', bold: { $value: 700 } } },
};

test('the components of a project are the files of its components folder, by name', () => {
  const entries = [
    { path: 'design/tokens.json' },
    { path: 'design/components/nav-bar.json' },
    { path: 'design/components/button.json' },
    { path: 'design/components/notes.md' },
    { path: 'design/components/old', dir: true },
    { path: 'design/components/old/card.json' },
  ];
  assert.deepEqual(componentsIn(entries), ['button', 'nav-bar']);
});

test('a token given a value changes that and nothing else of what is written', () => {
  const lighter = withValue(raw, 'color.accent', 'light', '#000000');
  assert.deepEqual((lighter.color as Record<string, Json>).accent, { $value: '#000000', $extensions: { modes: { dark: '#818cf8' } } });
  assert.equal(((raw.color as Record<string, Json>).accent as Record<string, Json>).$value, '#4f46e5', 'what it was made from is as it was');
  const darker = withValue(raw, 'space.2', 'dark', '10px');
  assert.deepEqual((darker.space as Record<string, Json>)['2'], { $value: '8px', $extensions: { modes: { dark: '10px' } } });
  const plain = withValue(raw, 'color.accent', 'dark', null);
  assert.deepEqual((plain.color as Record<string, Json>).accent, { $value: '#4f46e5' }, 'a mode taken away takes what held it');
  assert.deepEqual(withValue(raw, 'color.nothing', 'light', '#fff'), raw);
});

test('a field shows a value as it is written, and is read back as the type takes it', () => {
  assert.equal(fieldOf('#fff'), '#fff');
  assert.equal(fieldOf(700), '700');
  assert.equal(fieldOf(['a', 'b']), '["a","b"]');
  assert.equal(fieldOf(undefined), '');
  assert.equal(valueOf('700', 'fontWeight'), 700);
  assert.equal(valueOf('700', 'dimension'), '700');
  assert.equal(valueOf('{color.accent}', 'color'), '{color.accent}');
  assert.deepEqual(valueOf('["a", "b"]', 'fontFamily'), ['a', 'b']);
  assert.equal(valueOf('{ not json', 'shadow'), '{ not json');
});

test('a token is followed to a value in a mode, and shown under what it is', () => {
  const tokens = checkedTokens(raw) as Tokens;
  assert.equal(resolved(tokens, 'color.focus', 'light'), '#4f46e5');
  assert.equal(resolved(tokens, 'color.focus', 'dark'), '#818cf8');
  assert.equal(resolved(tokens, 'space.2', 'dark'), '8px', 'a mode a token says nothing in is its first');
  assert.equal(resolved(tokens, 'nothing', 'light'), null);
  const at = (path: string) => sectionOf(tokens.tokens.get(path)!);
  assert.deepEqual(['color.accent', 'space.2', 'breakpoint.md', 'radius.md', 'font.weight.bold'].map(at), ['Colours', 'Spacing and radii', 'Breakpoints', 'Spacing and radii', 'Type']);
  const motion = checkedTokens({ motion: { fast: { $type: 'duration', $value: '150ms' }, ease: { $type: 'cubicBezier', $value: [0.2, 0, 0, 1] } } }) as Tokens;
  assert.deepEqual(['motion.fast', 'motion.ease'].map((path) => sectionOf(motion.tokens.get(path)!)), ['Motion', 'Motion']);
});
