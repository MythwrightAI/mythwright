import assert from 'node:assert/strict';
import { test } from 'node:test';
import { closingAt, inkOf, INKS, openOf, OPENING } from './inks.ts';
import { plainOf, saidOf, spans } from './prose.ts';
import type { Span } from './prose.ts';

test('only a name of the palette is a colour', () => {
  for (const ink of INKS) assert.equal(inkOf(ink), ink);
  for (const other of ['Blue', 'papaya', 'red;', 'var(--bad)', '', null, 3, 'javascript:alert(1)']) assert.equal(inkOf(other), null, String(other));
});

test('a colour is written one way, and read back from that way alone', () => {
  assert.equal(openOf('text', 'blue'), '<span data-color="blue">');
  assert.equal(openOf('ground', 'amber'), '<mark data-bg="amber">');
  assert.deepEqual([...(OPENING.exec('<span data-color="blue">x</span>') ?? [])].slice(1), ['blue', undefined]);
  assert.deepEqual([...(OPENING.exec('<mark data-bg="amber">x</mark>') ?? [])].slice(1), [undefined, 'amber']);
  assert.equal(OPENING.exec('<span data-color="blue" style="x">'), null);
  assert.equal(OPENING.exec('<span data-color="cyan">'), null);
  assert.equal(closingAt('<mark data-bg="red">a</mark>', 'ground', 20), 21);
  assert.equal(closingAt('<mark data-bg="red"></mark>', 'ground', 20), null, 'nothing inside');
  assert.equal(closingAt('<mark data-bg="red">a\nb</mark>', 'ground', 20), null, 'not on one line');
});

test('the page reads coloured words as a colour, what is inside them as anything is', () => {
  assert.deepEqual(spans('A <span data-color="blue">**blue**</span> word'), [
    { is: 'text', text: 'A ' },
    { is: 'ink', side: 'text', ink: 'blue', inside: [{ is: 'bold', inside: [{ is: 'text', text: 'blue' }] }] },
    { is: 'text', text: ' word' },
  ]);
  assert.deepEqual(spans('<mark data-bg="amber">ground</mark>'), [{ is: 'ink', side: 'ground', ink: 'amber', inside: [{ is: 'text', text: 'ground' }] }]);
  assert.deepEqual(spans('<span data-color="red"><mark data-bg="grey">both</mark></span>'), [
    { is: 'ink', side: 'text', ink: 'red', inside: [{ is: 'ink', side: 'ground', ink: 'grey', inside: [{ is: 'text', text: 'both' }] }] },
  ]);
});

test('the page refuses anything but the palette, and shows it as it was written', () => {
  for (const text of [
    '<span data-color="papaya">x</span>',
    '<span data-color="red" style="color:red">x</span>',
    '<span style="color: red">x</span>',
    '<span data-color="red" onmouseover="alert(1)">x</span>',
    '<mark data-bg="url(evil)">x</mark>',
    '<script>alert(1)</script>',
    '<span data-color="red">x',
  ]) assert.deepEqual(spans(text), [{ is: 'text', text }], text);
  assert.deepEqual(spans('`<span data-color="red">x</span>`'), [{ is: 'code', text: '<span data-color="red">x</span>' }], 'code is code');
});

test('what text says drops its colours', () => {
  assert.equal(plainOf('A <span data-color="blue">blue</span> and <mark data-bg="amber">amber</mark> word.'), 'A blue and amber word.');
});

test('the palette and what a text says without its colours are the daemon’s too, case for case', async () => {
  const { readFileSync } = await import('node:fs');
  const table = JSON.parse(readFileSync(new URL('./inkcases.json', import.meta.url), 'utf8')) as { palette: string[]; plain: [string, string][] };
  assert.deepEqual(table.palette, [...INKS]);
  // The page reads a colour where the daemon drops one, and none where it keeps the text as it was; the words are the same.
  const inked = (all: Span[]): boolean => all.some((span) => span.is === 'ink' || ('inside' in span && inked(span.inside)));
  const said = (text: string) => text.split('\n').map((line) => saidOf(spans(line))).join('\n');
  for (const [text, plain] of table.plain) {
    assert.equal(text.split('\n').some((line) => inked(spans(line))), text !== plain, text);
    assert.equal(said(text), said(plain), text);
  }
});
