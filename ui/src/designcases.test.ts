import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import { checkedComponent, checkedTree } from './designtree.ts';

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
