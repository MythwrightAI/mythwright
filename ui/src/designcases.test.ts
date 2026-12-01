import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import { checkedComponent, checkedTree, leaves } from './designtree.ts';
import { checkedCanvas, checkedScreen } from './designscreen.ts';
import { reachesWrong } from './designprototype.ts';

// The table the daemon's suite reads too (`crates/design/tests/suite/cases.rs`): each case kept or refused in the same sentence.
const table = JSON.parse(readFileSync(new URL('./designcases.json', import.meta.url), 'utf8')) as {
  tokens: [unknown, string | null][];
  against: unknown;
  trees: [unknown, string | null][];
  components: [string, unknown, string | null][];
};

const wrongOf = (came: object): string | null => ('wrong' in came ? (came as { wrong: string }).wrong : null);
const against = checkedTokens(table.against) as Tokens;

/** Every case that came to something else, said together, so that one run shows them all. */
function held(name: string, came: [unknown, string | null, string | null][]): void {
  assert.ok(came.length > 10, `the table has its ${name}`);
  const wrong = came.filter(([, sentence, meant]) => sentence !== meant).map(([value, sentence, meant]) => `${JSON.stringify(value)}\n  came: ${sentence}\n  meant: ${meant}`);
  assert.deepEqual(wrong, [], `${wrong.length} of the ${name} came to something else`);
}

test('tokens are kept or refused in their sentence, case for case with the daemon', () => {
  held('tokens', table.tokens.map(([value, meant]) => [value, wrongOf(checkedTokens(value)), meant]));
});

test('a tree is kept or refused in its sentence, case for case with the daemon', () => {
  assert.equal(wrongOf(against), null, 'the tokens trees are checked against');
  held('trees', table.trees.map(([value, meant]) => [value, wrongOf(checkedTree(value, { props: [], tokens: against })), meant]));
});

test('a component is kept or refused in its sentence, case for case with the daemon', () => {
  held('components', table.components.map(([name, value, meant]) => [value, wrongOf(checkedComponent(name, value, against)), meant]));
});

test('tokens that would leave a component wrong that was right are refused naming it, case for case with the daemon', () => {
  const leaving = (JSON.parse(readFileSync(new URL('./designcases.json', import.meta.url), 'utf8')) as { leaves: [unknown, unknown, Record<string, unknown>, string | null][] }).leaves;
  assert.ok(leaving.length >= 5);
  for (const [was, now, components, meant] of leaving) {
    const before = was === null ? null : (checkedTokens(was) as Tokens);
    assert.equal(leaves(before, checkedTokens(now) as Tokens, Object.entries(components)), meant, JSON.stringify(now));
  }
});

test('a screen and the canvas are kept or refused in their sentence, case for case with the daemon', () => {
  const all = JSON.parse(readFileSync(new URL('./designcases.json', import.meta.url), 'utf8')) as {
    screens: [string, unknown, string | null][];
    canvas: [unknown, string[] | null, string | null, string[]?][];
  };
  held('screens', all.screens.map(([name, value, meant]) => [value, wrongOf(checkedScreen(name, value, against)), meant]));
  held('canvas', all.canvas.map(([value, screens, meant, components]) => [value, wrongOf(checkedCanvas(value, screens, components ?? null)), meant]));
});

test('what an interaction names is there or refused in its sentence, case for case with the daemon', () => {
  const all = JSON.parse(readFileSync(new URL('./designcases.json', import.meta.url), 'utf8')) as {
    prototypes: ['screen' | 'component', string, Record<string, unknown>, { screens: string[] | null; components: Record<string, unknown> | null }, string | null][];
  };
  held(
    'prototypes',
    all.prototypes.map(([kind, name, value, reach, meant]) => {
      const checked = kind === 'component' ? checkedComponent(name, value, against) : checkedScreen(name, value, against);
      const known = { screens: reach.screens, components: reach.components ? new Map(Object.entries(reach.components)) : null };
      const wrong = wrongOf(checked) ?? reachesWrong(name, value.root, kind === 'component' ? value : null, known);
      return [value, wrong, meant];
    }),
  );
});
