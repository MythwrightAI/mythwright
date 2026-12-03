import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { plotted } from './charts.ts';
import { chipClass, declaredUnder, HUE_NAMES, hueClass, hueOf, HUES, hueVar, isHue } from './hues.ts';
import { colour } from './pills.ts';
import { rowColumns } from './rowcharts.ts';
import type { Field, Row } from './table.ts';

const result = (colours?: Record<string, string>, chosen?: Record<string, string>): Field => ({ name: 'result', kind: 'choice', of: ['passed', 'failed', 'skipped'], required: false, ...(colours ? { colours } : {}), ...(chosen ? { colours_chosen: chosen } : {}) });

test('an option may go back to as declared only where its table declares a colour of it and somebody chose another', () => {
  const field = result({ failed: 'red', passed: 'green' }, { failed: 'purple', passed: 'green', skipped: 'blue' });
  assert.equal(declaredUnder(field, 'failed'), 'red');
  // Chosen as declared, nothing changes by going back; declared nothing of, there is nothing to go back to.
  assert.equal(declaredUnder(field, 'passed'), null);
  assert.equal(declaredUnder(field, 'skipped'), null);
  assert.equal(declaredUnder(result({ failed: 'red' }), 'failed'), null);
  assert.equal(declaredUnder(undefined, 'failed'), null);
});

test('an option is drawn in what somebody chose, else what is declared, else the colour its word comes to', () => {
  const field = result({ failed: 'green', passed: 'blue' }, { failed: 'red' });
  assert.equal(hueOf(field, 'failed'), 'red');
  assert.equal(hueOf(field, 'passed'), 'blue');
  assert.equal(hueOf(field, 'skipped'), null);
  assert.equal(chipClass(field, 'failed'), 'tag hue-red');
  assert.equal(chipClass(field, 'skipped'), `tag tag-${colour('skipped')}`);
  assert.equal(hueClass(undefined, 'failed'), `tag-${colour('failed')}`);
  // A field kept before colours, and a word that is no colour, are drawn as before.
  assert.equal(chipClass(result(), 'failed'), `tag tag-${colour('failed')}`);
  assert.equal(hueOf(result({ failed: 'teal' }), 'failed'), null);
  assert.equal(hueVar('red'), 'var(--hue-red)');
  assert.ok(isHue('default') && !isHue('accent') && !isHue(null));
});

test('the colours are the daemon’s, in its order, each named and drawn in light and dark', () => {
  const rust = readFileSync(new URL('../../crates/typed/src/hues.rs', import.meta.url), 'utf8');
  const said = /pub const HUES: &\[&str\] =\s*&\[([^\]]*)\]/.exec(rust)?.[1] ?? '';
  assert.deepEqual([...said.matchAll(/"([a-z]+)"/g)].map((one) => one[1]), [...HUES]);
  assert.deepEqual(Object.keys(HUE_NAMES), [...HUES]);
  const css = readFileSync(new URL('./hues.css', import.meta.url), 'utf8');
  for (const hue of HUES) {
    assert.ok(css.includes(`.hue-${hue} { --tag: var(--hue-${hue}); }`), `hues.css draws ${hue}`);
    assert.ok(css.includes(`--hue-${hue}:`), `hues.css says ${hue}`);
  }
  assert.ok(!css.includes('--accent'), 'no option is drawn in the accent unless chosen');
});

test('a chart coloured by a choice draws each option in its colour, the rest in the palette’s in order, and Other in none', () => {
  const row = (number: number, data: Record<string, unknown>): Row => ({ id: `shop-runs-${number}`, number, data, position: number, created: 0, updated: 0 });
  const fields: Field[] = [{ name: 'seconds', kind: 'number', of: [], required: false }, { name: 'date', kind: 'date', of: [], required: false }, result({ failed: 'red' }, { passed: 'green' })];
  const rows = [row(1, { seconds: 3, date: '2026-12-01', result: 'passed' }), row(2, { seconds: 9, date: '2026-12-02', result: 'failed' }), row(3, { seconds: 4, date: '2026-12-03', result: 'skipped' })];
  const columns = rowColumns(fields, rows);
  assert.deepEqual(columns[2]!.hues, { failed: 'red', passed: 'green' });
  assert.equal(rowColumns([{ name: 'result', kind: 'choice', of: ['a'], required: false }], rows)[0]!.hues, undefined);
  const plot = plotted(columns, { kind: 'scatter', x: 'Date', series: ['Seconds'], log: false, count: false, colour: 'Result' });
  assert.deepEqual(
    plot.panels[0]!.series.map((one) => [one.name, one.tone, one.hue ?? null]),
    [
      ['passed', 0, 'green'],
      ['failed', 1, 'red'],
      ['skipped', 2, null],
    ],
  );
});
