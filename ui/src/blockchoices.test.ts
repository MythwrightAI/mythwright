import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { choicesFor, saidAt, strayKeys, styleLibrary, widthsOf, withShippedScales } from './blockchoices.ts';
import { KEYS_OF, keysRead, SHIPPED_BREAKPOINTS } from './blockstyles.ts';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';

const starter = JSON.parse(readFileSync(new URL('../../crates/design/starter/tokens.json', import.meta.url), 'utf8')) as Record<string, Json>;
const shipped = checkedTokens(starter) as Tokens;

test('each key is offered the tokens of its kind in the library, called by their names, and each reads', () => {
  const labels = (name: Parameters<typeof choicesFor>[0]) => choicesFor(name, 'columns', shipped).map((one) => one.label);
  assert.deepEqual(labels('text'), ['Body', 'Display', 'Large', 'Small']);
  assert.deepEqual(labels('scheme'), ['Accent', 'Dark', 'Light']);
  assert.ok(labels('spacing').includes('8 · 64px'));
  assert.deepEqual(labels('width'), ['Narrow · 600px', 'Reading · 760px', 'Wide · 1040px', 'Full']);
  assert.ok(labels('background').includes('Surface raised') && !labels('background').some((one) => one.startsWith('Scheme')));
  assert.deepEqual(labels('columns'), ['1', '2', '3']);
  assert.equal(choicesFor('columns', 'cards', shipped).length, 6);
  const library = styleLibrary(shipped);
  for (const name of KEYS_OF.columns) {
    for (const choice of choicesFor(name, 'columns', shipped)) assert.deepEqual(keysRead('columns', [{ key: name, value: choice.value }], library), [{ key: name, value: choice.value }], `${name}: ${choice.value}`);
  }
});

test('a key is said at each width but the widest, widest first, and shows what holds there from a wider one', () => {
  const widths = widthsOf(shipped, SHIPPED_BREAKPOINTS);
  assert.deepEqual(widths, ['tablet', 'phone']);
  assert.deepEqual(widthsOf(null, SHIPPED_BREAKPOINTS), ['tablet', 'phone']);
  const keys = [{ key: 'columns', value: '3' }, { key: 'at.tablet.columns', value: '2' }];
  assert.deepEqual(saidAt(keys, 'columns', 'phone', widths), { own: null, held: '2' });
  assert.deepEqual(saidAt(keys, 'columns', 'tablet', widths), { own: keys[1], held: '3' });
  assert.deepEqual(saidAt(keys, 'columns', null, widths), { own: keys[0], held: null });
});

test('a key the panel has no row for is listed apart, to be taken out', () => {
  const keys = [{ key: 'columns', value: '2' }, { key: 'at.phone.colour', value: 'red' }, { key: 'spacing', value: 'space.5' }];
  assert.deepEqual(strayKeys(keys, KEYS_OF.section).map((one) => one.key), ['columns', 'at.phone.colour']);
});

test('a library made before the scales shipped is given them where it has none, and nothing where it has them', () => {
  const before = { ...starter };
  delete before.text;
  delete before.scheme;
  const added = withShippedScales(before);
  assert.deepEqual(added?.added, ['text', 'scheme']);
  const read = checkedTokens(JSON.parse(added!.text));
  assert.equal('wrong' in read, false);
  assert.equal(withShippedScales(starter), null);
});
