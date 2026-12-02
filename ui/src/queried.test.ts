import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chips, said, without, words } from './queried.ts';

const shown = (text: string) => chips(text).map(said);

test('each filter typed is a chip, and the words are what is left', () => {
  const cases: [string, string[], string][] = [
    ['checkout', [], 'checkout'],
    ['checkout kind:card', ['kind: card'], 'checkout'],
    ['kind:card project:shop by:ada label:ui refunds', ['kind: card', 'project: shop', 'by: ada', 'label: ui'], 'refunds'],
    ['after:2026-11-01 before:7d', ['after: 2026-11-01', 'before: 7d'], ''],
    ['status:doing cuisine:"north thai"', ['status: doing', 'cuisine: north thai'], ''],
    ['"reserves stock" first', ['“reserves stock”'], 'first'],
    ['checkout -stock -"pay on"', ['not stock', 'not pay on'], 'checkout'],
    ['Kind:Card', ['kind: Card'], ''],
    // A filter still being typed is no chip yet, nor punctuation one.
    ['refunds kind:', [], 'refunds kind:'],
    ['12:30', [], '12:30'],
    ['-- "', [], '-- "'],
    ['東京 kind:file', ['kind: file'], '東京'],
  ];
  for (const [typed, chipped, left] of cases) {
    assert.deepEqual(shown(typed), chipped, typed);
    assert.equal(words(typed), left, typed);
  }
});

test('a chip taken out leaves the rest as it was typed', () => {
  const typed = 'checkout kind:card  label:ui -stock';
  const [kind, label, stock] = chips(typed);
  assert.equal(without(typed, kind!), 'checkout label:ui -stock');
  assert.equal(without(typed, label!), 'checkout kind:card -stock');
  assert.equal(without(typed, stock!), 'checkout kind:card label:ui ');
  const first = 'kind:card checkout';
  assert.equal(without(first, chips(first)[0]!), 'checkout');
  // Where each is in what was typed, to take it out.
  assert.deepEqual(chips(typed).map((chip) => typed.slice(chip.start, chip.end)), ['kind:card', 'label:ui', '-stock']);
});
